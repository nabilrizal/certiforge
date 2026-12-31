import { invoke } from '@tauri-apps/api/core'
import { open, save } from '@tauri-apps/plugin-dialog'
import type { Asset, Dataset, ImportOptions, Preview, Project, Row } from './model'

const testMode = import.meta.env.MODE === 'e2e'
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

export const backend = {
  newProject: (demo: boolean) => call<Project>('new_project', { demo }),
  openProject: (path: string) => call<{ project: Project }>('load_project', { path }),
  restore: () => call<{ project: Project } | null>('restore_project'),
  hasRecovery: () => call<boolean>('has_recovery'),
  save: (project: Project, path: string | null) => call<void>('save_project', { project, path }),
  asset: (path: string, kind: string, page = 0) => call<Asset>('add_asset', { path, kind, page }),
  preview: (project: Project, row: number | null) => call<Preview>('get_preview', { project, row }),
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
