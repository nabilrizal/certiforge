<script lang="ts">
  import {
    AlignCenter, ArrowDown, ArrowLeft, ArrowRight, ArrowUp, BadgeCheck, ChevronDown, ChevronLeft,
    ChevronRight, CircleHelp, Download, Eye, EyeOff, FilePlus, FileText, FolderOpen, Image, Layers,
    LayoutTemplate, Lock, Minus, Plus, QrCode, Redo2, Save, ScanLine, ShieldCheck, Table, Trash2,
    Type, Undo2, Unlock, X
  } from 'lucide-svelte'
  import { onMount } from 'svelte'
  import Stage from './lib/editor/Stage.svelte'
  import Measure from './lib/editor/Measure.svelte'
  import ColumnSettings from './lib/editor/ColumnSettings.svelte'
  import ExportStep from './lib/editor/ExportStep.svelte'
  import PreviewStep from './lib/editor/PreviewStep.svelte'
  import UpdateDialog from './lib/editor/UpdateDialog.svelte'
  import presets from './lib/editor/presets.json'
  import { backend, errorMessage, pickDestination, pickFile } from './lib/editor/bridge'
  import { defaultOptions, fieldKinds, newField, paper, placeholderNames, projectCopy, suggestMapping } from './lib/editor/model'
  import type { ColumnFormat, Dataset, Field, ImportOptions, Kind, Preview, Project, Row } from './lib/editor/model'

  type Recent = { name: string; path: string }
  let locale = $state<'id'|'en'>('id')
  let project = $state<Project | null>(null)
  let projectPath = $state<string | null>(null)
  let recent = $state<Recent[]>([])
  let recovery = $state(false)
  let selected = $state<string[]>([])
  let activeField = $derived(project?.template.fields.find(field => field.id === selected[0]))
  let keys = $derived(project ? placeholderNames(project) : [])
  let previous = $state<Project[]>([])
  let future = $state<Project[]>([])
  let step = $state(0)
  let error = $state('')
  let notice = $state('')
  let busy = $state(false)
  let exportBusy = $state(false)
  let dirty = $state(false)
  let preview = $state<Preview | null>(null)
  let previewProblem = $state('')
  let previewTimer: ReturnType<typeof setTimeout> | undefined
  let saveTimer: ReturnType<typeof setTimeout> | undefined
  let previewRequest = 0
  let fileDialog: HTMLDialogElement
  let draftName = $state('')
  let draftPaper = $state<keyof typeof paper>('F4')
  let landscape = $state(true)
  let draftAsset = $state<string | null>(null)
  let draftPdfPage = $state(1)
  let matchBackground = $state(false)
  let zoom = $state(1)
  let guides = $state<{ v: number[]; h: number[] }>({ v: [], h: [] })
  let showGuides = $state(true)
  let guidesEnabled = $state(true)
  let dataset = $state<Dataset | null>(null)
  let rows = $state<Row[]>([])
  let source = $state<string | null>(null)
  let options = $state<ImportOptions>(defaultOptions())
  let offset = $state(0)
  const pageSize = 50
  let previewRow = $state<number | null>(null)
  let rowIssues = $state<string[]>([])
  let editingCell = $state<{ index: number; column: number } | null>(null)
  let cellValue = $state('')
  let validateTimer: ReturnType<typeof setTimeout> | undefined
  let validationRequest = 0

  const tr = (id: string, en: string) => locale === 'id' ? id : en
  const shortName = (path: string) => path.split(/[\\/]/).at(-1) ?? path
  const icons = { text: Type, data: ScanLine, autoNumber: AlignCenter, qr: QrCode, image: Image, signature: BadgeCheck }
  const names = { text: ['Teks','Text'], data: ['Teks Data','Data Text'], autoNumber: ['Nomor Otomatis','Auto Number'],
    qr: ['Kode QR','QR Code'], image: ['Gambar','Image'], signature: ['Tanda Tangan','Signature'] }
  const kindName = (type: Kind) => names[type][locale === 'id' ? 0 : 1]
  const statusLabel = (status: Row['status']) => ({
    ready: tr('Siap','Ready'), warning: tr('Perhatian','Warning'), error: tr('Perbaiki','Fix'),
    skipped: tr('Dilewati','Skipped'), pending: tr('Belum diperiksa','Unvalidated')
  }[status ?? 'pending'])

  onMount(() => {
    try { recent = JSON.parse(localStorage.getItem('certiforge-recent') ?? '[]') }
    catch { recent = [] }
    locale = localStorage.getItem('certiforge-language') === 'en' ? 'en' : 'id'
    document.documentElement.lang = locale
    backend.hasRecovery().then(value => { recovery = value }).catch(() => {})
  })

  function language() {
    locale = locale === 'id' ? 'en' : 'id'
    document.documentElement.lang = locale
    localStorage.setItem('certiforge-language', locale)
  }

  function record(path: string, name: string) {
    recent = [{ path, name }, ...recent.filter(item => item.path !== path)].slice(0, 8)
    localStorage.setItem('certiforge-recent', JSON.stringify(recent))
  }

  async function perform(action: () => Promise<void>) {
    if (busy) return
    busy = true
    error = ''
    try { await action() }
    catch (cause) { error = errorMessage(cause) }
    finally { busy = false }
  }

  function refreshPreview() {
    const request = ++previewRequest
    clearTimeout(previewTimer)
    if (!project || step === 1 || step === 3) return
    const snapshot = projectCopy(project)
    const row = step === 2 ? previewRow : null
    previewTimer = setTimeout(async () => {
      try {
        const rendered = await backend.preview(snapshot, row)
        if (request === previewRequest) { preview = rendered; previewProblem = '' }
      } catch (cause) {
        if (request === previewRequest) { preview = null; previewProblem = errorMessage(cause) }
      }
    }, 170)
  }

  function scheduleSave() {
    clearTimeout(saveTimer)
    if (!project) return
    const snapshot = projectCopy(project)
    saveTimer = setTimeout(async () => {
      try {
        await backend.save(snapshot, null)
        if (project?.template.id === snapshot.template.id) notice = tr('Tersimpan otomatis','Autosaved')
      } catch (cause) { if (project?.template.id === snapshot.template.id) error = errorMessage(cause) }
    }, 800)
  }

  function accept(value: Project, path: string | null) {
    validationRequest++
    clearTimeout(saveTimer)
    clearTimeout(validateTimer)
    project = value; projectPath = path; selected = []; preview = null; previewProblem = ''
    previous = []; future = []
    step = value.ui.currentStep >= 2 && value.template.fields.some(field => field.type === 'data') ? 1 : 0
    dataset = null; rows = []; source = null; zoom = 1
    dirty = false; notice = ''; guides = { v: [], h: [] }; previewRow = null; rowIssues = []
    options = { ...value.data.importOptions }
    if (path) record(path, value.template.name)
    refreshPreview()
  }

  function openNew() {
    draftName = tr('Sertifikat Baru','New Certificate'); draftPaper = 'F4'; landscape = true
    draftAsset = null; draftPdfPage = 1; matchBackground = false
    fileDialog.showModal()
  }

  function create(demo: boolean) {
    return perform(async () => {
      const value = await backend.newProject(demo)
      if (!demo) {
        value.template.name = draftName.trim()
        const [w, h] = paper[draftPaper]
        value.template.page = { width: landscape ? h : w, height: landscape ? w : h, margin: 1000 }
        if (draftAsset) {
          const info = await backend.asset(draftAsset, 'background', draftPdfPage - 1)
          value.template.background = { asset: info.asset, rasterDpi: 300 }
          if (matchBackground && info.width > 0 && info.height > 0) {
            const side = Math.max(value.template.page.width, value.template.page.height)
            const ratio = side / Math.max(info.width, info.height)
            value.template.page.width = Math.max(2001, Math.round(info.width * ratio))
            value.template.page.height = Math.max(2001, Math.round(info.height * ratio))
          }
        }
        fileDialog.close()
      }
      accept(value, null)
      dirty = true
      scheduleSave()
    })
  }

  function open(path?: string) {
    return perform(async () => {
      const selectedPath = path ?? await pickFile('project')
      if (!selectedPath) return
      accept((await backend.openProject(selectedPath)).project, selectedPath)
    })
  }

  function recover() {
    return perform(async () => {
      const value = await backend.restore()
      if (value) { accept(value.project, null); dirty = true }
      else recovery = false
    })
  }

  function change(edit: (value: Project) => void) {
    if (!project) return
    const value = projectCopy(project)
    edit(value)
    previous = [...previous.slice(-199), projectCopy(project)]
    future = []
    project = value; dirty = true; notice = ''
    refreshPreview()
    scheduleSave()
    if (step === 1 && dataset) queueValidation()
  }

  function undo(reverse = false) {
    if (!project) return
    if (reverse && future.length) {
      previous = [...previous, projectCopy(project)]; project = future.at(-1)!; future = future.slice(0, -1)
    } else if (!reverse && previous.length) {
      future = [...future, projectCopy(project)]; project = previous.at(-1)!; previous = previous.slice(0, -1)
    } else return
    selected = selected.filter(id => project!.template.fields.some(field => field.id === id))
    dirty = true; refreshPreview(); scheduleSave()
  }

  function saveProject(leave = false) {
    return perform(async () => {
      if (!project) return
      const title = project.template.name.replace(/[<>:"/\\|?*]/g, '_').trim() || 'CertiForge'
      const path = projectPath ?? await pickDestination('project', `${title}.ckproj`)
      if (!path) return
      const snapshot = projectCopy(project)
      await backend.save(snapshot, path)
      record(path, snapshot.template.name)
      if (!project || project.template.id !== snapshot.template.id) return
      projectPath = path
      const savedLatest = JSON.stringify(project) === JSON.stringify(snapshot)
      dirty = !savedLatest
      notice = savedLatest ? tr('Proyek tersimpan','Project saved') : tr('Ada perubahan baru setelah penyimpanan.','New edits were made during the save.')
      if (leave && savedLatest) await closeToHome()
    })
  }

  function backHome() {
    if (exportBusy) return
    if (!project) return
    if (dirty && !window.confirm(tr('Kembali ke beranda? Perubahan terakhir dapat dipulihkan dari simpan otomatis.',
      'Return home? Recent changes can be restored from autosave.'))) return
    void perform(closeToHome)
  }

  async function closeToHome() {
    if (!project) return
    clearTimeout(saveTimer)
    const snapshot = projectCopy(project)
    await backend.save(snapshot, null)
    if (JSON.stringify(project) !== JSON.stringify(snapshot)) return
    recovery = true; project = null; dataset = null; previewRequest++
  }

  function select(id: string, multiple = false) {
    selected = multiple ? selected.includes(id) ? selected.filter(item => item !== id) : [...selected, id] : [id]
  }

  function patchField(id: string, patch: Partial<Field>) {
    change(draft => {
      const index = draft.template.fields.findIndex(field => field.id === id)
      if (index !== -1) draft.template.fields[index] = { ...draft.template.fields[index], ...patch }
    })
  }

  function add(kind: Kind) {
    if (!project) return
    let index = project.template.fields.length + 1
    const labels = new Set(project.template.fields.map(field => field.name))
    let name = kindName(kind)
    while (labels.has(name)) name = `${kindName(kind)} ${index++}`
    while (project.template.fields.some(field => field.id === `f_${kind.toLowerCase()}_${index}`)) index++
    const field = newField(kind, index, project.template.page, name)
    if (field.number) {
      let counter = 2
      while (project.template.fields.some(value => value.number?.key === field.number?.key)) field.number.key = `nomor_${counter++}`
    }
    change(draft => draft.template.fields.push(field))
    select(field.id)
  }

  function duplicate() {
    if (!project || !selected.length) return
    const next: string[] = []
    change(draft => {
      for (const source of draft.template.fields.filter(field => selected.includes(field.id))) {
        const field = structuredClone(source)
        const suffix = crypto.randomUUID().slice(0, 8)
        field.id = `${field.id}_${suffix}`
        field.name = `${field.name} · ${suffix.slice(0, 4)}`
        field.x += 500; field.y += 500
        if (field.number) field.number.key = `${field.number.key}_${suffix}`
        draft.template.fields.push(field); next.push(field.id)
      }
    })
    selected = next
  }

  function remove() {
    change(draft => { draft.template.fields = draft.template.fields.filter(field => !selected.includes(field.id) || field.locked) })
    selected = []
  }

  function reorder(id: string, delta: number) {
    change(draft => {
      const fields = draft.template.fields
      const index = fields.findIndex(field => field.id === id)
      const target = index + delta
      if (index < 0 || target < 0 || target >= fields.length) return
      ;[fields[index], fields[target]] = [fields[target], fields[index]]
    })
  }

  function alignSelection(mode: 'left'|'center'|'right'|'top'|'middle'|'bottom'|'across'|'down') {
    change(draft => {
      const fields = draft.template.fields.filter(field => selected.includes(field.id) && !field.locked)
      if (fields.length < 2) return
      const left = Math.min(...fields.map(field => field.x))
      const right = Math.max(...fields.map(field => field.x + field.w))
      const top = Math.min(...fields.map(field => field.y))
      const bottom = Math.max(...fields.map(field => field.y + field.h))
      if (mode === 'across' || mode === 'down') {
        if (fields.length < 3) return
        const axis = mode === 'across' ? 'x' : 'y'
        const size = mode === 'across' ? 'w' : 'h'
        const start = axis === 'x' ? left : top
        const end = axis === 'x' ? right : bottom
        const gap = (end - start - fields.reduce((sum, field) => sum + field[size], 0)) / (fields.length - 1)
        let position = start
        fields.sort((a, b) => a[axis] - b[axis])
        for (const field of fields) { field[axis] = Math.round(position); position += field[size] + gap }
        return
      }
      for (const field of fields) {
        if (mode === 'left') field.x = left
        if (mode === 'center') field.x = Math.round((left + right - field.w) / 2)
        if (mode === 'right') field.x = right - field.w
        if (mode === 'top') field.y = top
        if (mode === 'middle') field.y = Math.round((top + bottom - field.h) / 2)
        if (mode === 'bottom') field.y = bottom - field.h
      }
    })
  }

  function keyboard(event: KeyboardEvent) {
    if (exportBusy) return
    if (!project || event.defaultPrevented) return
    const key = event.key.toLowerCase()
    const command = event.ctrlKey || event.metaKey
    if (command && key === 's') { event.preventDefault(); void saveProject(); return }
    if (event.target instanceof HTMLElement && event.target.closest('input, textarea, select, [contenteditable]')) return
    if (step !== 0) return
    if (command && ['z', 'y', 'd', 'a', ';'].includes(key)) {
      event.preventDefault()
      if (key === 'z' || key === 'y') undo(event.shiftKey || key === 'y')
      else if (key === 'd') duplicate()
      else if (key === 'a') selected = project.template.fields.filter(field => field.visible && !field.locked).map(field => field.id)
      else showGuides = !showGuides
    } else if (key === 'delete' || key === 'backspace') { if (selected.length) { event.preventDefault(); remove() } }
    else if (key === 'escape') selected = []
    else if (key === 'f2') { event.preventDefault(); document.getElementById('field-name')?.focus() }
    else if (event.shiftKey && (event.code === 'Digit0' || event.code === 'Digit1')) { event.preventDefault(); zoom = event.code === 'Digit0' ? 1.2 : 1 }
    else if (key.startsWith('arrow') && selected.length) {
      event.preventDefault()
      const amount = event.altKey ? 10 : event.shiftKey ? 1000 : 100
      change(draft => {
        for (const field of draft.template.fields.filter(field => selected.includes(field.id) && !field.locked)) {
          field.x = Math.max(-120000, Math.min(120000, field.x + (key === 'arrowright' ? amount : key === 'arrowleft' ? -amount : 0)))
          field.y = Math.max(-120000, Math.min(120000, field.y + (key === 'arrowdown' ? amount : key === 'arrowup' ? -amount : 0)))
        }
      })
    }
  }

  function go(index: number) {
    if (!project || exportBusy) return
    if (index === 1 && !project.template.fields.some(field => field.type === 'data')) return
    if (index === 3 && (!dataset || dataset.ready + dataset.warning === 0)) return
    if (index === 2) previewRow = null
    step = index
    project.ui.currentStep = index + 1
    project.ui.furthestStep = Math.max(project.ui.furthestStep, index + 1)
    scheduleSave()
    refreshPreview()
    if (index === 1 && dataset) queueValidation()
  }

  function replaceBackground() {
    return perform(async () => {
      const file = await pickFile('background')
      if (!file) return
      const info = await backend.asset(file, 'background')
      change(value => { value.template.background = { asset: info.asset, rasterDpi: 300 } })
    })
  }

  function addFieldAsset(field: Field, type: 'image' | 'font') {
    return perform(async () => {
      const file = await pickFile(type)
      if (!file) return
      const info = await backend.asset(file, type)
      if (type === 'image') patchField(field.id, { source: { kind: 'asset', asset: info.asset } })
      else {
        const family = shortName(file).replace(/\.[^.]+$/, '')
        change(value => {
          if (!value.template.fonts.some(font => font.asset === info.asset)) value.template.fonts.push({ family, asset: info.asset, weight: 400 })
          const target = value.template.fields.find(candidate => candidate.id === field.id)
          if (target?.style) target.style.fontFamily = family
        })
      }
    })
  }

  async function loadRows() {
    const at = offset
    const result = await backend.rows(at, pageSize)
    if (offset === at && dataset) rows = result.rows
  }

  function queueValidation() {
    clearTimeout(validateTimer)
    const request = ++validationRequest
    validateTimer = setTimeout(async () => {
      if (!project || !dataset || step !== 1) return
      try {
        const checked = await backend.validate(projectCopy(project))
        if (request === validationRequest) { dataset = checked; await loadRows() }
      } catch (cause) { if (request === validationRequest) error = errorMessage(cause) }
    }, 260)
  }

  function importData(action: 'file'|'sample'|'reparse') {
    return perform(async () => {
      if (!project) return
      const path = action === 'file' ? await pickFile('data') : action === 'sample' ? null : source
      if (action === 'file' && !path) return
      validationRequest++
      clearTimeout(validateTimer)
      const effective = action === 'reparse' ? { ...options } : defaultOptions()
      const imported = await backend.import(path, effective)
      source = path; dataset = imported; options = { ...imported.options }; offset = 0; previewRow = null; rowIssues = []
      change(value => {
        value.data.sourcePath = path
        value.data.importOptions = { ...effective }
        const existing = Object.fromEntries(Object.entries(value.data.mapping).filter(([, header]) => imported.headers.includes(header)))
        value.data.mapping = suggestMapping(placeholderNames(value), imported.headers, existing)
      })
      await loadRows()
      queueValidation()
    })
  }

  function editCell(row: Row, column: number) {
    editingCell = { index: row.index, column }; cellValue = row.values[column]
  }

  async function commitCell(index: number, column: number) {
    if (editingCell?.index !== index || editingCell.column !== column) return
    editingCell = null
    await perform(async () => { await backend.edit(index, column, cellValue, null); await loadRows(); queueValidation() })
  }

  function changeColumnFormat(column: string, format: ColumnFormat) {
    change(value => {
      const formats = value.data.columnFormats ??= {}
      if (format.kind === 'text') delete formats[column]
      else formats[column] = format
    })
  }

  function writeCsv(template: boolean) {
    return perform(async () => {
      const path = await pickDestination('csv', template ? 'template-peserta.csv' : 'peserta-bersih.csv')
      if (path) { await backend.csv(path, template ? (keys.length ? keys : ['nama']) : null); notice = tr('CSV tersimpan','CSV saved') }
    })
  }
</script>

<svelte:window onkeydown={keyboard} />

{#snippet brand()}
  <span class="brand-mark"><ScanLine size={19} strokeWidth={2.4} /></span><strong>CertiForge</strong>
{/snippet}

{#if !project}
  <div class="home">
    <header class="home-header">
      <div class="brand">{@render brand()}</div>
      <div class="home-tools">
        <button class="button quiet" onclick={language} aria-label={tr('ID · Ubah bahasa ke Inggris','EN · Switch language to Indonesian')}>{locale.toUpperCase()} <ChevronDown size={14} /></button>
        <UpdateDialog {locale} disabled={busy} />
      </div>
    </header>
    <main class="home-main">
      <section class="welcome">
        <div class="welcome-copy">
          <h1>{tr('Rancang sertifikat.', 'Design certificates.')}<br />{tr('Siapkan untuk semua.', 'Prepare them for everyone.')}</h1>
          <p>{tr('Atur desain, hubungkan data peserta, dan periksa hasilnya langsung di komputer Anda.',
            'Lay out your design, connect participant data, and check the result on your computer.')}</p>
          <div class="hero-actions">
            <button class="button primary" disabled={busy} onclick={openNew}><Plus size={18} />{tr('Buat Template Baru','New Template')}</button>
            <button class="button" disabled={busy} onclick={() => open()}><FolderOpen size={18} />{tr('Buka Proyek','Open Project')}</button>
          </div>
        </div>
        <div class="certificate-art" aria-hidden="true">
          <div class="paper-back"></div>
          <div class="demo-paper"><div class="certificate-border"><span class="paper-icon"><BadgeCheck size={27} /></span>
            <div class="certificate-title">{tr('Sertifikat','Certificate')}</div><div class="certificate-sub">{tr('PENYELESAIAN PELATIHAN','TRAINING COMPLETION')}</div>
            <div class="certificate-name">André Pratama</div><div class="paper-line"></div>
          </div></div>
        </div>
      </section>

      {#if error}<p class="alert" role="alert">{error}</p>{/if}
      <div class="home-sections">
        <section>
          <div class="section-heading"><h2>{tr('Proyek Terakhir','Recent Projects')}</h2></div>
          {#if recent.length}
            <ul class="recent-list">
              {#each recent as item (item.path)}
                <li><button class="recent-row" onclick={() => open(item.path)} disabled={busy}><FileText size={20} /><span><strong>{item.name}</strong><small>{shortName(item.path)}</small></span><ChevronRight size={17} /></button></li>
              {/each}
            </ul>
          {:else}
            <div class="recent-empty"><FolderOpen size={22} /><p>{tr('Proyek yang dibuka atau disimpan akan muncul di sini.', 'Projects you open or save will appear here.')}</p></div>
          {/if}
          {#if recovery}
            <button class="button quiet recovery" disabled={busy} onclick={recover}><Undo2 size={17} />{tr('Pulihkan simpan otomatis','Restore autosave')}</button>
          {/if}
        </section>
        <section>
          <div class="section-heading"><h2>{tr('Template Siap Pakai','Starter Templates')}</h2></div>
          <div class="starter-list">
            {#each presets as preset (preset.id)}
              <button class="starter" disabled={busy} onclick={() => perform(async () => accept(await backend.newPreset(preset.id, locale === 'en'), null))}>
                <span class="starter-icon"><LayoutTemplate size={22} /></span>
                <span><strong>{tr(preset.title, preset.titleEn)}</strong><small>{preset.paper} · {preset.width > preset.height ? tr('Lanskap','Landscape') : tr('Potret','Portrait')}</small></span><ArrowRight size={18} />
              </button>
            {/each}
          </div>
        </section>
      </div>
    </main>
    <footer class="home-footer"><ShieldCheck size={17} />{tr('Semua data diproses di komputer Anda. Tidak ada data yang diunggah.', 'All data stays on your computer. Nothing is uploaded.')}</footer>
  </div>
{:else}
  <div class="workspace">
    <header class="toolbar">
      <button class="tool" aria-label={tr('Beranda','Home')} title={tr('Beranda','Home')} disabled={exportBusy} onclick={backHome}><ArrowLeft size={19} /></button>
      <div class="toolbar-name"><strong>{project.template.name}</strong><small>{projectPath ? shortName(projectPath) : tr('Proyek baru','New project')}</small></div>
      <nav class="steps" aria-label={tr('Langkah proyek','Project steps')}>
        {#each [tr('Tata Letak','Layout'), tr('Data Peserta','Participant Data'), tr('Pratinjau','Preview'), tr('Ekspor','Export')] as label, index}
          <button class={{ current: step === index }} aria-current={step === index ? 'step' : undefined} disabled={busy || exportBusy || (index === 1 && !project.template.fields.some(field => field.type === 'data')) || (index === 3 && (!dataset || dataset.ready + dataset.warning === 0))} onclick={() => go(index)}>
            <span>{index + 1}</span>{label}
          </button>
        {/each}
      </nav>
      <button class="button compact" onclick={() => saveProject()} disabled={busy || exportBusy} title="Ctrl+S"><Save size={16} />{tr('Simpan','Save')}</button>
    </header>

    {#if error}<div class="alert top-alert" role="alert">{error}<button class="tool" title={tr('Tutup','Close')} aria-label={tr('Tutup','Close')} onclick={() => error = ''}><X size={17} /></button></div>{/if}

    {#if step === 0}
      <main class="editor">
        <aside class="left-pane" aria-label={tr('Alat dan lapisan','Tools and layers')}>
          <div class="pane-section">
            <h2>{tr('Tambah bidang','Add field')}</h2>
            <div class="field-tools">
              {#each fieldKinds as kind}
                {const Icon = $derived(icons[kind])}
                <button class="field-tool" onclick={() => add(kind)}><Icon size={19} />{kindName(kind)}</button>
              {/each}
            </div>
          </div>
          <div class="pane-section layer-pane">
            <h2><Layers size={16} />{tr('Lapisan','Layers')}</h2>
            {#if project.template.fields.length === 0}<p class="muted">{tr('Tambahkan bidang untuk mulai.', 'Add a field to get started.')}</p>{/if}
            {#each [...project.template.fields].reverse() as field, index (field.id)}
              {const Icon = $derived(icons[field.type])}
              <div class={['layer-row', { active: selected.includes(field.id) }]}>
                <button class="layer-name" aria-pressed={selected.includes(field.id)} title={field.name} onclick={(event) => select(field.id, event.shiftKey)}>
                  <Icon size={16} /><span>{field.name}</span>
                </button>
                <button class="tool mini" title={tr('Naik','Move up')} aria-label={tr('Naik','Move up')} disabled={index === 0} onclick={() => reorder(field.id, 1)}><ArrowUp size={13} /></button>
                <button class="tool mini" title={tr('Turun','Move down')} aria-label={tr('Turun','Move down')} disabled={index === project!.template.fields.length - 1} onclick={() => reorder(field.id, -1)}><ArrowDown size={13} /></button>
                <button class="tool mini" title={field.visible ? tr('Sembunyikan','Hide') : tr('Tampilkan','Show')} aria-label={field.visible ? tr('Sembunyikan','Hide') : tr('Tampilkan','Show')} onclick={() => patchField(field.id, { visible: !field.visible })}>
                  {#if field.visible}<Eye size={14} />{:else}<EyeOff size={14} />{/if}
                </button>
              </div>
            {/each}
          </div>
        </aside>
        <section class="canvas">
          <div class="canvas-toolbar">
            <div class="tool-cluster">
              <button class="tool" title="Ctrl+Z" aria-label={tr('Urungkan','Undo')} disabled={!previous.length} onclick={() => undo()}><Undo2 size={17} /></button>
              <button class="tool" title="Ctrl+Y" aria-label={tr('Ulangi','Redo')} disabled={!future.length} onclick={() => undo(true)}><Redo2 size={17} /></button>
              <span class="toolbar-divider"></span>
              <button class="tool" aria-label={tr('Hapus bidang','Delete fields')} disabled={!selected.length} onclick={remove}><Trash2 size={16} /></button>
            </div>
            <div class="tool-cluster">
              <button class="tool" aria-label={tr('Perkecil','Zoom out')} onclick={() => zoom = Math.max(0.4, zoom - .15)}><Minus size={17} /></button>
              <button class="tool zoom-level" aria-label={`${Math.round(zoom * 100)}% · ${tr('Paskan halaman','Fit page')}`} onclick={() => zoom = 1}>{Math.round(zoom * 100)}%</button>
              <button class="tool" aria-label={tr('Perbesar','Zoom in')} onclick={() => zoom = Math.min(3, zoom + .15)}><Plus size={17} /></button>
            </div>
          </div>
          <Stage template={project.template} {preview} {selected} {zoom} label={tr('Tambah garis bantu','Add guide')}
            {select} commit={patchField} align={guidesEnabled} guides={showGuides ? guides : { v: [], h: [] }}
            guide={(axis, value) => guides = { ...guides, [axis]: [...new Set([...guides[axis], value])] }} />
          {#if previewProblem}<p class="preview-alert" role="status">{previewProblem}</p>
          {:else if preview?.warnings.length}<p class="preview-alert" role="status">{preview.warnings.join(' · ')}</p>{/if}
          <div class="canvas-footer"><span>{project.template.page.width / 100} × {project.template.page.height / 100} mm</span><span>{tr('Alt untuk menggeser tanpa snap','Alt to drag without snapping')}</span></div>
        </section>

        <aside class="right-pane" aria-label={tr('Properti','Properties')}>
          <div class="pane-section">
            <h2>{selected.length > 1 ? tr('Bidang Terpilih','Selected Fields') : activeField ? tr('Properti Bidang','Field Properties') : tr('Properti Halaman','Page Properties')}</h2>
            {#if selected.length > 1}
              <p>{selected.length} {tr('bidang terpilih','fields selected')}</p>
              <div class="two-cols">
                {#each [ ['left', tr('Kiri','Left')], ['center', tr('Tengah X','Center X')], ['right', tr('Kanan','Right')],
                  ['top', tr('Atas','Top')], ['middle', tr('Tengah Y','Center Y')], ['bottom', tr('Bawah','Bottom')],
                  ['across', tr('Sebar X','Distribute X')], ['down', tr('Sebar Y','Distribute Y')] ] as [mode, label]}
                  <button class="button compact" disabled={selected.length < 3 && (mode === 'across' || mode === 'down')}
                    onclick={() => alignSelection(mode as Parameters<typeof alignSelection>[0])}>{label}</button>
                {/each}
              </div>
              <button class="button full" onclick={duplicate}>{tr('Duplikat','Duplicate')}</button>
            {:else if activeField}
              {const field = $derived(activeField)}
              {#key field.id}
                <label class="control">{tr('Nama bidang','Field name')}
                  <input id="field-name" value={field.name} maxlength="80" onchange={(event) => {
                    const name = event.currentTarget.value.trim()
                    if (name && !project!.template.fields.some(other => other.id !== field.id && other.name === name)) patchField(field.id, { name })
                    else { event.currentTarget.value = field.name; error = tr('Nama bidang harus unik dan tidak kosong.','Use a unique, non-empty field name.') }
                  }} />
                </label>
                <div class="two-cols">
                  {#each [['X (mm)', 'x'], ['Y (mm)', 'y'], [tr('Lebar (mm)','Width (mm)'), 'w'], [tr('Tinggi (mm)','Height (mm)'), 'h']] as item}
                    {const dimension = $derived(item[1] as 'x'|'y'|'w'|'h')}
                    <Measure label={item[0]} value={field[dimension]} min={dimension === 'w' || dimension === 'h' ? 1 : -120000} max={120000} changed={(value) => patchField(field.id, { [dimension]: value })} />
                  {/each}
                  <Measure label={tr('Rotasi (°)','Rotation (°)')} value={field.rotation * 100} min={-36000} max={36000} changed={(value) => patchField(field.id, { rotation: Math.round(value / 100) })} />
                  <button class="button position-lock" onclick={() => patchField(field.id, { locked: !field.locked })} aria-pressed={field.locked}>
                    {#if field.locked}<Lock size={15} />{:else}<Unlock size={15} />{/if}{tr('Kunci','Lock')}
                  </button>
                </div>

                {#if field.style}
                  {const style = $derived(field.style)}
                  <div class="property-rule"></div>
                  {#if field.text !== undefined}<label class="control">{tr('Konten','Content')}<textarea rows="2" value={field.text} onchange={(event) => patchField(field.id, { text: event.currentTarget.value })}></textarea></label>{/if}
                  {#if field.number}
                    {const number = $derived(field.number)}
                    <label class="control">{tr('Kunci token','Token key')}<input value={number.key} onchange={(event) => {
                      const key = event.currentTarget.value.trim()
                      if (/^[a-z][a-z0-9_]*$/.test(key) && !project!.template.fields.some(other => other.id !== field.id && other.number?.key === key)) patchField(field.id, { number: { ...number, key } })
                      else { event.currentTarget.value = number.key; error = tr('Kunci token harus unik dan memakai huruf kecil, angka, atau garis bawah.', 'Use a unique token key with lowercase letters, digits, or underscores.') }
                    }} /></label>
                    <div class="two-cols"><label class="control">Prefix<input value={number.prefix} onchange={(event) => patchField(field.id, { number: { ...number, prefix: event.currentTarget.value } })} /></label>
                      <label class="control">Suffix<input value={number.suffix} onchange={(event) => patchField(field.id, { number: { ...number, suffix: event.currentTarget.value } })} /></label></div>
                    <div class="two-cols"><label class="control">{tr('Mulai dari','Start from')}<input type="number" min="0" max="4294967295" value={number.start} onchange={(event) => {
                      const start = event.currentTarget.valueAsNumber
                      if (Number.isInteger(start) && start >= 0 && start <= 4294967295) patchField(field.id, { number: { ...number, start } })
                    }} /></label><label class="control">{tr('Digit minimum','Minimum digits')}<input type="number" min="0" max="20" value={number.padding} onchange={(event) => {
                      const padding = event.currentTarget.valueAsNumber
                      if (Number.isInteger(padding) && padding >= 0 && padding <= 20) patchField(field.id, { number: { ...number, padding } })
                    }} /></label></div>
                  {/if}
                  <label class="control">Font<select value={style.fontFamily} onchange={(event) => patchField(field.id, { style: { ...style, fontFamily: event.currentTarget.value } })}>
                    <option>Plus Jakarta Sans</option>{#each [...new Set(project.template.fonts.map(font => font.family))] as family}<option>{family}</option>{/each}
                  </select></label>
                  <button class="button compact full" disabled={busy} onclick={() => addFieldAsset(field, 'font')}><Plus size={15} />{tr('Tambahkan font','Add font')}</button>
                  <div class="two-cols">
                    <Measure label={tr('Ukuran (pt)','Size (pt)')} value={style.fontSize} min={1} max={100000} changed={(fontSize) => {
                      const fit = typeof field.fit === 'object' ? { ...field.fit, minFontSize: Math.min(field.fit.minFontSize, fontSize) } : field.fit
                      patchField(field.id, { style: { ...style, fontSize }, fit })
                    }} />
                    <label class="control">{tr('Ketebalan','Weight')}<select value={style.weight} onchange={(event) => patchField(field.id, { style: { ...style, weight: Number(event.currentTarget.value) } })}>
                      <option value={400}>400</option><option value={600}>600</option><option value={700}>700</option>
                    </select></label>
                    <label class="control">{tr('Rata teks','Alignment')}<select value={style.align} onchange={(event) => patchField(field.id, { style: { ...style, align: event.currentTarget.value as typeof style.align } })}>
                      <option value="left">{tr('Kiri','Left')}</option><option value="center">{tr('Tengah','Center')}</option><option value="right">{tr('Kanan','Right')}</option>
                    </select></label>
                    <label class="control">{tr('Warna','Color')}<input type="color" value={style.color} onchange={(event) => patchField(field.id, { style: { ...style, color: event.currentTarget.value } })} /></label>
                  </div>
                  <label class="check"><input type="checkbox" checked={style.italic} onchange={(event) => patchField(field.id, { style: { ...style, italic: event.currentTarget.checked } })} />{tr('Miring','Italic')}</label>
                  <details class="advanced">
                    <summary>{tr('Jarak dan posisi teks','Text spacing and position')}</summary>
                    <label class="control">{tr('Posisi vertikal','Vertical Position')}<select value={style.valign} onchange={(event) => patchField(field.id, { style: { ...style, valign: event.currentTarget.value as typeof style.valign } })}>
                      <option value="top">{tr('Atas','Top')}</option><option value="middle">{tr('Tengah','Middle')}</option><option value="bottom">{tr('Bawah','Bottom')}</option>
                    </select></label>
                    <label class="control">{tr('Tinggi baris (%)','Line Height (%)')}<input type="number" min="50" max="400" value={style.lineHeightPct} onchange={(event) => {
                      const lineHeightPct = event.currentTarget.valueAsNumber
                      if (Number.isInteger(lineHeightPct) && lineHeightPct >= 50 && lineHeightPct <= 400) patchField(field.id, { style: { ...style, lineHeightPct } })
                    }} /></label>
                    <Measure label={tr('Jarak huruf (pt)','Letter Spacing (pt)')} value={style.letterSpacing} min={-10000} max={10000} changed={(letterSpacing) => patchField(field.id, { style: { ...style, letterSpacing } })} />
                  </details>
                  {#if typeof field.fit === 'object'}
                    {const fit = $derived(field.fit)}
                    <label class="control">{tr('Penyesuaian teks','Text fitting')}<select value={fit.mode} onchange={(event) => patchField(field.id, { fit: { ...fit, mode: event.currentTarget.value as typeof fit.mode } })}>
                      <option value="wrapShrink">{tr('Bungkus dan kecilkan','Wrap and shrink')}</option><option value="shrink">{tr('Kecilkan','Shrink')}</option><option value="none">{tr('Tetap','Fixed')}</option>
                    </select></label>
                    <Measure label={tr('Ukuran minimum (pt)','Minimum size (pt)')} value={fit.minFontSize} min={1} max={style.fontSize} changed={(minFontSize) => patchField(field.id, { fit: { ...fit, minFontSize } })} />
                    {#if fit.mode === 'wrapShrink'}
                      <label class="control">{tr('Baris maksimum','Maximum Lines')}<input type="number" min="1" max="255" value={fit.maxLines} onchange={(event) => {
                        const maxLines = event.currentTarget.valueAsNumber
                        if (Number.isInteger(maxLines) && maxLines >= 1 && maxLines <= 255) patchField(field.id, { fit: { ...fit, maxLines } })
                      }} /></label>
                    {/if}
                  {/if}
                {:else if field.type === 'qr'}
                  <label class="control">{tr('Isi QR','QR Content')}<textarea rows="3" value={field.content} onchange={(event) => patchField(field.id, { content: event.currentTarget.value })}></textarea></label>
                  <div class="two-cols"><label class="control">{tr('Koreksi','Correction')}<select value={field.ecc} onchange={(event) => patchField(field.id, { ecc: event.currentTarget.value as Field['ecc'] })}>
                    {#each ['L','M','Q','H'] as level}<option>{level}</option>{/each}
                  </select></label><label class="control">Quiet zone<input type="number" min="4" max="32" value={field.quietZoneModules} onchange={(event) => {
                    const quietZoneModules = event.currentTarget.valueAsNumber
                    if (Number.isInteger(quietZoneModules) && quietZoneModules >= 4 && quietZoneModules <= 32) patchField(field.id, { quietZoneModules })
                  }} /></label></div>
                  <div class="two-cols">
                    <label class="control">{tr('Warna depan','Foreground')}<input type="color" value={field.foreground} onchange={(event) => patchField(field.id, { foreground: event.currentTarget.value })} /></label>
                    <label class="control">{tr('Warna latar','Background')}<input type="color" value={field.background} onchange={(event) => patchField(field.id, { background: event.currentTarget.value })} /></label>
                  </div>
                {:else if field.source}
                  <label class="control">{tr('Kolom sumber','Source Column')}<input value={field.source.kind === 'column' ? field.source.column : ''} onchange={(event) => patchField(field.id, { source: { kind: 'column', column: event.currentTarget.value } })} /></label>
                  <button class="button full" disabled={busy} onclick={() => addFieldAsset(field, 'image')}><Image size={16} />{tr('Pilih gambar','Choose image')}</button>
                  <label class="control">{tr('Skala gambar','Image Fit')}<select value={field.fit} onchange={(event) => patchField(field.id, { fit: event.currentTarget.value as 'contain'|'cover' })}>
                    <option value="contain">{tr('Paskan','Contain')}</option><option value="cover">{tr('Isi penuh','Cover')}</option>
                  </select></label>
                {/if}
              {/key}
            {:else}
              <label class="control">{tr('Nama proyek','Project name')}<input value={project.template.name} onchange={(event) => {
                const name = event.currentTarget.value.trim()
                if (name) change(value => { value.template.name = name })
              }} /></label>
              <label class="control">{tr('Kertas','Paper')}<select aria-label={tr('Preset kertas','Paper preset')} onchange={(event) => {
                const size = paper[event.currentTarget.value as keyof typeof paper]
                if (!size) return
                change(value => {
                  const wide = value.template.page.width >= value.template.page.height
                  ;[value.template.page.width, value.template.page.height] = wide ? [size[1], size[0]] : size
                  value.template.page.margin = Math.min(value.template.page.margin, Math.floor(size[0] / 2))
                })
              }}><option value="">{tr('Pilih preset','Choose preset')}</option>{#each Object.keys(paper) as name}<option>{name}</option>{/each}</select></label>
              <div class="two-cols">
                <Measure label={tr('Lebar (mm)','Width (mm)')} value={project.template.page.width} min={100} max={60000} changed={(width) => change(value => {
                  value.template.page.width = width
                  value.template.page.margin = Math.min(value.template.page.margin, Math.floor(width / 2))
                })} />
                <Measure label={tr('Tinggi (mm)','Height (mm)')} value={project.template.page.height} min={100} max={60000} changed={(height) => change(value => {
                  value.template.page.height = height
                  value.template.page.margin = Math.min(value.template.page.margin, Math.floor(height / 2))
                })} />
              </div>
              <Measure label={tr('Margin (mm)','Margin (mm)')} value={project.template.page.margin} max={Math.floor(Math.min(project.template.page.height, project.template.page.width) / 2)}
                changed={(margin) => change(value => { value.template.page.margin = margin })} />
              <div class="property-rule"></div>
              <button class="button full" disabled={busy} onclick={replaceBackground}><Image size={17} />{tr('Pilih latar','Choose background')}</button>
              {#if project.template.background}<button class="button full quiet" onclick={() => change(value => { value.template.background = null })}>{tr('Hapus latar','Remove background')}</button>{/if}
              <label class="check"><input type="checkbox" bind:checked={guidesEnabled} />{tr('Snap ke garis dan tepi','Snap to guides and edges')}</label>
              <label class="check"><input type="checkbox" bind:checked={showGuides} />{tr('Tampilkan garis bantu','Show guides')}</label>
              {#if guides.h.length || guides.v.length}<button class="button quiet full" onclick={() => guides = { v: [], h: [] }}>{tr('Hapus garis bantu','Clear guides')}</button>{/if}
            {/if}
          </div>
        </aside>
      </main>
    {:else if step === 1}
      <main class="data-layout">
        <div class="data-main">
          <h1>{tr('Data Peserta','Participant Data')}</h1>
          <div class="data-actions">
            <button class="button primary" disabled={busy} onclick={() => importData('file')}><FolderOpen size={17} />{tr('Pilih File Data','Choose Data File')}</button>
            <button class="button" disabled={busy} onclick={() => importData('sample')}><Table size={17} />{tr('Data Contoh','Sample Data')}</button>
            <button class="button quiet" disabled={busy} onclick={() => writeCsv(true)}><Download size={17} />{tr('Unduh Templat CSV','Download CSV Template')}</button>
          </div>
          {#if dataset}
            <div class="data-summary"><strong>{source ? shortName(source) : tr('Data Contoh','Sample Data')}</strong>
              <span>{dataset.ready + dataset.warning} / {dataset.total} {tr('baris siap diekspor','exportable rows')}</span>
              <span>{dataset.warning} {tr('perhatian','warnings')} · {dataset.error} {tr('perbaiki','to fix')} · {dataset.skipped} {tr('dilewati','skipped')}</span>
            </div>
            {#if dataset.headers.length === 1}<p class="alert">{tr('Hanya terdeteksi satu kolom. Periksa pemisah data.', 'Only one column detected. Check the delimiter.')}</p>{/if}
            <div class="table-scroll">
              <table><thead><tr><th scope="col">#</th><th scope="col">Status</th>{#each dataset.headers as heading}<th scope="col">{heading}</th>{/each}<th scope="col">{tr('Tindakan','Action')}</th></tr></thead>
                <tbody>{#each rows as row (row.index)}
                  <tr><td>{row.index}</td><td><button class={['status-chip', { ready: row.status === 'ready', problem: row.status === 'error' }]}
                    onclick={() => { rowIssues = row.issues; previewRow = row.index }}>{statusLabel(row.status)}</button></td>
                    {#each row.values as cell, column}
                      <td>{#if editingCell?.index === row.index && editingCell?.column === column}
                        <input aria-label={dataset.headers[column]} bind:value={cellValue} {@attach focusCell} onblur={() => commitCell(row.index, column)} onkeydown={(event) => {
                          if (event.key === 'Enter') { event.preventDefault(); void commitCell(row.index, column) }
                          if (event.key === 'Escape') editingCell = null
                        }} />
                      {:else}<button class="cell" title={cell} onclick={() => editCell(row, column)}>{(row.displayValues?.[column] ?? cell) || '—'}</button>{/if}</td>
                    {/each}
                    <td><button class="button compact quiet" disabled={busy} onclick={() => perform(async () => {
                      await backend.edit(row.index, null, null, row.status !== 'skipped'); await loadRows(); queueValidation()
                    })}>{row.status === 'skipped' ? tr('Aktifkan','Enable') : tr('Lewati','Skip')}</button></td>
                  </tr>
                {/each}</tbody>
              </table>
            </div>
            <div class="data-pagination">
              <button class="button compact" disabled={offset === 0} aria-label={tr('Halaman sebelumnya','Previous page')} onclick={() => { offset -= pageSize; void loadRows() }}><ChevronLeft size={16} /></button>
              <span>{dataset.total ? offset + 1 : 0}–{Math.min(offset + pageSize, dataset.total)} / {dataset.total}</span>
              <button class="button compact" disabled={offset + pageSize >= dataset.total} aria-label={tr('Halaman berikutnya','Next page')} onclick={() => { offset += pageSize; void loadRows() }}><ChevronRight size={16} /></button>
              <button class="button quiet compact clean-button" disabled={busy} onclick={() => writeCsv(false)}><Save size={16} />{tr('Simpan Data Bersih','Save Clean Data')}</button>
            </div>
            {#if rowIssues.length}<ul class="row-issues">{#each rowIssues as issue}<li>{issue}</li>{/each}</ul>{/if}
          {:else}
            <div class="data-empty"><Table size={35} /><h2>{tr('Belum ada data','No data loaded')}</h2><p>{tr('Impor CSV, Excel, atau ODS, atau coba dengan data contoh.', 'Import CSV, Excel, or ODS, or try sample data.')}</p></div>
          {/if}
        </div>
        <aside class="right-pane data-pane">
          <div class="pane-section"><h2>{tr('Pengaturan Impor','Import Settings')}</h2>
            {#if dataset && source}
              {#if /\.(csv|tsv)$/i.test(source)}
                <label class="control">{tr('Pemisah','Delimiter')}<select value={options.delimiter ?? ''} onchange={(event) => options.delimiter = event.currentTarget.value || null}>
                  <option value="">{tr('Otomatis','Automatic')}</option><option value=";">{tr('Titik koma','Semicolon')}</option><option value=",">{tr('Koma','Comma')}</option><option value={'\t'}>Tab</option><option value="|">Pipe</option>
                </select></label>
                <label class="control">Encoding<select value={options.encoding ?? ''} onchange={(event) => options.encoding = event.currentTarget.value || null}>
                  <option value="">{tr('Otomatis','Automatic')}</option><option value="utf-8">UTF-8</option><option value="utf-16le">UTF-16 LE</option><option value="windows-1252">Windows-1252</option>
                </select></label>
              {:else}<label class="control">Sheet<input value={options.sheet ?? ''} oninput={(event) => options.sheet = event.currentTarget.value || null} /></label>{/if}
              <label class="control">{tr('Baris judul kolom','Header row')}<input type="number" min="1" value={options.headerRow} onchange={(event) => options.headerRow = Math.max(1, event.currentTarget.valueAsNumber || 1)} /></label>
              <label class="check"><input type="checkbox" bind:checked={options.hasHeader} />{tr('Data memiliki judul kolom','Data has headers')}</label>
              <button class="button full" disabled={busy} onclick={() => importData('reparse')}>{tr('Terapkan','Apply')}</button>
            {:else}<p class="muted">{tr('Pilih file untuk menyesuaikan format impor.', 'Choose a file to adjust import settings.')}</p>{/if}
          </div>
          <ColumnSettings headers={dataset?.headers ?? []} formats={project.data.columnFormats ?? {}} {locale} changed={changeColumnFormat} />
          <div class="pane-section">
            <h2>{tr('Pemetaan Kolom','Column Mapping')}</h2>
            {#each keys as key}
              <label class="control">{key}<select disabled={!dataset} value={project.data.mapping[key] ?? ''} onchange={(event) => {
                const value = event.currentTarget.value
                change(draft => { if (value) draft.data.mapping[key] = value; else delete draft.data.mapping[key] })
              }}><option value="">{tr('Nama kolom sama','Same column name')}</option>{#each dataset?.headers ?? [] as header}<option>{header}</option>{/each}</select></label>
            {/each}
          </div>
        </aside>
      </main>
    {:else if step === 2}
      <PreviewStep {locale} hasData={!!dataset} sample={!source} column={project.data.mapping.nama ?? null} row={previewRow} {preview}
        problem={previewProblem} onSelect={(row) => { previewRow = row; preview = null; previewProblem = ''; refreshPreview() }} />
    {:else}
      <ExportStep {locale} {project} onSettings={(settings) => {
        if (project) { project.export = settings; dirty = true; scheduleSave() }
      }} onBusy={(value) => exportBusy = value} />
    {/if}

    <footer class="editor-footer">
      <span role="status">{busy ? tr('Memproses…','Working…') : notice || (dirty ? tr('Perubahan proyek','Project changes') : '')}</span>
      <div>
        {#if step > 0}<button class="button" disabled={exportBusy || (step === 2 && !project.template.fields.some(field => field.type === 'data'))} onclick={() => go(step - 1)}><ChevronLeft size={17} />{tr('Kembali','Back')}</button>{/if}
        <button class="button quiet" disabled={busy || exportBusy} onclick={() => saveProject(true)}>{tr('Simpan & Keluar','Save & Close')}</button>
        {#if step === 0}
          <button class="button primary" title={project.template.fields.some(field => field.type === 'data') ? '' : tr('Tambahkan bidang Teks Data','Add a Data Text field')}
            disabled={!project.template.fields.some(field => field.type === 'data') || busy} onclick={() => go(1)}>{tr('Lanjut ke Data Peserta','Continue to Participant Data')}<ArrowRight size={17} /></button>
        {:else if step === 1}
          <button class="button primary" disabled={busy} onclick={() => go(2)}>{tr('Lanjut ke Pratinjau','Continue to Preview')}<ArrowRight size={17} /></button>
        {:else if step === 2}
          <button class="button primary" disabled={!dataset || dataset.ready + dataset.warning === 0 || busy} onclick={() => go(3)}>{tr('Lanjut ke Ekspor','Continue to Export')}<ArrowRight size={17} /></button>
        {/if}
      </div>
    </footer>
  </div>
{/if}

<dialog bind:this={fileDialog} class="new-dialog">
  <form onsubmit={(event) => { event.preventDefault(); if (draftName.trim()) void create(false) }}>
    <div class="modal-heading"><h2>{tr('Buat Template Baru','New Template')}</h2><button type="button" class="tool" aria-label={tr('Tutup','Close')} onclick={() => fileDialog.close()}><X size={19} /></button></div>
    <label class="control">{tr('Nama template','Template Name')}<input required maxlength="80" bind:value={draftName} /></label>
    <div class="two-cols">
      <label class="control">{tr('Kertas','Paper')}<select bind:value={draftPaper}>
        {#each Object.entries(paper) as [name, size]}<option value={name}>{name === 'F4' ? 'F4/Folio' : name} ({size[0] / 100} × {size[1] / 100} mm)</option>{/each}
      </select></label>
      <label class="control">{tr('Orientasi','Orientation')}<select bind:value={landscape}><option value={true}>{tr('Lanskap','Landscape')}</option><option value={false}>{tr('Potret','Portrait')}</option></select></label>
    </div>
    <button class="asset-picker" type="button" disabled={busy} onclick={() => perform(async () => { draftAsset = await pickFile('background') ?? draftAsset })}>
      <FilePlus size={23} /><span><strong>{draftAsset ? shortName(draftAsset) : tr('Pilih latar sertifikat','Choose a certificate background')}</strong><small>PNG, JPEG, PDF</small></span>
    </button>
    {#if draftAsset?.toLowerCase().endsWith('.pdf')}<label class="control">{tr('Halaman PDF','PDF page')}<input type="number" bind:value={draftPdfPage} min="1" max="65535" /></label>{/if}
    {#if draftAsset}<label class="check"><input type="checkbox" bind:checked={matchBackground} />{tr('Sesuaikan rasio halaman dengan latar', 'Match the background aspect ratio')}</label>{/if}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    <div class="modal-footer"><button class="button" type="button" onclick={() => fileDialog.close()}>{tr('Batal','Cancel')}</button><button class="button primary" disabled={busy || !draftName.trim()} type="submit">{tr('Buat Template','Create Template')}<ArrowRight size={17} /></button></div>
  </form>
</dialog>

<script lang="ts" module>
  function focusCell(node: HTMLInputElement) { node.focus(); node.select() }
</script>
