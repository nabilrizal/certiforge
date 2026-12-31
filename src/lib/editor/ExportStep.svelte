<script lang="ts">
  import { onDestroy, tick } from 'svelte'
  import { Download, FileText, FolderOpen, Pause, Play, RotateCcw, X } from 'lucide-svelte'
  import { backend, errorMessage, pickDirectory } from './bridge'
  import { projectCopy } from './model'
  import type { Project } from './model'
  import type { Action, Conflict, ExportStatus, Inspection, Retry } from './export-model'

  let { project, locale, onSettings, onBusy }: {
    project: Project
    locale: 'id' | 'en'
    onSettings: (settings: Project['export']) => void
    onBusy: (busy: boolean) => void
  } = $props()
  const tr = (id: string, en: string) => locale === 'en' ? en : id
  let folder = $state<string | null>(null)
  let conflict = $state<Conflict>('rename')
  let inspection = $state<Inspection | null>(null)
  let status = $state<ExportStatus | null>(null)
  let error = $state('')
  let inspectError = $state('')
  let inspecting = $state(true)
  let working = $state(false)
  let confirmingCancel = $state(false)
  let dialog: HTMLDialogElement
  let progressDialog: HTMLDialogElement
  let resultHeading = $state<HTMLHeadingElement>()
  let startButton: HTMLButtonElement
  let pauseButton = $state<HTMLButtonElement>()
  let keepRunningButton = $state<HTMLButtonElement>()
  let cancelButton = $state<HTMLButtonElement>()
  let poll: ReturnType<typeof setTimeout> | undefined
  let destroyed = false
  let generation = 0
  let result = $derived(status?.result)
  let active = $derived(status?.active ?? false)
  let phases = $derived({
    preparing: tr('Menyiapkan berkas', 'Preparing files'),
    writing: tr('Menulis PDF', 'Writing PDFs'),
    combining: tr('Menggabungkan PDF', 'Combining PDFs'),
    archiving: tr('Membuat ZIP', 'Creating ZIP')
  })
  let eta = $derived(status && status.active && !status.paused && !status.cancelling &&
    status.phase === 'writing' && status.elapsedSeconds >= 5 && status.done >= 5 && status.done < status.total
    ? Math.max(1, Math.ceil((status.total - status.done) * status.elapsedSeconds / status.done)) : null)

  $effect(() => {
    const snapshot = projectCopy(project)
    const destination = folder
    const request = ++generation
    inspecting = true
    inspectError = ''
    const timer = setTimeout(async () => {
      try {
        const next = await backend.inspectExport(snapshot, destination)
        if (request === generation) inspection = next
      } catch (cause) {
        if (request === generation) { inspection = null; inspectError = errorMessage(cause) }
      } finally {
        if (request === generation) inspecting = false
      }
    }, 230)
    return () => { clearTimeout(timer); generation++ }
  })

  $effect(() => {
    if (active && !progressDialog.open) progressDialog.showModal()
    else if (!active && progressDialog.open) progressDialog.close()
  })

  onDestroy(() => { destroyed = true; clearTimeout(poll) })

  function update(next: ExportStatus) {
    clearTimeout(poll)
    if (destroyed) return
    status = next
    onBusy(next.active)
    if (next.active) schedulePoll(next.id)
  }

  function schedulePoll(id: string) {
    poll = setTimeout(async () => {
      if (working) { schedulePoll(id); return }
      try {
        const next = await backend.exportStatus(id)
        if (status?.id === id && !working) update(next)
      } catch (cause) {
        if (destroyed || status?.id !== id || working) return
        error = errorMessage(cause)
        schedulePoll(id)
      }
    }, 300)
  }

  async function askFolder() {
    try { folder = (await pickDirectory()) ?? folder }
    catch (cause) { error = errorMessage(cause) }
  }

  async function run(operation: () => Promise<ExportStatus>, starting = false) {
    if (working) return
    working = true
    error = ''
    clearTimeout(poll)
    if (starting) onBusy(true)
    try { update(await operation()) }
    catch (cause) {
      error = errorMessage(cause)
      onBusy(active)
      if (status?.active) schedulePoll(status.id)
    } finally { working = false }
  }

  async function start(confirmed: boolean) {
    if (!folder || inspecting || !inspection?.ready) return
    const destination = folder
    if (inspection.conflicts && !confirmed) { dialog.showModal(); return }
    if (dialog.open) dialog.close()
    await run(() => backend.startExport(projectCopy(project), destination, conflict, confirmed), true)
  }

  async function control(action: Action) {
    if (!status) return
    const id = status.id
    confirmingCancel = false
    await run(() => backend.controlExport(id, action))
    await tick()
    if (active && action !== 'cancel') pauseButton?.focus()
  }

  async function confirmCancel(show: boolean) {
    confirmingCancel = show
    await tick()
    if (show) keepRunningButton?.focus()
    else cancelButton?.focus()
  }

  function retry(mode: Retry) {
    if (!status) return
    const id = status.id
    return run(() => backend.retryExport(id, mode), true)
  }

  async function reveal(report: boolean) {
    if (!status) return
    try { await backend.revealExport(status.id, report) }
    catch (cause) { error = errorMessage(cause) }
  }
