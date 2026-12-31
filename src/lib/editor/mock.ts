import { defaultOptions, newField } from './model'
import type { Dataset, ImportOptions, Project, Row } from './model'
import type { ExportStatus, PreviewRow } from './export-model'
import presets from './presets.json'

const saved = new Map<string, Project>()
let dataset: Dataset
let rows: Row[] = []
let job: ExportStatus
let settings: Project['export']
let attempts = 0
let originalConflicts = false

function finish(cancelled: boolean) {
  job.active = false
  const failed = !cancelled && attempts === 1 && sessionStorage.getItem('simulate-export-failure') === 'true' ? 1 : 0
  job.result = {
    succeeded: job.done - failed, failed, skipped: 0, cancelled, retryable: failed,
    pending: job.total - job.done, reportPath: 'C:\\Exports\\laporan-ekspor.csv',
    madeZip: !cancelled && settings.createZip, madeCombined: !cancelled && settings.combinePdf,
    issues: failed ? [{ row: 3, filename: 'Peserta 2_0002.pdf', message: 'Simulated I/O error' }] : [],
    artifactErrors: []
  }
}

function launch(folder: string, total: number) {
  attempts++
  job = {
    id: crypto.randomUUID(), phase: 'writing', done: 0, total, failed: 0, elapsedSeconds: 0,
    active: true, paused: false, cancelling: false, folder, result: null, error: null
  }
  return structuredClone(job)
}

export const pick = (type: string) => type === 'project' ? [...saved.keys()][0] ?? null
  : type === 'data' ? 'peserta.csv' : type === 'font' ? 'Font.ttf' : 'latar.png'

