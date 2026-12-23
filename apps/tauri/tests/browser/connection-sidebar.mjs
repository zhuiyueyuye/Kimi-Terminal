// 本项目由 fileterm 二开而来
/* global window, document, getComputedStyle */
import assert from 'node:assert/strict'
import { createRequire } from 'node:module'
import { mkdirSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { join } from 'node:path'
import { createServer } from 'vite'
import react from '@vitejs/plugin-react'

const require = createRequire(import.meta.url)
const { chromium } = require(process.env.PLAYWRIGHT_MODULE_PATH || 'playwright')
const root = fileURLToPath(new URL('../../../../', import.meta.url)).replaceAll('\\', '/')
const directory = join(root, 'apps/tauri/build/beta7-layout')
mkdirSync(directory, { recursive: true })
writeFileSync(join(directory, 'index.html'), '<div id="root"></div><script type="module" src="/fixture.tsx"></script>')
writeFileSync(
  join(directory, 'fixture.tsx'),
  `
import React from 'react';
import {createRoot} from 'react-dom/client';
import {App} from '${root}apps/tauri/src/renderer/app';
import {profiles,preferences,installPreviewApi} from '${root}apps/tauri/previews/connection-sidebar/preview-data';
import {applyThemeVariables} from '${root}apps/tauri/src/renderer/app/theme-config';
import {setLocale} from '${root}apps/tauri/src/renderer/i18n';
import '${root}apps/tauri/src/renderer/styles/index.css';
installPreviewApi();
const base=window.fileterm;
const remoteFiles=[...Array.from({length:80},(_,i)=>({name:'dir-'+String(i).padStart(3,'0'),path:'/srv/dir-'+String(i).padStart(3,'0'),type:'folder',size:0,permission:'drwxr-xr-x',modified:'2026-12-08'})),{name:'logs',path:'/srv/logs',type:'folder',size:0,permission:'drwxr-xr-x',modified:'2026-12-08'}, {name:'deploy.sh',path:'/srv/deploy.sh',type:'file',size:42,permission:'-rw-r--r--',modified:'2026-12-08'}];
const makeTab=p=>({id:p.id,profileId:p.id,title:p.name,sessionType:'ssh',layout:'terminal-file',status:'connected',source:'saved'});
const makeSession=p=>({remoteCapabilities:{protocol:'sftp',protocolVersion:'3',extensions:[],checksumAlgorithms:[],serverCopy:true,symlink:true,hardlink:true},tabId:p.id,profileId:p.id,connected:true,remotePath:'/srv',remoteFiles,terminalTranscript:'root@fedora:~$ ',followShellCwd:true,shellCwd:'/srv',capabilities:{terminal:true,files:true,tunnels:true,resourceMonitoring:false}});
let snapshot={profiles,folders:[{id:"folder-213",name:"213",type:"folder",order:1}],commandFolders:[],commandTemplates:[],transfers:[],tabs:[makeTab(profiles[0]),makeTab(profiles[1])],activeTabId:profiles[0].id,sessions:Object.fromEntries(profiles.slice(0,2).map(p=>[p.id,makeSession(p)]))};
window.calls=[];
const api={
  appVersion:'2.3.5-beta.7',
  onWorkspaceSnapshot:async()=>()=>{},
  onSshInteraction:async()=>()=>{},
  onSudoPasswordPrompt:async()=>()=>{},
  onBackupPasswordRequest:async()=>()=>{},
  getSnapshot:async()=>snapshot,
  createFolder:async(name)=>{window.calls.push(['createFolder',name]);snapshot={...snapshot,folders:[...snapshot.folders,{id:'folder-new',name,type:'folder',order:2}]};return snapshot},
  updateFolder:async(id,updates)=>{window.calls.push(['updateFolder',id,updates]);snapshot={...snapshot,folders:snapshot.folders.map(folder=>folder.id===id?{...folder,...updates}:folder)};return snapshot},
  copyProfile:async(id)=>{window.calls.push(['copy',id]);const source=snapshot.profiles.find(p=>p.id===id);snapshot={...snapshot,profiles:[...snapshot.profiles,{...source,id:id+'-copy',name:source.name+' (2)'}]};return snapshot},
  deleteProfile:async(id)=>{window.calls.push(['delete',id]);snapshot={...snapshot,profiles:snapshot.profiles.filter(p=>p.id!==id)};return snapshot},
  openConnectionFormWindow:async(mode,id)=>{window.calls.push(['edit',mode,id])},
  sendTerminalInput:async(id,text)=>{window.calls.push(['input',id,text])},
  getConnectionLibrary:async()=>({profiles:snapshot.profiles,folders:snapshot.folders}),
  listLocalDirectory:async()=>({path:'D:/deploy',items:[{name:'local-package.zip',path:'D:/deploy/local-package.zip',type:'file',size:100,modified:'2026-12-08'}]}),
  getWindowState:async()=>({maximized:false}),
  openProfile:async(id)=>{window.calls.push(['open',id]);const profile=profiles.find(p=>p.id===id);snapshot={...snapshot,tabs:[...snapshot.tabs, {...makeTab(profile),id:id+'-'+snapshot.tabs.length}],activeTabId:id+'-'+snapshot.tabs.length};snapshot.sessions[snapshot.activeTabId]={...makeSession(profile),tabId:snapshot.activeTabId};return snapshot},
  activateTab:async(id)=>{snapshot={...snapshot,activeTabId:id};return snapshot},
  closeTab:async(id)=>{snapshot={...snapshot,tabs:snapshot.tabs.filter(t=>t.id!==id)};snapshot.activeTabId=snapshot.tabs[0]?.id??null;return snapshot},
  getTerminalCommandHistory:async()=>[],
  getPathBookmarks:async()=>[],
  onTerminalData:()=>()=>{},
  openRemoteDirectory:async()=>snapshot,
};
window.fileterm=new Proxy(api,{get(target,key){return key in target?target[key]:base[key]}});
window.setTheme=theme=>applyThemeVariables(theme);
setLocale('zhCN');applyThemeVariables('fileterm-dark');document.documentElement.dataset.platform='win32';
createRoot(document.getElementById('root')).render(<App initialUiPreferences={preferences}/>);
`
)
const server = await createServer({
  configFile: false,
  root: directory,
  plugins: [
    {
      name: 'native-window-fixture',
      enforce: 'pre',
      resolveId(source) {
        if (source.endsWith('/bridge/tauri-api')) return '\0native-window-fixture'
      },
      load(id) {
        if (id === '\0native-window-fixture') return 'export const showCurrentWindow = async () => {}'
      }
    },
    react()
  ],
  server: { host: '127.0.0.1', port: 5202, strictPort: true, fs: { allow: [root] } },
  logLevel: 'error'
})
await server.listen()
const browser = await chromium.launch({ channel: 'msedge', headless: true })
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } })
  page.setDefaultTimeout(10000)
  const errors = []
  page.on('pageerror', (error) => {
    errors.push(error.message)
    console.error(error.message)
  })
  await page.goto(server.resolvedUrls.local[0])
  await page.addStyleTag({ content: '*,*::before,*::after{transition:none!important;animation:none!important}' })
  await page.locator('.session-tab:visible').first().waitFor()
  await page.locator('.session-tab:visible').first().click()
  await page.locator('.connection-sidebar').waitFor()
  await page.locator('.connection-sidebar-files .remote-pane').waitFor()
  const box = (selector) => page.locator(selector + ':visible').boundingBox()
  assert.equal((await box('.connection-sidebar')).y, 28)
  assert.equal((await box('.fs-tabbar')).x, (await box('.connection-sidebar')).width)
  assert.equal((await box('.fs-tabbar')).height, 36)
  assert.ok(await page.locator('.connection-sidebar-files .local-pane').isHidden())
  assert.ok((await box('.terminal-area')).x >= (await box('.connection-sidebar')).width)
  await page.screenshot({ path: join(directory, 'initial.png') })
  const manager = page.locator('.connection-sidebar-header').getByRole('button', { name: '连接管理器', exact: true })
  await manager.click()
  await page.locator('.connection-manager-modal').waitFor()
  await page.locator('.connection-manager-modal .app-close-button').first().click()
  await page.locator('.connection-manager-modal').waitFor({ state: 'detached' })
  const database = page.locator('.connection-sidebar-item').filter({ hasText: '数据库服务器' })
  await database.click()
  assert.equal(await page.locator('.session-tab:visible').count(), 2, 'Single click must only select')
  assert.equal(await database.getAttribute('aria-pressed'), 'true')
  await database.dblclick()
  await page.locator('.session-tab.active:visible').filter({ hasText: '数据库服务器' }).waitFor()
  assert.equal(await page.locator('.session-tab:visible').count(), 3)
  const original = page.locator('.connection-sidebar-item').filter({ hasText: 'Fedora 开发机' })
  const menuItem = (name) => page.locator('.context-menu').getByRole('menuitem', { name, exact: true })
  await original.click({ button: 'right' })
  for (const name of ['连接', '复制', '编辑', '删除']) assert.ok(await menuItem(name).isVisible())
  await menuItem('复制').click()
  const copied = page.locator('.connection-sidebar-item').filter({ hasText: 'Fedora 开发机 (2)' })
  await copied.waitFor()
  assert.equal(await page.locator('.session-tab:visible').count(), 3, 'Copy must not connect')
  await copied.click({ button: 'right' })
  await menuItem('编辑').click()
  await page.waitForFunction(() =>
    window.calls.some((call) => call[0] === 'edit' && call[1] === 'edit' && call[2].endsWith('-copy'))
  )
  await copied.click({ button: 'right' })
  await menuItem('删除').click()
  await page.getByRole('dialog').getByRole('button', { name: '取消', exact: true }).click()
  assert.ok(await copied.isVisible())
  await copied.focus()
  await copied.press('Shift+F10')
  await menuItem('删除').click()
  await page.getByRole('dialog').getByRole('button', { name: '删除', exact: true }).click()
  await copied.waitFor({ state: 'detached' })
  const location = page.locator('.connection-sidebar-files .file-pane-mode-select')
  await location.click()
  await page.getByRole('menuitem', { name: '本地文件', exact: true }).click()
  await page.locator('.connection-sidebar-files .local-pane').waitFor({ state: 'visible' })
  assert.ok(await page.locator('.connection-sidebar-files .remote-pane').isHidden())
  assert.equal(await page.locator('.connection-sidebar-item').count(), 5)
  await location.click()
  await page.getByRole('menuitem', { name: '远程', exact: true }).click()
  for (const name of ['文件', '命令', '隧道']) {
    const control = page.locator('.connection-sidebar-files .file-tabs-left').getByRole('button', { name, exact: true })
    await control.click()
    assert.ok(await control.isVisible())
  }
  await page
    .locator('.connection-sidebar-files .file-tabs-left')
    .getByRole('button', { name: '文件', exact: true })
    .click()
  await page.locator('.connection-sidebar-files .workspace-loading-state').waitFor({ state: 'detached' })
  const assertFileHeight = async () => {
    const split = await box('.connection-sidebar-files .file-split')
    const pane = await box('.connection-sidebar-files .remote-pane')
    const list = await box('.connection-sidebar-files .remote-file-table-shell')
    assert.ok(Math.abs(pane.height - split.height) < 2, 'SFTP pane must fill the entire available height')
    assert.ok(Math.abs(list.y + list.height - pane.y - pane.height) < 2, 'SFTP scroll area must reach the bottom')
    assert.ok(list.height > 250, 'Long directories must not be squeezed into a few rows')
  }
  await assertFileHeight()
  const scroll = page.locator('.connection-sidebar-files .remote-file-table-shell')
  await scroll.evaluate((element) => {
    element.scrollTop = element.scrollHeight
  })
  await page
    .locator('.connection-sidebar-files .remote-file-table-shell')
    .getByText('dir-079', { exact: true })
    .waitFor()
  assert.ok(await scroll.evaluate((element) => element.scrollTop > 1000))
  await scroll.evaluate((element) => {
    element.scrollTop = 0
  })
  const resizer = page.locator('.connection-sidebar-column-resizer')
  await resizer.focus()
  await resizer.press('ArrowRight')
  assert.equal((await box('.connection-sidebar')).width, 420)
  const focus = page.locator('.workspace-global-tools button').nth(1)
  assert.match(await focus.getAttribute('title'), /Ctrl\+Shift\+Enter/)
  await page.locator('.terminal-area:visible .xterm-helper-textarea').first().focus()
  await page.keyboard.press('Control+Shift+Enter')
  assert.ok(await page.locator('.connection-sidebar').isHidden())
  await page.keyboard.press('Control+Shift+Enter')
  assert.equal((await box('.connection-sidebar')).width, 420)
  for (const theme of ['fileterm-dark', 'fileterm-light', 'codex-dark', 'codex-light']) {
    await page.evaluate((value) => window.setTheme(value), theme)
    for (const width of [1280, 920]) {
      await page.setViewportSize({ width, height: 800 })
      await assertFileHeight()
      const colors = await page.evaluate(() =>
        ['.connection-sidebar-header', '.fs-tab:not(.active)', '.fs-tab.active'].map(
          (selector) => getComputedStyle(document.querySelector(selector)).backgroundColor
        )
      )
      console.log(theme, width, colors)
      assert.equal(new Set(colors).size, 3, 'Header and tab states must have distinct surfaces')
      await page.screenshot({ path: join(directory, theme + '-' + width + '.png') })
    }
  }
  await resizer.focus()
  await resizer.press('Home')
  assert.equal((await box('.connection-sidebar')).width, 280)
  const pathBar = await box('.connection-sidebar-files .remote-pane .pane-path-bar')
  const actions = await box('.connection-sidebar-files .remote-pane .pane-path-bar-actions')
  assert.ok(
    actions.x + actions.width <= 280 && actions.y + actions.height <= pathBar.y + pathBar.height,
    'Path actions must fit inside a narrow sidebar'
  )
  await page.locator('.connection-sidebar-files .remote-capability-panel__trigger').click()
  await page.locator('.remote-capability-popover').waitFor()
  await page.keyboard.press('Escape')
  await page.setViewportSize({ width: 920, height: 560 })
  await page.screenshot({ path: join(directory, 'narrow-280.png') })
  await page.setViewportSize({ width: 1280, height: 800 })
  for (let i = 0; i < 7; i++) await resizer.press('ArrowRight')
  await page.evaluate(() => window.setTheme('fileterm-dark'))
  await page.setViewportSize({ width: 1280, height: 800 })
  await manager.click()
  const managerRow = page.locator('.connection-manager-modal .manager-row').filter({ hasText: '数据库服务器' }).first()
  await managerRow.click({ button: 'right' })
  await menuItem('复制').click()
  await page.locator('.connection-manager-modal .manager-row').filter({ hasText: '数据库服务器 (2)' }).waitFor()
  await page.locator('.connection-manager-modal .drawer-trigger-btn').click()
  await page
    .locator('.connection-manager-modal .drawer-options-wrapper')
    .getByRole('button', { name: '新建文件夹', exact: true })
    .click()
  const folderInput = page.locator('.connection-manager-modal .manager-inline-input')
  await folderInput.fill('  213  ')
  await folderInput.press('Enter')
  await page.locator('.connection-manager-modal [role="alert"]').filter({ hasText: '已存在同名文件夹' }).waitFor()
  assert.equal(await page.evaluate(() => window.calls.filter((call) => call[0] === 'createFolder').length), 0)
  await folderInput.fill('Backup')
  await folderInput.press('Enter')
  await folderInput.waitFor({ state: 'detached' })
  assert.equal(await page.evaluate(() => window.calls.filter((call) => call[0] === 'createFolder').length), 1)
  const folderRow = page.locator('.connection-manager-modal .folder-row').filter({ hasText: 'Backup' })
  await folderRow.click({ button: 'right' })
  await menuItem('重命名').click()
  await folderInput.fill('213')
  await folderInput.press('Enter')
  await page.locator('.connection-manager-modal [role="alert"]').filter({ hasText: '已存在同名文件夹' }).waitFor()
  assert.equal(await page.evaluate(() => window.calls.filter((call) => call[0] === 'updateFolder').length), 0)
  await folderInput.fill('Archive')
  await folderInput.press('Enter')
  await folderInput.waitFor({ state: 'detached' })
  await page.screenshot({ path: join(directory, 'manager.png') })
  assert.deepEqual(errors, [])
  console.log(
    'PASS full App entry, connection manager, real file component, tab retention, location switch, resizing, focus and four themes'
  )
} finally {
  await browser.close()
  await server.close()
}
