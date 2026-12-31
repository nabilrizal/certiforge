import { expect, test } from '@playwright/test'

test('checks only on request and recovers from being offline', async ({ page }) => {
  await page.goto('/')
  const open = page.getByRole('button', { name: 'Periksa Pembaruan' })
  const dialog = page.getByRole('dialog', { name: 'Pembaruan CertiForge' })
  await expect(dialog).toBeHidden()
  await page.evaluate(() => sessionStorage.setItem('certiforge-test-update', 'offline'))
  await open.click()
  await expect(dialog.getByRole('alert')).toContainText('Periksa koneksi internet')
  await page.evaluate(() => sessionStorage.removeItem('certiforge-test-update'))
  await dialog.getByRole('button', { name: 'Periksa Lagi' }).click()
  await expect(dialog.getByRole('status')).toContainText('versi terbaru')
  await dialog.getByRole('button', { name: 'Tutup' }).click()
  await expect(open).toBeFocused()
})

test('offers the exact version and reports a failed installation', async ({ page }) => {
  await page.goto('/')
  await page.evaluate(() => sessionStorage.setItem('certiforge-test-update', 'available'))
  await page.getByRole('button', { name: /Ubah bahasa ke Inggris/ }).click()
  await page.getByRole('button', { name: 'Check for Updates' }).click()
  const dialog = page.getByRole('dialog', { name: 'CertiForge Updates' })
  await expect(dialog.getByRole('status')).toContainText('0.4.1-beta.1')
  await expect(dialog.getByText('Fixture release notes')).toBeVisible()
  await dialog.getByRole('button', { name: 'Download and Install' }).click()
  await expect(dialog.getByRole('alert')).toContainText('You can keep using CertiForge')
})
