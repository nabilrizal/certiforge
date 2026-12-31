export type Kind = 'text' | 'data' | 'autoNumber' | 'qr' | 'image' | 'signature'
export type Box = { x: number; y: number; w: number; h: number }
export type Field = Box & {
  id: string
  name: string
  type: Kind
  rotation: number
  locked: boolean
  visible: boolean
  text?: string
  style?: {
    fontFamily: string; fontSize: number; weight: number; italic: boolean; color: string
    align: 'left' | 'center' | 'right'; valign: 'top' | 'middle' | 'bottom'
    lineHeightPct: number; letterSpacing: number
  }
  fit?: { mode: 'none' | 'shrink' | 'wrapShrink'; minFontSize: number; maxLines: number } | 'contain' | 'cover'
  number?: { key: string; prefix: string; suffix: string; start: number; padding: number }
  content?: string
  ecc?: 'L' | 'M' | 'Q' | 'H'
  quietZoneModules?: number
  foreground?: string
  background?: string
  source?: { kind: 'asset'; asset: string } | { kind: 'column'; column: string }
}
export type ImportOptions = {
  hasHeader: boolean; headerRow: number; delimiter: string | null; encoding: string | null; sheet: string | null
}
export type DateInput = 'dayFirst' | 'monthFirst' | 'iso'
export type DateOutput = 'long' | 'short' | 'iso'
export type ColumnFormat =
  | { kind: 'text' }
  | { kind: 'number'; decimals: number }
  | { kind: 'date'; input: DateInput; output: DateOutput }
  | { kind: 'boolean' }
export type Project = {
  schemaVersion: number
  template: {
    schemaVersion: number; id: string; name: string
    page: { width: number; height: number; margin: number }
    background: { asset: string; rasterDpi: number } | null
    fonts: { family: string; weight: number; asset: string }[]
    fields: Field[]
  }
  data: {
    sourcePath: string | null; importOptions: ImportOptions; mapping: Record<string, string>
    columnFormats?: Record<string, ColumnFormat>
    embedData: boolean; sampleRows: Record<string, string>[]
  }
  export: { namingPattern: string; createZip: boolean; combinePdf: boolean }
  ui: { currentStep: number; furthestStep: number }
}
export type Dataset = {
  headers: string[]; total: number; ready: number; warning: number; error: number; skipped: number; options: ImportOptions
}
export type Row = {
  index: number; values: string[]; displayValues?: string[]; status: 'ready' | 'warning' | 'error' | 'skipped' | null; issues: string[]
}
export type Preview = { pngBase64: string; warnings: string[] }
export type Asset = { asset: string; width: number; height: number }
export const defaultOptions = (): ImportOptions => ({
  hasHeader: true, headerRow: 1, delimiter: null, encoding: null, sheet: null
})

export const fieldKinds: Kind[] = ['text', 'data', 'autoNumber', 'qr', 'image', 'signature']
export const paper = {
  F4: [21500, 33000], A4: [21000, 29700], A3: [29700, 42000], A5: [14800, 21000],
  A6: [10500, 14800], Letter: [21600, 27900], Legal: [21600, 35600]
} as const

export function fieldBox(field: Field): Box {
  const { x, y, w, h } = field
  return { x, y, w, h }
}

export function newField(kind: Kind, index: number, page: Project['template']['page'], name: string): Field {
  const w = kind === 'qr' ? 2600 : 6600
  const h = kind === 'qr' ? 2600 : 1700
  const base: Field = {
    id: `f_${kind.toLowerCase()}_${index}`, name, type: kind, w, h,
    x: Math.round((page.width - w) / 2), y: Math.round((page.height - h) / 2),
    rotation: 0, locked: false, visible: true
  }
  if (kind === 'image' || kind === 'signature') return {
    ...base, fit: 'contain', source: { kind: 'column', column: kind === 'image' ? 'foto' : 'ttd' }
  }
  if (kind === 'qr') return {
    ...base, content: 'CERTIFORGE', ecc: 'M', quietZoneModules: 4, foreground: '#171e24', background: '#ffffff'
  }
  const style: NonNullable<Field['style']> = {
    fontFamily: 'Plus Jakarta Sans', fontSize: 2400, weight: 400, italic: false, color: '#172923',
    align: 'center', valign: 'middle', lineHeightPct: 115, letterSpacing: 0
  }
  const fit: Field['fit'] = { mode: 'wrapShrink', minFontSize: 1200, maxLines: 2 }
  if (kind === 'autoNumber') return {
    ...base, style, fit, number: { key: 'nomor', prefix: '', suffix: '', start: 1, padding: 4 }
  }
  return { ...base, style, fit, text: kind === 'data' ? '{{nama}}' : name }
}

