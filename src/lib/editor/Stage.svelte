<script lang="ts">
  import { Image, QrCode } from 'lucide-svelte'
  import { fieldBox, fieldName, snapBox } from './model'
  import type { Box, Field, Preview, Project } from './model'

  let { template, preview, selected, zoom, label, select, commit, guide, guides, align = true }: {
    template: Project['template']; preview: Preview | null; selected: string[]; zoom: number; label: string
    select: (id: string, multiple: boolean) => void; commit: (id: string, patch: Partial<Field>) => void
    guide: (axis: 'v' | 'h', value: number) => void; guides: { v: number[]; h: number[] }; align?: boolean
  } = $props()

  let pageElement: HTMLDivElement
  let gesture = $state<{ id: string; box: Box; rotation: number; startX: number; startY: number; mode: 'drag'|'resize'|'rotate'; centerX: number; centerY: number } | null>(null)
  let live = $state<{ box: Box; rotation: number; v: number | null; h: number | null } | null>(null)
  let editing = $state<string | null>(null)
  let content = $state('')

  function begin(event: PointerEvent, field: Field, mode: 'drag'|'resize'|'rotate') {
    if (event.button !== 0 || editing) return
    event.stopPropagation()
    if (mode === 'drag') select(field.id, event.shiftKey)
    if (field.locked || event.shiftKey) return
    const element = pageElement.getBoundingClientRect()
    gesture = { id: field.id, box: fieldBox(field), rotation: field.rotation, startX: event.clientX, startY: event.clientY,
      mode, centerX: element.left + (field.x + field.w / 2) / template.page.width * element.width,
      centerY: element.top + (field.y + field.h / 2) / template.page.height * element.height }
    ;(event.currentTarget as HTMLElement).setPointerCapture(event.pointerId)
  }

  function move(event: PointerEvent) {
    if (!gesture) return
    const bounds = pageElement.getBoundingClientRect()
    const scale = template.page.width / bounds.width
    const dx = Math.round((event.clientX - gesture.startX) * scale)
    const dy = Math.round((event.clientY - gesture.startY) * scale)
    if (!live && Math.abs(dx) + Math.abs(dy) < scale * 2) return
    const { box, rotation } = gesture
    if (gesture.mode === 'rotate') {
      const angle = (x: number, y: number) => Math.atan2(y - gesture!.centerY, x - gesture!.centerX)
      live = { box, rotation: Math.round(rotation + (angle(event.clientX, event.clientY) - angle(gesture.startX, gesture.startY)) * 180 / Math.PI), h: null, v: null }
    } else if (gesture.mode === 'resize') {
      live = { box: { ...box, w: Math.max(100, Math.min(120000, box.w + dx)), h: Math.max(100, Math.min(120000, box.h + dy)) }, rotation, h: null, v: null }
    } else {
      const moving = { ...box, x: Math.max(-120000, Math.min(120000, box.x + dx)), y: Math.max(-120000, Math.min(120000, box.y + dy)) }
      const snap = event.altKey || !align ? { box: moving, x: null, y: null }
        : snapBox(moving, template.page, template.fields.filter(field => field.id !== gesture?.id && field.visible), guides.v, guides.h, scale * 6)
      live = { box: snap.box, rotation, h: snap.y, v: snap.x }
    }
  }

  function stop(cancel: boolean) {
    if (gesture && live && !cancel) commit(gesture.id, { ...live.box, rotation: live.rotation })
    gesture = null
    live = null
  }

  function edit(field: Field) {
    if (field.text === undefined) return
    editing = field.id
    content = field.text
    requestAnimationFrame(() => pageElement.querySelector('textarea')?.focus())
  }

  function confirmEdit(id: string) {
    if (editing !== id) return
    editing = null
    commit(id, { text: content })
  }

  function addGuide(event: MouseEvent, dimension: number, axis: 'v' | 'h') {
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
    const percent = event.detail === 0 ? 0.5 : axis === 'v' ? (event.clientX - rect.left) / rect.width : (event.clientY - rect.top) / rect.height
    guide(axis, Math.max(0, Math.min(dimension, Math.round(percent * dimension / 100) * 100)))
  }
</script>

