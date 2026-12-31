import type { Row } from './model'

export type PreviewRow = Pick<Row, 'index' | 'status' | 'issues'> & { name: string }
export type PreviewCatalog = { rows: PreviewRow[]; longest: PreviewRow | null; problem: PreviewRow | null }
export type Conflict = 'skip' | 'overwrite' | 'rename'
export type Action = 'pause' | 'resume' | 'cancel'
export type Retry = 'failed' | 'pending'
export type Inspection = { ready: number; excluded: number; names: string[]; conflicts: number; issues: string[] }
export type ExportResult = {
  succeeded: number; failed: number; skipped: number; cancelled: boolean
  retryable: number; pending: number; reportPath: string | null
  madeZip: boolean; madeCombined: boolean; issues: { row: number; filename: string; message: string }[]
  artifactErrors: string[]
}
export type ExportStatus = {
  id: string; phase: 'preparing' | 'writing' | 'combining' | 'archiving'; done: number; total: number
  failed: number; elapsedSeconds: number; active: boolean; paused: boolean; cancelling: boolean
  folder: string; result: ExportResult | null; error: string | null
}
