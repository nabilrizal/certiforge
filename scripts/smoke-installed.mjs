import { createRequire } from 'node:module'
import { mkdir, readFile, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { spawn } from 'node:child_process'
import { smokeUpdater } from './smoke-updater.mjs'

const [driver, port, directory, executable, upgradeInstaller, upgradeManifest] = process.argv.slice(2)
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
const output = join(directory, 'desktop-output')
await mkdir(output)
await writeFile(source, 'nama;acara;tanggal;biaya;aktif\nAndré;Pelatihan;01/02/2026;1.234,55;true\n')
const browser = await chromium.connectOverCDP(endpoint)
try {
  const context = browser.contexts()[0]
  const page = context.pages()[0] ?? await context.waitForEvent('page')
  await page.getByRole('button', { name: /Sertifikat Pelatihan/ }).click({ timeout: 15_000 })
  await page.locator('img.raster[src^="data:image/png;base64,"]').waitFor({ timeout: 20_000 })
  const result = await page.evaluate(async ({ source, destination, output }) => {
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
    project.export.createZip = true
    project.export.combinePdf = true
    const inspection = await invoke('inspect_export', { project, output })
    if (inspection.ready !== 1 || inspection.conflicts !== 0) throw new Error(JSON.stringify(inspection))
    let job = await invoke('start_export', { project, output, conflict: 'rename', confirmed: false })
    for (let attempt = 0; attempt < 160 && job.active; attempt++) {
      await new Promise(resolve => setTimeout(resolve, 125))
      job = await invoke('get_export_status', { id: job.id })
    }
    return { ready: validated.ready, values: rows[0].displayValues, png: preview.pngBase64.startsWith('iVBOR'), job }
  }, { source, destination, output })

  const expected = ['André', 'Pelatihan', '1 Februari 2026', '1.234,6', 'Ya']
  if (result.ready !== 1 || !result.png || JSON.stringify(result.values) !== JSON.stringify(expected)) {
    throw new Error(`Installed editor column-format regression: ${JSON.stringify(result)}`)
  }
  const job = result.job
  if (job.active || job.error || job.result?.succeeded !== 1 || !job.result.madeZip || !job.result.madeCombined) {
    throw new Error(`Installed desktop export failed: ${JSON.stringify(job)}`)
  }
  for (const name of ['2026-02-01_1.234,6_Ya.pdf', 'gabungan.pdf']) {
    if (!(await readFile(join(output, name))).subarray(0, 5).equals(Buffer.from('%PDF-'))) throw new Error(`Invalid PDF: ${name}`)
  }
  if (!(await readFile(join(output, 'sertifikat.zip'))).subarray(0, 2).equals(Buffer.from('PK'))) throw new Error('Invalid desktop ZIP')
  if (!(await readFile(join(output, 'laporan-ekspor.csv'), 'utf8')).includes('berhasil')) throw new Error('Desktop report has no successful row')
  console.log('Installed desktop: WebView2, PDFium, typed cells, project save, and PDF/ZIP/CSV export verified.')
  if (upgradeInstaller) await smokeUpdater(page, upgradeInstaller, upgradeManifest)
} finally {
  if (browser.isConnected()) await browser.close()
}
} finally {
  if (child && child.exitCode === null) child.kill()
}
