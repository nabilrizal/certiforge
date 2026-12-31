<script lang="ts">
  import type { ColumnFormat, DateInput, DateOutput } from './model'

  let { headers, formats, locale, changed }: {
    headers: string[]
    formats: Record<string, ColumnFormat>
    locale: 'id' | 'en'
    changed: (column: string, format: ColumnFormat) => void
  } = $props()

  let selected = $state('')
  let column = $derived(headers.includes(selected) ? selected : headers[0])
  let format = $derived<ColumnFormat>(formats[column] ?? { kind: 'text' })
  const tr = (id: string, en: string) => locale === 'id' ? id : en

  function changeKind(kind: ColumnFormat['kind']) {
    switch (kind) {
      case 'number': changed(column, { kind, decimals: 2 }); break
      case 'date': changed(column, { kind, input: 'dayFirst', output: 'long' }); break
      default: changed(column, { kind })
    }
  }
</script>

<section class="pane-section">
  <h2>{tr('Tipe dan Format Kolom', 'Column Type and Format')}</h2>
  {#if headers.length}
    <label class="control">{tr('Kolom yang diatur', 'Column to format')}
      <select value={column} onchange={(event) => selected = event.currentTarget.value}>
        {#each headers as header}<option value={header}>{header}</option>{/each}
      </select>
    </label>
    <label class="control">{tr('Tipe kolom', 'Column type')}
      <select value={format.kind} onchange={(event) => changeKind(event.currentTarget.value as ColumnFormat['kind'])}>
        <option value="text">{tr('Teks', 'Text')}</option>
        <option value="number">{tr('Angka', 'Number')}</option>
        <option value="date">{tr('Tanggal', 'Date')}</option>
        <option value="boolean">Boolean</option>
      </select>
    </label>
    {#if format.kind === 'number'}
      <label class="control">{tr('Jumlah desimal', 'Decimal places')}
        <select value={format.decimals} onchange={(event) => changed(column, { kind: 'number', decimals: Number(event.currentTarget.value) })}>
          {#each [0, 1, 2] as decimals}<option value={decimals}>{decimals}</option>{/each}
        </select>
      </label>
    {:else if format.kind === 'date'}
      <label class="control">{tr('Format tanggal masukan', 'Input date format')}
        <select value={format.input} onchange={(event) => {
          if (format.kind === 'date') changed(column, { ...format, input: event.currentTarget.value as DateInput })
        }}>
          <option value="dayFirst">DD/MM/YYYY</option>
          <option value="monthFirst">MM/DD/YYYY</option>
          <option value="iso">YYYY-MM-DD</option>
        </select>
      </label>
      <label class="control">{tr('Tampilan tanggal', 'Date display')}
        <select value={format.output} onchange={(event) => {
          if (format.kind === 'date') changed(column, { ...format, output: event.currentTarget.value as DateOutput })
        }}>
          <option value="long">{tr('Panjang', 'Long')} · 13 Desember 2026</option>
          <option value="short">{tr('Pendek', 'Short')} · 13/12/2026</option>
          <option value="iso">ISO · 2026-12-13</option>
        </select>
      </label>
    {:else if format.kind === 'boolean'}
      <p class="muted">{tr('Nilai 1/0, true/false, dan ya/tidak ditampilkan sebagai Ya/Tidak.', 'Values 1/0, true/false, and yes/no display as Ya/Tidak.')}</p>
    {:else}
      <p class="muted">{tr('Gunakan Teks untuk NIM atau kode dengan nol di depan.', 'Use Text for IDs or codes with leading zeroes.')}</p>
    {/if}
  {:else}
    <p class="muted">{tr('Impor data untuk memilih tipe kolom.', 'Import data to choose column types.')}</p>
  {/if}
</section>