</script>

<main class="export-page">
  <h1>{tr('Ekspor', 'Export')}</h1>
  {#if error || inspectError}<p class="alert" role="alert">{error || inspectError}</p>{/if}
  <div class="export-grid">
    <section class="export-panel" aria-labelledby="export-settings-title">
      <h2 id="export-settings-title">{tr('Pengaturan berkas', 'File settings')}</h2>
      <label class="control">{tr('Pola nama PDF', 'PDF filename pattern')}
        <input value={project.export.namingPattern} disabled={active || working} maxlength="240"
          oninput={(event) => onSettings({ ...project.export, namingPattern: event.currentTarget.value })} />
      </label>
      <p class="muted">{tr('Contoh', 'Example')} <code>{'{nama}_{nomor}.pdf'}</code></p>
      <label class="export-option"><input type="checkbox" checked={project.export.createZip} disabled={active || working}
        onchange={(event) => onSettings({ ...project.export, createZip: event.currentTarget.checked })} />
        {tr('Buat arsip ZIP', 'Create ZIP archive')}</label>
      <label class="export-option"><input type="checkbox" checked={project.export.combinePdf} disabled={active || working}
        onchange={(event) => onSettings({ ...project.export, combinePdf: event.currentTarget.checked })} />
        {tr('Buat satu PDF gabungan', 'Create a combined PDF')}</label>
      <label class="control">{tr('Jika berkas sudah ada', 'If a file already exists')}
        <select bind:value={conflict} disabled={active || working}>
          <option value="rename">{tr('Simpan dengan nama berbeda', 'Keep both with different names')}</option>
          <option value="skip">{tr('Lewati berkas yang sudah ada', 'Skip existing files')}</option>
          <option value="overwrite">{tr('Timpa berkas tujuan', 'Overwrite destination files')}</option>
        </select>
      </label>
      <button class="button" onclick={askFolder} disabled={active || working}><FolderOpen size={17} />{tr('Pilih Folder Tujuan', 'Choose Output Folder')}</button>
      {#if folder}<p class="export-path" title={folder}>{folder}</p>{/if}
    </section>

    <section class="export-panel" aria-labelledby="export-summary-title">
      <h2 id="export-summary-title">{tr('Berkas yang akan dibuat', 'Files to create')}</h2>
      <p role="status">
        {#if inspecting}{tr('Memeriksa data…', 'Checking data…')}
        {:else if inspection}{tr(`${inspection.ready} siap · ${inspection.excluded} dikecualikan`, `${inspection.ready} ready · ${inspection.excluded} excluded`)}
        {/if}
      </p>
      {#if inspection?.names.length}<ul class="export-file-list">{#each inspection.names as name}<li>{name}</li>{/each}</ul>{/if}
      {#if inspection?.issues.length}<ul class="export-file-list">{#each inspection.issues as issue}<li>{issue}</li>{/each}</ul>{/if}
      {#if inspection?.conflicts}
        <p class="muted">{tr(`${inspection.conflicts} berkas tujuan sudah ada.`, `${inspection.conflicts} destination files already exist.`)}</p>
      {/if}
      <button class="button primary" bind:this={startButton} disabled={!folder || !inspection?.ready || inspecting || active || working} onclick={() => start(false)}>
        <Download size={17} />{tr('Mulai Ekspor', 'Start Export')}
      </button>
    </section>
  </div>
  {#if status && !active}
    <section class="export-panel export-job" aria-labelledby="export-status-title">
      <h2 id="export-status-title" tabindex="-1" bind:this={resultHeading}>{tr('Hasil ekspor', 'Export results')}</h2>
      {#if result}
        <p role="status">{result.cancelled ? tr('Ekspor dihentikan.', 'Export stopped.') : tr('Ekspor selesai.', 'Export finished.')}
          {tr(`${result.succeeded} berhasil · ${result.failed} gagal · ${result.skipped} dilewati`, `${result.succeeded} succeeded · ${result.failed} failed · ${result.skipped} skipped`)}</p>
        {#if result.madeZip || result.madeCombined}
          <p>{[result.madeZip ? 'ZIP' : '', result.madeCombined ? tr('PDF gabungan', 'Combined PDF') : ''].filter(Boolean).join(' · ')}</p>
        {/if}
        {#if result.issues.length || result.artifactErrors.length}
          <ul class="export-file-list">
            {#each result.issues as issue}<li>#{issue.row} · {issue.filename} · {issue.message}</li>{/each}
            {#each result.artifactErrors as issue}<li>{issue}</li>{/each}
          </ul>
        {/if}
        <div class="export-actions">
          <button class="button" onclick={() => reveal(false)}><FolderOpen size={17} />{tr('Buka Folder', 'Open Folder')}</button>
          {#if result.reportPath}<button class="button" onclick={() => reveal(true)}><FileText size={17} />{tr('Tampilkan Laporan CSV', 'Show CSV Report')}</button>{/if}
          {#if result.retryable}<button class="button" disabled={working} onclick={() => retry('failed')}><RotateCcw size={17} />{tr(`Ulangi ${result.retryable} Baris Gagal`, `Retry ${result.retryable} Failed Rows`)}</button>{/if}
          {#if result.pending}<button class="button" disabled={working} onclick={() => retry('pending')}><Play size={17} />{tr(`Lanjutkan ${result.pending} Baris`, `Continue ${result.pending} Rows`)}</button>{/if}
        </div>
      {:else if status.error}
        <p class="alert" role="alert">{status.error}</p>
        <button class="button" onclick={() => reveal(false)}><FolderOpen size={17} />{tr('Buka Folder', 'Open Folder')}</button>
      {/if}
    </section>
  {/if}
</main>

<dialog class="new-dialog export-panel" bind:this={progressDialog} aria-labelledby="export-progress-title"
  oncancel={(event) => event.preventDefault()} onclose={() => resultHeading?.focus()}>
  <h2 id="export-progress-title">{tr('Progres ekspor', 'Export progress')}</h2>
  {#if status}
    {#if error}<p class="alert" role="alert">{error}</p>{/if}
    <p role="status">{status.cancelling ? tr('Menghentikan ekspor…', 'Stopping export…') :
      status.paused ? tr('Dijeda', 'Paused') : phases[status.phase]}</p>
    <progress value={status.done} max={Math.max(1, status.total)} aria-labelledby="export-progress-title"></progress>
    <p>{status.done} / {status.total} {tr('baris diproses', 'rows processed')} · {status.failed} {tr('gagal', 'failed')}
      {#if eta !== null} · {tr(`sekitar ${eta} detik lagi`, `about ${eta} seconds remaining`)}{/if}</p>
    <div class="export-actions">
      <button class="button" bind:this={pauseButton} disabled={status.cancelling || working} onclick={() => control(status?.paused ? 'resume' : 'pause')}>
        {#if status.paused}<Play size={16} />{tr('Lanjutkan', 'Resume')}{:else}<Pause size={16} />{tr('Jeda', 'Pause')}{/if}
      </button>
      {#if confirmingCancel}
        <p>{tr('Hentikan ekspor? PDF yang selesai tetap tersimpan.', 'Stop export? Completed PDFs will stay in the folder.')}</p>
        <button class="button" disabled={working} onclick={() => control('cancel')}>{tr('Ya, Hentikan', 'Yes, Stop')}</button>
        <button class="button quiet" bind:this={keepRunningButton} onclick={() => confirmCancel(false)}>{tr('Kembali', 'Go Back')}</button>
      {:else}
        <button class="button" bind:this={cancelButton} disabled={status.cancelling || working} onclick={() => confirmCancel(true)}><X size={16} />{tr('Batalkan', 'Cancel')}</button>
      {/if}
    </div>
  {/if}
</dialog>

<dialog class="new-dialog" bind:this={dialog} aria-labelledby="confirm-files-title"
  onclose={() => startButton.focus()}>
  <h2 id="confirm-files-title">{tr('Berkas tujuan sudah ada', 'Destination files already exist')}</h2>
  <p>{conflict === 'overwrite' ? tr('Berkas tujuan dengan nama yang sama akan ditimpa.', 'Destination files with matching names will be overwritten.') :
    conflict === 'skip' ? tr('Berkas tujuan yang sudah ada akan dilewati.', 'Existing destination files will be skipped.') :
    tr('Berkas baru akan disimpan dengan nama berbeda.', 'New files will use different names.')}</p>
  <div class="export-actions">
    <button class="button" onclick={() => dialog.close()}>{tr('Kembali', 'Go Back')}</button>
    <button class="button primary" onclick={() => start(true)}>{tr('Lanjutkan Ekspor', 'Continue Export')}</button>
  </div>
</dialog>