export async function command<T>(name: string, args: Record<string, unknown>): Promise<T> {
  const project = args.project as Project
  const path = args.path as string | null
  let result: unknown
  switch (name) {
    case 'check_for_update': {
      const mode = sessionStorage.getItem('certiforge-test-update')
      if (mode === 'offline') throw new Error('Simulated offline connection')
      result = mode === 'available' ? { version: '0.4.1-beta.1', notes: 'Fixture release notes' } : null
      break
    }
    case 'install_update':
      if (args.version !== '0.4.1-beta.1') throw new Error('Unexpected version')
      throw { code: 'UpdateInstallFailed', message: 'Simulated signature rejection' }
    case 'new_project':
    case 'new_preset': {
      const preset = presets.find(item => item.id === args.id)
      const demo = Boolean(preset || args.demo)
      const name = preset ? (args.english ? preset.titleEn : preset.title) : demo ? 'Sertifikat Pelatihan' : 'Sertifikat Baru'
      const page = { width: (preset?.width ?? 330) * 100, height: (preset?.height ?? 215) * 100, margin: 1000 }
      const title = newField('text', 1, page, name)
      title.y = Math.round(page.height * .22); title.w = Math.round(page.width * .76); title.x = Math.round(page.width * .12); title.style!.fontSize = 4000
      const participant = newField('data', 2, page, 'Nama Peserta')
      participant.y = Math.round(page.height * .42); participant.w = Math.round(page.width * .72); participant.x = Math.round(page.width * .14); participant.style!.fontSize = 4400
      result = {
        schemaVersion: 1, template: {
          id: crypto.randomUUID(), name, schemaVersion: 1,
          page, fonts: [], background: null, fields: demo ? [title, participant] : []
        },
        data: { sourcePath: null, importOptions: defaultOptions(), mapping: {}, embedData: false, sampleRows: [] },
        export: { namingPattern: demo ? '{nama}_{nomor}.pdf' : 'sertifikat.pdf', createZip: demo, combinePdf: false }, ui: { currentStep: 0, furthestStep: 0 }
      } satisfies Project
      break
    }
    case 'load_project': result = { project: saved.get(path!) }; break
    case 'has_recovery': result = localStorage.getItem('certiforge-mock-autosave') !== null; break
    case 'restore_project': {
      const recovery = localStorage.getItem('certiforge-mock-autosave')
      result = recovery ? { project: JSON.parse(recovery) } : null
      break
    }
    case 'save_project':
      if (path) saved.set(path, project)
      else localStorage.setItem('certiforge-mock-autosave', JSON.stringify(project))
      break
    case 'add_asset': result = { asset: args.kind === 'font' ? 'fonts/mock.ttf' : 'assets/mock.png', width: 1500, height: 980 }; break
    case 'get_preview': result = {
      pngBase64: 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aPVcAAAAASUVORK5CYII=',
      warnings: []
    }; break
    case 'preview_catalog': {
      const column = Math.max(0, dataset.headers.indexOf(String(args.column ?? 'nama')))
      const entries: PreviewRow[] = rows.map(({ index, status, values, issues }) => ({ index, status, name: values[column] ?? '', issues }))
      const query = String(args.query).trim().toLowerCase()
      const matches = entries.filter(row => row.name.toLowerCase().includes(query) || String(row.index) === query.replace(/^#/, ''))
      result = { rows: matches.slice(0, 100), longest: entries.filter(row => row.status === 'ready' || row.status === 'warning')
        .sort((a, b) => b.name.length - a.name.length)[0] ?? null,
      problem: entries.find(row => row.status === 'error') ?? entries.find(row => row.status === 'warning') ?? null }
      break
    }
    case 'inspect_export': {
      const ready = rows.filter(row => row.status === 'ready' || row.status === 'warning')
      result = { ready: ready.length, excluded: rows.length - ready.length,
        names: ready.slice(0, 3).map((row, index) => project.export.namingPattern
          .replace('{nama}', row.values[0]).replace('{nomor}', String(index + 1).padStart(4, '0'))),
        conflicts: args.output && (originalConflicts || sessionStorage.getItem('simulate-export-conflict') === 'true') ? 1 : 0, issues: [] }
      break
    }
    case 'start_export':
      settings = project.export
      originalConflicts = true
      attempts = 0
      result = launch(String(args.output), rows.filter(row => row.status === 'ready' || row.status === 'warning').length)
      break
    case 'get_export_status':
      if (job.active && !job.paused) {
        job.done = Math.min(job.total, job.done + (attempts > 1 ? 10 : 1))
        if (job.done === job.total) finish(false)
      }
      result = structuredClone(job)
      break
    case 'control_export':
      if (args.action === 'cancel') finish(true)
      else job.paused = args.action === 'pause'
      result = structuredClone(job)
      break
    case 'retry_export':
      result = launch(job.folder, args.mode === 'failed' ? job.result!.retryable : job.result!.pending)
      break
    case 'import_data': {
      const options = args.options as ImportOptions
      const headers = options.delimiter === ',' ? ['nama;acara;nim'] : ['nama', 'acara', 'nim']
      rows = Array.from({ length: path ? 120 : 5 }, (_, index) => ({
        index: index + 2,
        values: [index === 0 ? 'Budi Santoso' : `Peserta ${index + 1}`, 'Pelatihan Pengelolaan Data', `00${index + 1}`].slice(0, headers.length),
        status: null, issues: []
      }))
      result = dataset = { headers, total: rows.length, ready: 0, warning: 0, error: 0, skipped: 0, options }
      break
    }
    case 'get_rows': result = { rows: rows.slice(Number(args.offset), Number(args.offset) + Number(args.limit)) }; break
    case 'edit_row': {
      const row = rows.find(row => row.index === args.index)
      if (row && typeof args.column === 'number') row.values[args.column] = String(args.value)
      if (row && typeof args.skipped === 'boolean') row.status = args.skipped ? 'skipped' : null
      break
    }
    case 'validate_data':
      for (const row of rows) if (row.status !== 'skipped') row.status = dataset.headers.length > 1 ? 'ready' : 'error'
      result = {
        ...dataset,
        ready: rows.filter(row => row.status === 'ready').length,
        error: rows.filter(row => row.status === 'error').length,
        skipped: rows.filter(row => row.status === 'skipped').length
      }
      break
    case 'save_csv':
    case 'reveal_export': break
    default: throw new Error(`Unknown mock command: ${name}`)
  }
  return result as T
}