export const fieldName = (field: Field) => field.text ?? field.content ?? field.number?.key ?? field.name

export function placeholderNames(project: Project): string[] {
  const names = new Set<string>()
  const numbers = new Set(project.template.fields.flatMap(field => field.number ? [field.number.key] : []))
  for (const field of project.template.fields) {
    if (field.type === 'data' || field.type === 'qr') {
      for (const match of (field.text ?? field.content ?? '').matchAll(/\{\{\s*([^{}|]+)(?:\|[^{}]+)?\}\}/g)) {
        names.add(match[1].trim())
      }
    } else if (field.source?.kind === 'column') names.add(field.source.column)
  }
  for (const match of project.export.namingPattern.matchAll(/\{([^{}|]+)(?:\|[^{}]+)?\}/g)) names.add(match[1].trim())
  return [...names].filter(key => key && !numbers.has(key))
}

const synonyms: Record<string, string[]> = {
  nama: ['nama lengkap', 'nama peserta', 'nama penerima', 'name'],
  acara: ['kegiatan', 'event', 'pelatihan'], nim: ['nrp', 'nomor induk'], foto: ['photo', 'pas foto'],
  ttd: ['tanda tangan', 'signature']
}
const normalize = (value: string) => value.toLowerCase().replace(/[ _-]+/g, '')
export function suggestMapping(keys: string[], headers: string[], original: Record<string, string>) {
  const mapping = { ...original }
  for (const key of keys) {
    if (mapping[key] || headers.some(value => value.toLowerCase() === key.toLowerCase())) continue
    const aliases = [key, ...(synonyms[key] ?? [])].map(normalize)
    const match = headers.find(value => aliases.includes(normalize(value)))
    if (match) mapping[key] = match
  }
  return mapping
}

export function parseMeasure(value: string, min: number, max: number): number | null {
  if (!/^-?\d+(?:[.,]\d{1,2})?$/.test(value.trim())) return null
  const amount = Math.round(Number(value.trim().replace(',', '.')) * 100)
  return Number.isSafeInteger(amount) && amount >= min && amount <= max ? amount : null
}

export function snapBox(box: Box, page: Project['template']['page'], visited: Box[], v: number[], h: number[], threshold: number) {
  const xTargets = [0, page.margin, page.width / 2, page.width - page.margin, page.width, ...v]
  const yTargets = [0, page.margin, page.height / 2, page.height - page.margin, page.height, ...h]
  for (const other of visited) {
    xTargets.push(other.x, other.x + other.w / 2, other.x + other.w)
    yTargets.push(other.y, other.y + other.h / 2, other.y + other.h)
  }
  function closest(start: number, size: number, targets: number[]) {
    let line: number | null = null
    let delta = 0
    let distance = threshold
    for (const edge of [start, start + size / 2, start + size]) {
      for (const target of targets) {
        const gap = Math.abs(target - edge)
        if (gap <= distance) { distance = gap; line = target; delta = target - edge }
      }
    }
    return { value: Math.round(start + delta), line }
  }
  const x = closest(box.x, box.w, xTargets)
  const y = closest(box.y, box.h, yTargets)
  return { box: { ...box, x: x.value, y: y.value }, x: x.line, y: y.line }
}

export const projectCopy = (project: Project): Project => JSON.parse(JSON.stringify(project))
