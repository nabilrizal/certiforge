<script lang="ts">
  import { backend, errorMessage } from './bridge'
  import type { PreviewCatalog, PreviewRow } from './export-model'
  import type { Preview } from './model'

  let { hasData, sample, column, row, preview, problem, locale, onSelect }: {
    hasData: boolean; sample: boolean; column: string | null; row: number | null; preview: Preview | null
    problem: string; locale: 'id' | 'en'; onSelect: (row: number | null) => void
  } = $props()
  const tr = (id: string, en: string) => locale === 'en' ? en : id
  let query = $state('')
  let catalog = $state<PreviewCatalog | null>(null)
  let selected = $state<PreviewRow | null>(null)
  let searchError = $state('')
  let loading = $state(false)
  let options = $derived(selected && !catalog?.rows.some(item => item.index === selected?.index)
    ? [selected, ...(catalog?.rows ?? [])] : catalog?.rows ?? [])
  let position = $derived(options.findIndex(item => item.index === row))

  $effect(() => {
    const word = query
    const nameColumn = column
    if (!hasData) return
    let current = true
    loading = true
    const timer = setTimeout(async () => {
      try {
        const next = await backend.catalog(word, nameColumn)
        if (current) { catalog = next; searchError = '' }
      } catch (cause) {
        if (current) searchError = errorMessage(cause)
      } finally {
        if (current) loading = false
      }
    }, 160)
    return () => { current = false; clearTimeout(timer) }
  })

  function select(value: PreviewRow | null) {
    selected = value
    onSelect(value?.index ?? null)
  }
</script>

<main class="preview-layout">
  <div class="preview-page-controls">
    <h1>{tr('Pratinjau','Preview')}</h1>
    {#if hasData}
      <div class="preview-filters">
        <label class="control">{tr('Cari nama atau nomor baris', 'Search by name or row number')}<input type="search" bind:value={query} /></label>
        <label class="control">{tr('Peserta','Participant')}
          <select value={row ?? ''} onchange={(event) => select(options.find(item => String(item.index) === event.currentTarget.value) ?? null)}>
            <option value="">{tr('Data contoh','Sample data')}</option>
            {#each options as item (item.index)}<option value={item.index}>{item.name} · #{item.index}</option>{/each}
          </select>
        </label>
      </div>
      <div class="export-actions">
        <button class="button" disabled={!catalog?.longest} onclick={() => select(catalog?.longest ?? null)}>{tr('Nama Terpanjang','Longest Name')}</button>
        <button class="button" disabled={!catalog?.problem} onclick={() => select(catalog?.problem ?? null)}>{tr('Baris dengan Masalah','Row with Issues')}</button>
        <button class="button" disabled={position < 1} onclick={() => select(options[position - 1] ?? null)}>{tr('Baris Sebelumnya','Previous Row')}</button>
        <button class="button" disabled={position + 1 >= options.length} onclick={() => select(options[position + 1] ?? null)}>{tr('Baris Berikutnya','Next Row')}</button>
      </div>
      {#if searchError}<p role="alert">{searchError}</p>
      {:else if query && !loading && !catalog?.rows.length}<p role="status">{tr('Tidak ada peserta yang cocok.','No matching participants.')}</p>{/if}
    {/if}
    {#if sample || row === null}<p class="muted">{tr('Pratinjau ini memakai data contoh.', 'This preview uses sample data.')}</p>{/if}
    {#if selected?.issues.length}<ul class="export-file-list">{#each selected.issues as issue}<li>{issue}</li>{/each}</ul>{/if}
  </div>
  {#if preview?.pngBase64}
    <img class="final-preview" src={`data:image/png;base64,${preview.pngBase64}`} alt={tr('Pratinjau PDF sertifikat','Certificate PDF preview')} />
    {#if preview.warnings.length}<ul class="export-file-list preview-warnings">{#each preview.warnings as warning}<li>{warning}</li>{/each}</ul>{/if}
  {:else if problem}<p role="status">{problem}</p>
  {:else}<p role="status">{tr('Menyiapkan pratinjau…','Preparing preview…')}</p>{/if}
</main>
