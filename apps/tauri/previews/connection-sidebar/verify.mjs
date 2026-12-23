// 本项目由 fileterm 二开而来
/* global document, getComputedStyle */
import assert from 'node:assert/strict'
import { mkdirSync } from 'node:fs'
import { createRequire } from 'node:module'
import { fileURLToPath } from 'node:url'
import { join } from 'node:path'

const require = createRequire(import.meta.url)
const { chromium } = require(process.env.PLAYWRIGHT_MODULE_PATH || 'playwright')
const directory = fileURLToPath(new URL('../../build/connection-sidebar-preview/', import.meta.url))
mkdirSync(directory, { recursive: true })
const browser = await chromium.launch({ channel: 'msedge', headless: true })
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } })
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))
  await page.goto('http://127.0.0.1:5201')
  const expand = page.getByRole('button', { name: '展开连接管理器', exact: true })
  const sidebar = page.locator('.layout-draft-sidebar')
  const tabs = page.locator('.layout-draft-tabbar')
  await expand.waitFor()
  await page.evaluate(() => document.fonts.ready)
  const box = (locator) => locator.boundingBox()
  assert.equal((await box(sidebar)).y, (await box(page.locator('.layout-draft-menubar'))).height)
  assert.equal((await box(tabs)).x, (await box(sidebar)).width)
  assert.equal((await box(tabs)).y, (await box(sidebar)).y)
  assert.ok((await box(page.locator('.layout-draft-tab.is-home'))).width <= 104)
  const settings = page.getByRole('button', { name: '设置', exact: true })
  const focus = page.getByRole('button', { name: '放大工作区', exact: true })
  assert.ok((await box(settings)).x < (await box(focus)).x)
  assert.equal((await box(settings)).y, (await box(focus)).y)
  assert.equal(await page.getByText('FileTerm', { exact: true }).count(), 0)
  assert.equal(await page.locator('.layout-draft-connection').count(), 5)
  assert.doesNotMatch(await page.locator('.layout-draft-connections').innerText(), /192\.|root|SSH/)
  await page.screenshot({ path: join(directory, 'default.png') })

  await page.getByRole('button', { name: '数据库服务器', exact: true }).click()
  assert.match(await page.locator('.layout-draft-tab.is-active').innerText(), /数据库服务器/)
  assert.equal(await page.locator('.layout-draft-tab').count(), 4)
  await expand.click()
  await page.locator('.connection-manager-modal').waitFor()
  await page.screenshot({ path: join(directory, 'expanded.png') })
  await page.locator('.connection-manager-main').getByText('备份服务器', { exact: true }).dblclick()
  await page.locator('.connection-manager-modal').waitFor({ state: 'detached' })
  assert.match(await page.locator('.layout-draft-tab.is-active').innerText(), /备份服务器/)
  assert.equal(await page.locator('.layout-draft-tab').count(), 5)
  await expand.click()
  await page.keyboard.press('Escape')
  await page.locator('.connection-manager-modal').waitFor({ state: 'detached' })
  assert.ok(await expand.evaluate((el) => el === document.activeElement))

  await page.getByRole('button', { name: '搜索连接', exact: true }).click()
  await page.getByRole('textbox', { name: '搜索连接名称', exact: true }).fill('数据库')
  assert.equal(await page.locator('.layout-draft-connection').count(), 1)
  await page.getByRole('button', { name: '搜索连接', exact: true }).click()
  await page.getByRole('button', { name: '文件位置', exact: true }).click()
  await page.getByRole('menuitem', { name: '本地文件', exact: true }).click()
  await page.getByRole('button', { name: 'Desktop', exact: true }).waitFor()
  assert.equal(await page.locator('.layout-draft-connection').count(), 5)
  await page.getByRole('button', { name: '文件位置', exact: true }).click()
  await page.getByRole('menuitem', { name: '远程文件', exact: true }).click()
  await page.getByRole('textbox', { name: '筛选文件', exact: true }).fill('deploy')
  assert.equal(await page.locator('.layout-draft-file-row').count(), 1)
  await page.getByRole('textbox', { name: '筛选文件', exact: true }).fill('')
  await page.keyboard.press('Alt+2')
  assert.match(await page.locator('.layout-draft-tab.is-active').innerText(), /Fedora/)

  await settings.click()
  await page.getByRole('heading', { name: '语言', exact: true }).waitFor()
  await page.keyboard.press('Escape')
  await page.locator('.settings-modal').waitFor({ state: 'detached' })
  await focus.click()
  assert.equal(await sidebar.isVisible(), false)
  assert.equal((await box(tabs)).x, 0)
  await page.screenshot({ path: join(directory, 'focus.png') })
  await page.getByRole('button', { name: '还原工作区', exact: true }).click()
  assert.equal(await sidebar.isVisible(), true)

  const divider = page.getByRole('separator', { name: '调整侧栏宽度' })
  await divider.focus()
  for (let i = 0; i < 5; i++) await page.keyboard.press('ArrowLeft')
  const toolbar = page.locator('.layout-draft-file-toolbar')
  assert.ok(await toolbar.evaluate((el) => el.scrollWidth <= el.clientWidth), 'Narrow file toolbar must not overflow')
  await page.keyboard.press('ArrowRight')
  await page.keyboard.press('ArrowRight')
  await page.keyboard.press('ArrowRight')
  const resize = await box(divider)
  await page.mouse.move(resize.x + 2, resize.y + 90)
  await page.mouse.down()
  await page.mouse.move(resize.x + 62, resize.y + 90)
  await page.mouse.up()
  assert.ok((await box(sidebar)).width >= 330)
  const rowDivider = page.getByRole('separator', { name: '调整连接列表高度' })
  await rowDivider.focus()
  await page.keyboard.press('ArrowUp')
  assert.equal(await rowDivider.getAttribute('aria-valuenow'), '218')

  for (const [width, height] of [
    [1150, 790],
    [920, 650],
    [1280, 550]
  ]) {
    await page.setViewportSize({ width, height })
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth))
    assert.ok((await box(page.locator('.layout-draft-main'))).width > 400)
    await page.screenshot({ path: join(directory, `layout-${width}-${height}.png`) })
  }
  await page.setViewportSize({ width: 1280, height: 800 })
  await page.getByRole('button', { name: '视图', exact: true }).click()
  await page.getByRole('menuitem', { name: '切换亮色主题', exact: true }).click()
  await page.waitForFunction(() => {
    const row = document.querySelector('.layout-draft-file-row')
    return row && getComputedStyle(row).color === 'rgb(24, 24, 27)'
  })
  await page.screenshot({ path: join(directory, 'light.png') })
  assert.deepEqual(errors, [])
  console.log(
    'PASS: sidebar/tab alignment, compact tabs, toolbar order, connection picker, focus restore, local files, settings, Alt tabs, focus mode, resizing, light theme, narrow and short windows'
  )
} finally {
  await browser.close()
}
