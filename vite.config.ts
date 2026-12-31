import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vitest/config'

export default defineConfig(({ mode }) => ({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: mode === 'e2e' ? 1421 : 1420, strictPort: true },
  build: { outDir: 'dist/web' },
  test: { include: ['src/**/*.test.ts'] }
}))