<div class="stage-scroll">
  <div class="stage-pad" style:min-width={`${Math.max(100, zoom * 100)}%`}>
    <div class="stage-grid" style:width={`${Math.min(100, zoom * 100)}%`}>
      <span class="ruler-origin">mm</span>
      <div class="ruler ruler-x">
        {#each Array.from({ length: Math.ceil(template.page.width / 1000) }, (_, index) => index) as tick}
          <i aria-hidden="true" class={{ major: tick % 5 === 0 }} style:left={`${tick * 100000 / template.page.width}%`}>{tick % 5 === 0 ? tick * 10 : ''}</i>
        {/each}
        <button aria-label={`${label} X`} title={`${label} X`} onclick={(event) => addGuide(event, template.page.width, 'v')}></button>
      </div>
      <div class="ruler ruler-y">
        {#each Array.from({ length: Math.ceil(template.page.height / 1000) }, (_, index) => index) as tick}
          <i aria-hidden="true" class={{ major: tick % 5 === 0 }} style:top={`${tick * 100000 / template.page.height}%`}>{tick % 5 === 0 ? tick * 10 : ''}</i>
        {/each}
        <button aria-label={`${label} Y`} title={`${label} Y`} onclick={(event) => addGuide(event, template.page.height, 'h')}></button>
      </div>
      <div bind:this={pageElement} class="sheet" style:aspect-ratio={`${template.page.width} / ${template.page.height}`}>
        {#if preview?.pngBase64}
          <img class="raster" src={`data:image/png;base64,${preview.pngBase64}`} alt="" draggable="false" />
        {/if}
        {#each guides.v as x}<span class="guide vertical" style:left={`${x * 100 / template.page.width}%`}></span>{/each}
        {#each guides.h as y}<span class="guide horizontal" style:top={`${y * 100 / template.page.height}%`}></span>{/each}
        {#if live && live.v !== null}<span class="guide snap vertical" style:left={`${live.v * 100 / template.page.width}%`}></span>{/if}
        {#if live && live.h !== null}<span class="guide snap horizontal" style:top={`${live.h * 100 / template.page.height}%`}></span>{/if}
        {#each template.fields.filter(field => field.visible) as field (field.id)}
          {const current = $derived(gesture?.id === field.id ? live : null)}
          {const box = $derived(current?.box ?? field)}
          {const liveLabel = $derived(fieldName(field).replace('{{nama}}', 'Budi Santoso'))}
          <div class={['field', { chosen: selected.includes(field.id), locked: field.locked }]}
            data-testid="canvas-field" data-x={box.x} data-y={box.y}
            style:left={`${box.x * 100 / template.page.width}%`} style:top={`${box.y * 100 / template.page.height}%`}
            style:width={`${box.w * 100 / template.page.width}%`} style:height={`${box.h * 100 / template.page.height}%`}
            style:transform={`rotate(${current?.rotation ?? field.rotation}deg)`}>
            {#if editing === field.id}
              <textarea aria-label={field.name} bind:value={content} onblur={() => confirmEdit(field.id)} onkeydown={(event) => {
                if (event.key === 'Escape') { event.stopPropagation(); editing = null }
                else if (event.key === 'Enter' && !event.shiftKey) { event.preventDefault(); event.stopPropagation(); confirmEdit(field.id) }
              }}></textarea>
            {:else}
              <button class="field-hit" aria-label={!preview?.pngBase64 && !field.source && field.type !== 'qr' && liveLabel !== field.name
                ? `${field.name} · ${liveLabel}` : field.name} aria-pressed={selected.includes(field.id)}
                onpointerdown={(event) => begin(event, field, 'drag')} onpointermove={move} onpointerup={() => stop(false)}
                onpointercancel={() => stop(true)} onclick={(event) => { if (event.detail === 0) select(field.id, event.shiftKey) }}
                ondblclick={() => edit(field)}>
                {#if !preview?.pngBase64}
                  {#if field.type === 'qr'}<QrCode size={28} />
                  {:else if field.source}<Image size={22} />
                  {:else}<span aria-hidden="true" class="live-text" style:font-size={`${(field.style?.fontSize ?? 2400) * (25.4 / 72) * 100 / template.page.width}cqw`}>{liveLabel}</span>{/if}
                {/if}
              </button>
              {#if selected.includes(field.id) && !field.locked}
                <button class="handle resize" aria-label="Resize" title="Resize" onpointerdown={(event) => begin(event, field, 'resize')}
                  onpointermove={move} onpointerup={() => stop(false)} onpointercancel={() => stop(true)}></button>
                <button class="handle rotate" aria-label="Rotate" title="Rotate" onpointerdown={(event) => begin(event, field, 'rotate')}
                  onpointermove={move} onpointerup={() => stop(false)} onpointercancel={() => stop(true)}></button>
              {/if}
            {/if}
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>
