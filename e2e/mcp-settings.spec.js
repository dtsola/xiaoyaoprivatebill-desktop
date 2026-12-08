import { expect, test } from '@playwright/test'
import { installTauriMock } from './fixtures/tauri-mock.js'

/**
 * 小遥Claw 集成页（2026-12-08 改造后）。
 *
 * 现在只允许小遥Claw 调用：页面不再展示 token 或手动 MCP 配置，
 * 只有「允许开关 / 端口 / 状态 / 重新生成密钥」与接入步骤。
 */

test.beforeEach(async ({ page }) => {
  await page.addInitScript(installTauriMock)
})

test('允许开关、修改端口、重新生成密钥', async ({ page }) => {
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text())
  })

  await page.goto('/#/agent')
  await expect(page.locator('.page-title')).toHaveText('小遥Claw 集成')
  await expect(page.locator('.mcp-status')).toHaveText('未允许')

  await page.locator('.mcp-btn.primary').click()
  await expect(page.locator('.mcp-status')).toHaveText('已连接')
  await expect(page.locator('.toast-success, .toast').first()).toContainText(
    '已允许小遥Claw 使用'
  )

  // 修改端口：保存后端点跟着变
  const portInput = page.locator('.mcp-port-input')
  await expect(portInput).toHaveValue('18101')
  await portInput.fill('18200')
  await page.getByRole('button', { name: '保存' }).click()
  await expect(page.locator('.mcp-endpoint')).toHaveText(
    'http://127.0.0.1:18200/mcp'
  )

  // 重新生成密钥：二次确认
  page.once('dialog', (dialog) => dialog.accept())
  await page.getByRole('button', { name: '重新生成密钥' }).click()
  await expect(page.locator('.toast-success, .toast').first()).toContainText(
    '密钥已重新生成'
  )

  await page.locator('.mcp-btn.primary').click()
  await expect(page.locator('.mcp-status')).toHaveText('未允许')

  expect(errors, `控制台错误:\n${errors.join('\n')}`).toEqual([])
})

test('托盘切换后接入页同步显示状态', async ({ page }) => {
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))

  await page.goto('/#/agent')
  await page.evaluate(() =>
    window.__TAURI_TEST_EMIT('desktop://mcp-status', {
      enabled: true,
      allowed: true,
      running: true,
      port: 18101,
      endpoint: 'http://127.0.0.1:18101/mcp',
      last_error: null
    })
  )

  await expect(page.locator('.mcp-status')).toHaveText('已连接')
  expect(errors, `控制台错误:\n${errors.join('\n')}`).toEqual([])
})

test('接入页展示小遥Claw 接入步骤与官网入口', async ({ page }) => {
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))
  page.on('console', (message) => {
    if (message.type() === 'error') errors.push(message.text())
  })

  await page.goto('/#/agent')

  const guide = page.locator('.claw-guide')
  await expect(guide).toBeVisible()
  await expect(guide.locator('h3')).toHaveText('接入小遥Claw')
  await expect(guide.locator('.claw-step')).toHaveCount(4)
  await expect(guide).toContainText('小遥应用')
  await expect(guide).toContainText('绑定智能体')
  await expect(guide).toContainText('帮我记一笔')

  await guide.getByRole('button', { name: '打开小遥Claw 官网' }).click()
  await expect
    .poll(() => page.evaluate(() => window.__TAURI_TEST_OPENED))
    .toBe('https://www.xiaoyaosai.com/xiaoyaoclaw/')

  expect(errors, `控制台错误:\n${errors.join('\n')}`).toEqual([])
})

test('侧边栏有独立菜单，设置页不再包含小遥Claw 区块', async ({ page }) => {
  await page.goto('/#/settings')

  const menu = page.locator('.nav-item', { hasText: '小遥Claw 集成' })
  await expect(menu).toBeVisible()
  await expect(page.locator('.mcp-section')).toHaveCount(0)

  await menu.click()
  await expect(page).toHaveURL(/#\/agent$/)
  await expect(page.locator('.page-title')).toHaveText('小遥Claw 集成')
  await expect(page.locator('.mcp-section')).toBeVisible()
  // 独立页面只保留集成区块，导入与桌面分组不再渲染
  await expect(page.locator('.split-layout')).toHaveCount(0)
  await expect(page.locator('.desktop-section')).toHaveCount(0)
})
