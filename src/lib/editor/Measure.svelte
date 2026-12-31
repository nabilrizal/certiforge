<script lang="ts">
  import { parseMeasure } from './model'
  let { label, value, min = 0, max = 60000, changed }: {
    label: string; value: number; min?: number; max?: number; changed: (value: number) => void
  } = $props()
  const identifier = $props.id()
  let error = $state(false)
  let text = $state('')
  $effect(() => { text = String(value / 100).replace('.', ','); error = false })
  function commit() {
    const parsed = parseMeasure(text, min, max)
    error = parsed === null
    if (parsed !== null && parsed !== value) changed(parsed)
  }
</script>

<label class="measure">
  <span>{label}</span>
  <input aria-label={label} aria-describedby={error ? identifier : undefined}
    inputmode="decimal" aria-invalid={error} bind:value={text} onblur={commit} onkeydown={(event) => {
    if (event.key === 'Enter') { event.preventDefault(); commit() }
  }} />
  {#if error}<small id={identifier} role="alert">{min / 100}–{max / 100}</small>{/if}
</label>
