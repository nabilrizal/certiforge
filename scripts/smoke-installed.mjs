import { createRequire } from 'node:module'
import { writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { spawn } from 'node:child_process'

const [driver, port, directory, executable] = process.argv.slice(2)
const { chromium } = createRequire(import.meta.url)(driver)
const endpoint = `http://127.0.0.1:${port}`
const attempts = 90
const child = executable ? spawn(executable, [], {
  cwd: join(directory, 'installed'),
  env: {
    ...process.env,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port} --disable-gpu`
  },
  stdio: 'inherit'
}) : null

try {
for (let attempt = 1; attempt <= attempts; attempt += 1) {
  if (child?.exitCode !== null && child?.exitCode !== undefined) {
    throw new Error(`Installed desktop exited with code ${child.exitCode}`)
  }
  try {
    if ((await fetch(`${endpoint}/json/version`, { signal: AbortSignal.timeout(500) })).ok) break
  } catch (error) {
    if (attempt === attempts) throw new Error('Installed WebView2 did not start', { cause: error })
  }
  await new Promise(resolve => setTimeout(resolve, 500))
}

const source = join(directory, 'participants.csv')
const destination = join(directory, 'installed-editor.ckproj')
await writeFile(source, 'nama;acara;tanggal;biaya;aktif\nAndré;Pelatihan;01/02/2026;1.234,55;true\n')
const browser = await chromium.connectOverCDP(endpoint)
try {
  const context = browser.contexts()[0]
  const page = context.pages()[0] ?? await context.waitForEvent('page')
  await page.getByRole('button', { name: /Sertifikat Pelatihan/ }).click({ timeout: 15_000 })
  await page.locator('img.raster[src^="data:image/png;base64,"]').waitFor({ timeout: 20_000 })
  const result = await page.evaluate(async ({ source, destination }) => {
    const invoke = window.__TAURI_INTERNALS__.invoke
    const project = await invoke('new_project', { demo: true })
    project.data.columnFormats = {
      tanggal: { kind: 'date', input: 'dayFirst', output: 'long' },
      biaya: { kind: 'number', decimals: 1 },
      aktif: { kind: 'boolean' }
    }
    project.export.namingPattern = '{tanggal|date:yyyy-MM-dd}_{biaya}_{aktif}.pdf'
    await invoke('import_data', {
      path: source,
      options: { hasHeader: true, headerRow: 1, delimiter: ';', encoding: null, sheet: null }
    })
    const validated = await invoke('validate_data', { project })
    const { rows } = await invoke('get_rows', { offset: 0, limit: 50 })
    await invoke('save_project', { project, path: destination })
    const preview = await invoke('get_preview', { project, row: rows[0].index })
    return { ready: validated.ready, values: rows[0].displayValues, png: preview.pngBase64.startsWith('iVBOR') }
  }, { source, destination })

  const expected = ['André', 'Pelatihan', '1 Februari 2026', '1.234,6', 'Ya']
  if (result.ready !== 1 || !result.png || JSON.stringify(result.values) !== JSON.stringify(expected)) {
    throw new Error(`Installed editor column-format regression: ${JSON.stringify(result)}`)
  }
  console.log('Installed desktop: WebView2, PDFium, typed cells, and project save verified.')
} finally {
  await browser.close()
}
} finally {
  if (child && child.exitCode === null) child.kill()
}
