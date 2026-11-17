import { expect, test } from '@playwright/test'
import { installTauriMock } from './fixtures/tauri-mock.js'

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installTauriMock)
})

test('设置页：开机自动启动默认关闭，可切换并回写系统', async ({ page }) => {
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text())
  })

  await page.goto('/#/settings')

  const toggle = page.locator('.desktop-row-autostart .switch-row')
  await expect(toggle).toBeVisible()
  await expect(toggle).toHaveAttribute('aria-checked', 'false')

  await toggle.click()
  await expect(toggle).toHaveAttribute('aria-checked', 'true')
  await expect(page.locator('.toast-success, .toast').first()).toContainText('已开启开机自启')

  const invokes = await page.evaluate(() => window.__TAURI_TEST_INVOKES)
  expect(invokes).toContain('set_auto_start')

  await toggle.click()
  await expect(toggle).toHaveAttribute('aria-checked', 'false')
  await expect(page.locator('.toast-success, .toast').first()).toContainText('已关闭开机自启')

  const fs = await import('node:fs')
  fs.mkdirSync('artifacts/ui/autostart', { recursive: true })
  await page.locator('.desktop-row-autostart').screenshot({
    path: 'artifacts/ui/autostart/switch-off.png'
  })

  expect(errors, `控制台错误:\n${errors.join('\n')}`).toEqual([])
})

test('设置页：开机自启开关带说明文案', async ({ page }) => {
  await page.goto('/#/settings')

  const row = page.locator('.desktop-row-autostart')
  await expect(row).toContainText('开机自动启动')
  await expect(row).toContainText('开机后自动启动并直接驻留托盘，不弹出主窗口')
})
