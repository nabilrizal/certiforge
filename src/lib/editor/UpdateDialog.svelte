<script lang="ts">
  import { Download, RefreshCw } from 'lucide-svelte'
  import { backend } from './bridge'
  import type { AvailableUpdate } from './bridge'

  let { locale, disabled = false }: { locale: 'id' | 'en'; disabled?: boolean } = $props()
  const tr = (id: string, en: string) => locale === 'en' ? en : id
  let dialog: HTMLDialogElement
  let opener: HTMLButtonElement
  let phase = $state<'checking' | 'current' | 'available' | 'installing' | 'checkError' | 'installError' | 'changed'>('checking')
  let update = $state<AvailableUpdate | null>(null)
  let installing = $derived(phase === 'installing')
  let request = 0

  async function check() {
    const current = ++request
    phase = 'checking'
    update = null
    if (!dialog.open) dialog.showModal()
    try {
      const available = await backend.checkForUpdate()
      if (request !== current) return
      update = available
      phase = available ? 'available' : 'current'
    } catch {
      if (request === current) phase = 'checkError'
    }
  }

  async function install() {
    if (!update || installing) return
    phase = 'installing'
    try {
      await backend.installUpdate(update.version)
    } catch (cause) {
      phase = typeof cause === 'object' && cause !== null && 'code' in cause && cause.code === 'UpdateChanged'
        ? 'changed' : 'installError'
    }
  }
</script>

<button class="button quiet" bind:this={opener} {disabled} onclick={check}>
  <RefreshCw size={16} />{tr('Periksa Pembaruan', 'Check for Updates')}
</button>

<dialog class="new-dialog update-dialog" bind:this={dialog} aria-labelledby="update-title"
  oncancel={(event) => { if (installing) event.preventDefault() }}
  onclose={() => { request++; opener.focus() }}>
  <h2 id="update-title">{tr('Pembaruan CertiForge', 'CertiForge Updates')}</h2>
  {#if phase === 'checking'}
    <p role="status">{tr('Memeriksa pembaruan…', 'Checking for updates…')}</p>
  {:else if phase === 'current'}
    <p role="status">{tr('Anda memakai versi terbaru di kanal beta.', 'You are on the latest beta version.')}</p>
  {:else if phase === 'available' && update}
    <p role="status">{tr(`Versi ${update.version} tersedia.`, `Version ${update.version} is available.`)}</p>
    {#if update.notes}<p class="update-notes">{update.notes}</p>{/if}
    <p>{tr('CertiForge akan ditutup saat pemasangan dimulai.', 'CertiForge will close when installation starts.')}</p>
  {:else if installing}
    <p role="status">{tr('Mengunduh dan memverifikasi pembaruan…', 'Downloading and verifying the update…')}</p>
    <progress aria-label={tr('Pembaruan', 'Update')}></progress>
  {:else if phase === 'checkError'}
    <p class="alert" role="alert">{tr('Pembaruan tidak dapat diperiksa. Periksa koneksi internet lalu coba lagi.', 'Could not check for updates. Check your internet connection and try again.')}</p>
  {:else if phase === 'changed'}
    <p class="alert" role="alert">{tr('Versi yang tersedia berubah. Periksa pembaruan lagi.', 'The available version changed. Check for updates again.')}</p>
  {:else}
    <p class="alert" role="alert">{tr('Pembaruan gagal dipasang. CertiForge tetap dapat digunakan.', 'The update could not be installed. You can keep using CertiForge.')}</p>
  {/if}
  <div class="export-actions">
    <button class="button" disabled={installing} onclick={() => dialog.close()}>{tr('Tutup', 'Close')}</button>
    {#if phase === 'available'}
      <button class="button primary" onclick={install}><Download size={16} />{tr('Unduh dan Pasang', 'Download and Install')}</button>
    {:else if phase === 'checkError' || phase === 'installError' || phase === 'changed'}
      <button class="button primary" onclick={check}>{tr('Periksa Lagi', 'Check Again')}</button>
    {/if}
  </div>
</dialog>
