import { readFile } from 'node:fs/promises'
import { createServer } from 'node:http'

export async function smokeUpdater(page, installer, manifestPath) {
  const notes = JSON.parse(await readFile(manifestPath, 'utf8'))
  const releaseVersion = notes.version
  notes.platforms['windows-x86_64'].url = 'http://127.0.0.1:9295/upgrade.exe'
  const valid = await readFile(installer)
  const invalid = Buffer.from(valid)
  invalid[invalid.length - 1] ^= 1
  let payload = invalid

  const invoke = (command, args) => page.evaluate(async ({ name, parameters }) => {
    try {
      return { data: await window.__TAURI_INTERNALS__.invoke(name, parameters) }
    } catch (error) {
      return { error }
    }
  }, { name: command, parameters: args })
  const offline = await invoke('check_for_update')
  if (offline.error?.code !== 'UpdateCheckFailed') throw new Error(`Offline updater did not report a recoverable error: ${JSON.stringify(offline)}`)

  const server = createServer((request, response) => {
    if (request.url === '/latest-beta.json') {
      response.setHeader('Content-Type', 'application/json')
      response.end(JSON.stringify(notes))
    } else if (request.url === '/upgrade.exe') {
      response.setHeader('Content-Type', 'application/octet-stream')
      response.setHeader('Content-Length', payload.length)
      response.end(payload)
    } else {
      response.writeHead(404).end()
    }
  })
  await new Promise((resolve, reject) => {
    server.once('error', reject)
    server.listen(9295, '127.0.0.1', resolve)
  })
  try {
    notes.version = '0.0.0'
    const downgrade = await invoke('check_for_update')
    if (downgrade.data !== null) throw new Error(`Updater did not reject a downgrade: ${JSON.stringify(downgrade)}`)
    notes.version = releaseVersion
    const offered = await invoke('check_for_update')
    if (offered.data?.version !== releaseVersion) throw new Error(`Updater did not offer the release: ${JSON.stringify(offered)}`)
    const corrupted = await invoke('install_update', { version: releaseVersion })
    if (corrupted.error?.code !== 'UpdateInstallFailed') throw new Error(`Updater should reject changed installer bytes: ${JSON.stringify(corrupted)}`)
    console.log('Updater rejected the downgrade and the damaged installer.')
    payload = valid
    try {
      const installed = await invoke('install_update', { version: releaseVersion })
      throw new Error(`Updater returned without launching the approved installer: ${JSON.stringify(installed)}`)
    } catch (error) {
      if (!/closed|destroyed|disconnected/i.test(error.message ?? '')) throw error
    }
  } finally {
    server.closeAllConnections()
    await new Promise(resolve => server.close(resolve))
  }
}
