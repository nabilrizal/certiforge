import { defaultOptions, newField } from './model'
import type { Dataset, ImportOptions, Project, Row } from './model'

const saved = new Map<string, Project>()
let dataset: Dataset
let rows: Row[] = []

export const pick = (type: string) => type === 'project' ? [...saved.keys()][0] ?? null
  : type === 'data' ? 'peserta.csv' : type === 'font' ? 'Font.ttf' : 'latar.png'

export async function command<T>(name: string, args: Record<string, unknown>): Promise<T> {
  const project = args.project as Project
  const path = args.path as string | null
  let result: unknown
  switch (name) {
    case 'new_project': {
      const page = { width: 33000, height: 21500, margin: 1000 }
      const title = newField('text', 1, page, 'Sertifikat Pelatihan')
      title.y = 4800; title.w = 25000; title.x = 4000; title.style!.fontSize = 4000
      const participant = newField('data', 2, page, 'Nama Peserta')
      participant.y = 9000; participant.w = 24000; participant.x = 4500; participant.style!.fontSize = 4400
      result = {
        schemaVersion: 1, template: {
          id: crypto.randomUUID(), name: args.demo ? 'Sertifikat Pelatihan' : 'Sertifikat Baru', schemaVersion: 1,
          page, fonts: [], background: null, fields: args.demo ? [title, participant] : []
        },
        data: { sourcePath: null, importOptions: defaultOptions(), mapping: {}, embedData: false, sampleRows: [] },
        export: { namingPattern: 'sertifikat.pdf', createZip: true, combinePdf: false }, ui: { currentStep: 0, furthestStep: 0 }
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
    case 'get_preview': result = { pngBase64: '', warnings: [] }; break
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
    case 'save_csv': break
    default: throw new Error(`Unknown mock command: ${name}`)
  }
  return result as T
}
