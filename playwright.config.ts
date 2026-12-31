import { defineConfig, devices } from '@playwright/test'

export default defineConfig({
  testDir: './e2e',
  use: { ...devices['Desktop Chrome'], baseURL: 'http://localhost:1421', viewport: { width: 1366, height: 820 } },
  webServer: {
    command: 'pnpm dev:e2e',
    url: 'http://localhost:1421',
    reuseExistingServer: false
  }
})
