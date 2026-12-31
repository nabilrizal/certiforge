import { expect, test } from 'vitest'
import { parseMeasure, snapBox, suggestMapping } from './model'

test('numeric input accepts local decimals and rejects invalid measurements', () => {
  expect(parseMeasure('100,5', 0, 60_000)).toBe(10050)
  expect(parseMeasure('100.55', 0, 60_000)).toBe(10055)
  expect(parseMeasure('100.555', 0, 60_000)).toBeNull()
  expect(parseMeasure('abc', 0, 60_000)).toBeNull()
})

test('snap aligns moving edges with guides and respects the screen tolerance', () => {
  const box = { x: 4980, y: 4867, w: 1200, h: 1300 }
  const page = { width: 33000, height: 21500, margin: 1000 }
  expect(snapBox(box, page, [], [5000], [], 25)).toEqual({ box: { ...box, x: 5000 }, x: 5000, y: null })
  expect(snapBox(box, page, [], [5000], [], 10).box).toEqual(box)
})

test('suggestions leave direct matches and explicit mappings alone', () => {
  expect(suggestMapping(['nama', 'foto', 'acara'], ['Nama Lengkap', 'Foto', 'Kegiatan'], { acara: 'Workshop' }))
    .toEqual({ nama: 'Nama Lengkap', acara: 'Workshop' })
})
