import { invoke } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import type { Asset, Dataset, ImportOptions, Preview, Project, Row } from './model'
import type { Action, Conflict, ExportStatus, Inspection, PreviewCatalog, Retry } from './export-model'

const testMode = import.meta.env.MODE === 'e2e'
export type AvailableUpdate = { version: string; notes: string | null }
const call = async <T>(command: string, args: Record<string, unknown> = {}): Promise<T> => {
  if (testMode) return (await import('./mock')).command<T>(command, args)
  return invoke<T>(command, args)
}

const projectFilter = { name: 'CertiForge', extensions: ['ckproj'] }
const csvFilter = { name: 'CSV', extensions: ['csv'] }

export const pickFile = async (type: 'project' | 'background' | 'image' | 'font' | 'data') => {
  if (testMode) return (await import('./mock')).pick(type)
  const filters = {
    project: projectFilter,
    background: { name: 'PNG / JPEG / PDF', extensions: ['png', 'jpeg', 'jpg', 'pdf'] },
    image: { name: 'PNG / JPEG', extensions: ['png', 'jpeg', 'jpg'] },
    font: { name: 'TrueType / OpenType', extensions: ['ttf', 'otf'] },
    data: { name: 'CSV / Excel / ODS', extensions: ['csv', 'tsv', 'xlsx', 'xls', 'ods'] }
  }
  const selected = await open({ multiple: false, directory: false, filters: [filters[type]] })
  return typeof selected === 'string' ? selected : null
}

export const pickDestination = async (type: 'project' | 'csv', defaultPath: string) => {
  if (testMode) return defaultPath
  return save({ defaultPath, filters: [type === 'project' ? projectFilter : csvFilter] })
}

export async function pickDirectory() {
  if (testMode) return 'C:\\Exports'
  const selected = await open({ multiple: false, directory: true })
  return typeof selected === 'string' ? selected : null
}

export const backend = {
  checkForUpdate: () => call<AvailableUpdate | null>('check_for_update'),
  installUpdate: (version: string) => call<void>('install_update', { version }),
  newProject: (demo: boolean) => call<Project>('new_project', { demo }),
  newPreset: (id: string, english: boolean) => call<Project>('new_preset', { id, english }),
  openProject: (path: string) => call<{ project: Project }>('load_project', { path }),
  restore: () => call<{ project: Project } | null>('restore_project'),
  hasRecovery: () => call<boolean>('has_recovery'),
  save: (project: Project, path: string | null) => call<void>('save_project', { project, path }),
  asset: (path: string, kind: string, page = 0) => call<Asset>('add_asset', { path, kind, page }),
  preview: (project: Project, row: number | null) => call<Preview>('get_preview', { project, row }),
  catalog: (query: string, column: string | null) => call<PreviewCatalog>('preview_catalog', { query, column }),
  inspectExport: (project: Project, output: string | null) => call<Inspection>('inspect_export', { project, output }),
  startExport: (project: Project, output: string, conflict: Conflict, confirmed: boolean) =>
    call<ExportStatus>('start_export', { project, output, conflict, confirmed }),
  exportStatus: (id: string) => call<ExportStatus>('get_export_status', { id }),
  controlExport: (id: string, action: Action) => call<ExportStatus>('control_export', { id, action }),
  retryExport: (id: string, mode: Retry) => call<ExportStatus>('retry_export', { id, mode }),
  revealExport: (id: string, report: boolean) => call<void>('reveal_export', { id, report }),
  import: (path: string | null, options: ImportOptions) => call<Dataset>('import_data', { path, options }),
  rows: (offset: number, limit: number) => call<{ rows: Row[] }>('get_rows', { offset, limit }),
  edit: (index: number, column: number | null, value: string | null, skipped: boolean | null) =>
    call<void>('edit_row', { index, column, value, skipped }),
  validate: (project: Project) => call<Dataset>('validate_data', { project }),
  csv: (path: string, headers: string[] | null) => call<void>('save_csv', { path, headers })
}

export function errorMessage(error: unknown) {
  return typeof error === 'object' && error !== null && 'message' in error
    ? String(error.message) : String(error)
}
