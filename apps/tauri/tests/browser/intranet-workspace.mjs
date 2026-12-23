/* global window, document */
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
const directory = join(root, 'apps/tauri/build/intranet-ui')
mkdirSync(directory, { recursive: true })
writeFileSync(
  join(directory, 'index.html'),
  '<html><body><div id="root"></div><script type="module" src="/fixture.tsx"></script></body></html>'
)
writeFileSync(
  join(directory, 'fixture.tsx'),
  `
import React, {useState} from 'react';
import {createRoot} from 'react-dom/client';
import {SessionWorkspace} from '${root}apps/tauri/src/renderer/features/workspace/session-workspace';
import {useWorkspaceTabShortcuts} from '${root}apps/tauri/src/renderer/features/layout/use-workspace-tab-shortcuts';
import {applyKeyboardPreferences} from '${root}apps/tauri/src/renderer/app/keyboard-shortcuts';
import {SettingsModal} from '${root}apps/tauri/src/renderer/features/settings/settings-modal';
import {createDefaultThemeConfig, DEFAULT_SSH_CONNECTION_DEFAULTS, DEFAULT_LOCAL_TERMINAL_SHELLS} from '@kimiterminal/core';
import {applyThemeVariables} from '${root}apps/tauri/src/renderer/app/theme-config';
import {setLocale} from '${root}apps/tauri/src/renderer/i18n';
import '${root}apps/tauri/src/renderer/styles/index.css';
setLocale('zhCN');
window.calls=[];
const config=createDefaultThemeConfig('dark');
const preferences={theme:'kimiterminal-dark',themeConfig:config,customThemes:[],locale:'zhCN',connectionDefaults:DEFAULT_SSH_CONNECTION_DEFAULTS,localTerminalShells:DEFAULT_LOCAL_TERMINAL_SHELLS,diagnosticLogCategories:{},resourceMonitoringMetrics:[],resourceMonitoringMetricOrder:[],overviewSectionOrder:['stats','recent','allConnections','quickActions'],mcpAgent:{allowedProfileIds:[]},autoCheckUpdates:false,updateChannel:'beta',terminalRenderer:'dom',terminalFontWeight:400,terminalZoomLocked:false,uiZoomLocked:false,uiZoomPercent:100,filePanelRememberRatio:true,rememberWindowSize:true,showMacosMenuBarIcon:true,appIcon:'classic',tabBarLayout:'single-row',compactTabBar:false,overviewShowStats:true,overviewShowRecent:true,overviewShowAllConnections:true,overviewShowQuickActions:true};
const listeners=new Set(); let gist={gistId:'',hasToken:false,hasEncryptionPassword:false};
window.kimiterminal=new Proxy({setUiPreferences:async(input)=>{Object.assign(preferences,input);applyKeyboardPreferences(preferences);listeners.forEach(fn=>fn(preferences));window.calls.push(['setUiPreferences',input]);return {...preferences}},onUiPreferencesChanged:(fn)=>{listeners.add(fn);return()=>listeners.delete(fn)},getGistSyncConfig:async()=>({...gist}),saveGistSyncConfig:async(input)=>{gist={...gist,gistId:input.gistId,hasToken:input.token!==undefined?Boolean(input.token):gist.hasToken,hasEncryptionPassword:input.encryptionPassword?true:gist.hasEncryptionPassword};window.calls.push(['saveGistSyncConfig',input]);return {...gist}},testGistSync:async()=>({config:gist,message:'连接成功'}),uploadGistSync:async()=>{window.calls.push(['uploadGistSync']);gist={...gist,gistId:'abc123',lastSyncedAt:new Date().toISOString()};return {config:gist,message:'上传成功'}},downloadGistSync:async(mode)=>{window.calls.push(['downloadGistSync',mode]);return{config:gist,message:'下载成功'}},platform:'win32',getUiPreferences:async()=>preferences,getUiStateItem:async()=>null,getTerminalCommandHistory:async()=>[],getPathBookmarks:async()=>[],listRemoteDirectory:async()=>[],getSecuritySettings:async()=>{throw new Error('Session security must not be loaded')},getUpdateStatus:async()=>({state:'idle'}),getVersion:async()=>'2.3.5-beta.5'}, {get(target,key){if(key in target)return target[key];if(String(key).startsWith('on'))return ()=>()=>{};if(String(key).startsWith('list'))return async()=>[];return async(...args)=>{window.calls.push([key,...args]);return null}}});
const tab={id:'ssh-test',profileId:'profile-test',title:'内网开发服务器',sessionType:'ssh',layout:'split',status:'connected'};
const remoteFiles=[{name:'logs',path:'/srv/logs',type:'folder',size:0,permission:'drwxr-xr-x',modified:'2026-12-07 10:00'},{name:'配置文件.yaml',path:'/srv/配置文件.yaml',type:'file',size:1024,permission:'-rw-r--r--',modified:'2026-12-07 10:00'}];
const localFiles=[{name:'发布包.tar.gz',path:'D:/deploy/发布包.tar.gz',type:'file',size:4096,modified:'2026-12-07 10:00'},{name:'configs',path:'D:/deploy/configs',type:'folder',size:0,modified:'2026-12-07 10:00'}];
const session={tabId:tab.id,profileId:tab.profileId,connected:true,remotePath:'/srv',remoteFiles,capabilities:{terminal:true,files:true,tunnels:true,resourceMonitoring:false},remoteCapabilities:{protocol:'sftp',protocolVersion:'3',extensions:['statvfs@openssh.com','hardlink@openssh.com','posix-rename@openssh.com'],checksumAlgorithms:['SHA-256 (SSH exec)'],diskSpace:{availableBytes:48000000000,totalBytes:201900000000},serverCopy:true,symlink:true,hardlink:true},terminalTranscript:'',followShellCwd:true,shellCwd:'/srv'};
function Fixture(){
useWorkspaceTabShortcuts({tabs:[{key:'home:first',kind:'local',id:'first'},{key:'home:second',kind:'local',id:'second'}],activeKey:'home:first',onActivateHome:(id)=>window.calls.push(['activate',id]),onActivateSession:()=>{}});
const [activeView,setView]=useState('file');const [mode,setMode]=useState('local');const [access,setAccess]=useState('user');const [focus,setFocus]=useState(false);const [layout,setLayout]=useState('split');const [settings,setSettings]=useState(false);
window.fixture={setFocus,setLayout,setSettings};
const callbacks=new Proxy({}, {get:(_target,key)=> (...args)=>{window.calls.push([key,...args]);return Promise.resolve()}});
const props={activeTab:{...tab,layout},terminalActiveTab:tab,activeSession:session,terminalActiveSession:session,splitPaneSessions:{},activeView,onActiveViewChange:setView,filePaneMode:mode,onSetProfileFilePaneMode:async(_id,value)=>setMode(value),commandPaneWidth:214,onCommandPaneWidthChange:()=>{},rememberFilePanelRatio:true,sendTargets:[],terminalDockSendScope:'current',terminalDockSelectedTabIds:[],localItems:localFiles,localPath:'D:/deploy',localPanePath:'D:/deploy',isLocalNetworkShare:false,isLocalDirectoryLoading:false,isWorkspaceRefreshing:false,isWorkspaceSwitching:false,canPasteToLocal:true,canPasteToRemote:true,clipboardStatusText:null,localCutPaths:[],remoteCutPaths:[],commandFolders:[],commandTemplates:[],isBusy:false,remoteFileAccessMode:access,isRemoteDirectoryLoading:false,isWorkspaceFocusMode:focus,isActive:true};
for(const key of ['onClosePane','onCloseTab','onSplitPane','onActivatePane','onSetPaneWeights','onCopyItems','onCutItems','onClearCutState','onExecuteCommand','onSendTerminalCommand','onSaveTemporaryCommand','onUpdateCommand','onTerminalDockSendScopeChange','onTerminalDockSelectedTabIdsChange','onOpenCommandManager','onOpenFileTransfers','onOpenLocalItem','onOpenLocalPath','onBackToLocalComputer','onOpenRemoteItem','onOpenRemotePath','onPasteIntoPane','onRequestChangePermissions','onRequestDelete','onRequestNewFile','onRequestNewFolder','onRequestQuickDelete','onRequestRename','onToggleFollowShellCwd','onRefresh','onUploadFiles','onChooseUploadFiles','onDownloadFiles','onDownloadLocalNetworkFiles','onDropUpload'])props[key]=callbacks[key];
props.onToggleRemoteFileAccessMode=()=>{window.calls.push(['root']);setAccess(access==='root'?'user':'root')};
return settings ? <SettingsModal theme="kimiterminal-dark" themeConfig={config} customThemes={[]} locale="zhCN" onSetTheme={()=>{}} onSetThemeConfig={()=>{}} onSetCustomThemes={()=>{}} onSetLocale={()=>{}} onOpenCommandManager={()=>{}} onOpenConnectionManager={()=>{}} onOpenLogsDirectory={()=>{}} onClose={()=>setSettings(false)} inline/> : <SessionWorkspace {...props}/>;
}
window.setTheme=(theme)=>applyThemeVariables(theme);
applyThemeVariables('kimiterminal-dark');document.documentElement.dataset.platform='win32';
createRoot(document.getElementById('root')).render(<Fixture/>);
`
)

const server = await createServer({
  configFile: false,
  root: directory,
  plugins: [
    {
      name: 'terminal-fixture',
      enforce: 'pre',
      resolveId(source) {
        if (source.endsWith('/terminal-view')) return '\0terminal-fixture'
      },
      load(id) {
        if (id === '\0terminal-fixture')
          return `import React from 'react'; export function TerminalView(){return React.createElement('pre',{className:'terminal-view',style:{padding:20,margin:0,color:'var(--text-primary)',background:'var(--surface-terminal)'}},'内网服务器终端（布局测试）\\n\\nuser@server:/srv$ ');}`
      }
    },
    react()
  ],
  server: { host: '127.0.0.1', port: 5199, fs: { allow: [root] } },
  logLevel: 'error'
})
await server.listen()
const browser = await chromium.launch({ channel: process.env.KIMITERMINAL_TEST_BROWSER || 'msedge', headless: true })
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } })
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))
  await page.goto(server.resolvedUrls.local[0])
  await page.addStyleTag({ content: 'html,body,#root{height:100%;margin:0}#root{overflow:hidden}' })
  await page.locator('.file-split.is-stacked').waitFor()
  const sidebar = page.locator('.session-bottom-panel')
  const terminal = page.locator('.terminal-area')
  const box = async (locator) => await locator.boundingBox()
  assert.ok((await box(sidebar)).x < (await box(terminal)).x)
  assert.ok(Math.abs((await box(sidebar)).height - (await box(terminal)).height) < 2)
  assert.ok((await box(page.locator('.local-pane'))).y < (await box(page.locator('.remote-pane'))).y)
  assert.equal(await page.locator('.ai-copilot-panel,.fs-sidebar,.monitoring-overlay').count(), 0)

  for (const theme of ['kimiterminal-dark', 'kimiterminal-light', 'codex-dark', 'codex-light']) {
    await page.evaluate((value) => window.setTheme(value), theme)
    for (const width of [1280, 800]) {
      await page.setViewportSize({ width, height: 800 })
      await page.screenshot({ path: join(directory, theme + '-' + width + '.png') })
      const bounds = await box(sidebar)
      for (const button of await sidebar.locator('.file-tabs button').all()) {
        if (!(await button.isVisible())) continue
        const b = await box(button)
        assert.ok(b.x >= bounds.x - 1 && b.x + b.width <= bounds.x + bounds.width + 1, 'toolbar action clipped')
      }
    }
  }
  const resize = page.getByRole('separator', { name: '调整文件面板宽度' })
  const before = (await box(sidebar)).width
  await resize.focus()
  await page.keyboard.press('ArrowRight')
  assert.equal(Math.round((await box(sidebar)).width), Math.round(before + 20))
  await resize.press('Home')
  assert.equal(Math.round((await box(sidebar)).width), 280)
  await page.locator('.remote-capability-panel').locator('summary,button').click()
  const capabilityBody = page.locator('.remote-capability-panel__body')
  await capabilityBody.waitFor({ state: 'visible' })
  const capabilityBounds = await box(capabilityBody)
  assert.ok(capabilityBounds.x >= 0, 'SFTP information extends beyond the left window edge')
  assert.ok(capabilityBounds.x + capabilityBounds.width <= 800, 'SFTP information exceeds window width')
  await page.screenshot({ path: join(directory, 'sftp-capabilities-minimum-width.png') })
  await page.keyboard.press('Escape')
  await capabilityBody.waitFor({ state: 'detached' })
  for (const theme of ['kimiterminal-dark', 'kimiterminal-light', 'codex-dark', 'codex-light']) {
    await page.evaluate((value) => window.setTheme(value), theme)
    for (const height of [800, 400]) {
      await page.setViewportSize({ width: 800, height })
      const trigger = page.locator('.remote-capability-panel__trigger')
      await trigger.click()
      const popover = page.locator('.remote-capability-popover')
      const bounds = await box(popover)
      assert.ok(bounds.x >= 8 && bounds.x + bounds.width <= 792, 'popover outside horizontal viewport')
      assert.ok(bounds.y >= 8 && bounds.y + bounds.height <= height - 8, 'popover outside vertical viewport')
      assert.equal(await popover.locator('dt').count(), 7)
      assert.ok(
        await popover.evaluate((element) => {
          const rect = element.getBoundingClientRect()
          return (
            element.contains(document.elementFromPoint(rect.left + 12, rect.top + 12)) &&
            element.contains(document.elementFromPoint(rect.right - 12, rect.bottom - 12))
          )
        }),
        'popover is clipped by an ancestor'
      )
      await page.screenshot({ path: join(directory, `sftp-${theme}-${height}.png`) })
      await page.keyboard.press('Escape')
      await popover.waitFor({ state: 'detached' })
      await trigger.press('Enter')
      await page.locator('.remote-capability-popover').waitFor()
      await page.mouse.click(700, 25)
      await page.locator('.remote-capability-popover').waitFor({ state: 'detached' })
    }
  }
  await page.setViewportSize({ width: 800, height: 800 })
  await page.screenshot({ path: join(directory, 'minimum-width.png') })
  const divider = await box(resize)
  await page.mouse.move(divider.x + 4, divider.y + 100)
  await page.mouse.down()
  await page.mouse.move(460, divider.y + 100)
  await page.mouse.up()
  assert.equal(Math.round((await box(sidebar)).width), 460)
  await page.reload()
  await page.addStyleTag({ content: 'html,body,#root{height:100%;margin:0}#root{overflow:hidden}' })
  await page.locator('.file-split.is-stacked').waitFor()
  assert.equal(Math.round((await box(sidebar)).width), 460)
  await page.locator('.file-panel-drawer-toggle').click()
  assert.equal(await sidebar.getAttribute('inert'), '')
  await page.locator('.file-panel-drawer-toggle').click()
  assert.equal(await sidebar.getAttribute('inert'), null)
  await page.locator('.remote-pane').getByText('配置文件.yaml', { exact: true }).dblclick()
  assert.ok(await page.evaluate(() => window.calls.some(([key]) => key === 'onOpenRemoteItem')))
  await page.locator('.remote-pane').getByText('配置文件.yaml', { exact: true }).click()
  await page.locator('.file-tab-actions button[title="下载到..."]').click()
  assert.ok(await page.evaluate(() => window.calls.some(([key]) => key === 'onDownloadFiles')))
  await page.locator('.file-tab-actions button[title="上传"]').click()
  assert.ok(await page.evaluate(() => window.calls.some(([key]) => key === 'onChooseUploadFiles')))
  for (const [label, callback] of [
    ['重命名', 'onRequestRename'],
    ['删除', 'onRequestDelete'],
    ['新建文件夹', 'onRequestNewFolder']
  ]) {
    await page.locator('.remote-pane').getByText('配置文件.yaml', { exact: true }).click({ button: 'right' })
    await page.locator('.file-context-menu').getByText(label, { exact: true }).click()
    assert.ok(await page.evaluate((name) => window.calls.some(([key]) => key === name), callback))
  }
  const localFile = await box(page.locator('.local-pane').getByText('发布包.tar.gz', { exact: true }))
  const remotePane = await box(page.locator('.remote-pane'))
  await page.mouse.move(localFile.x + 20, localFile.y + 8)
  await page.mouse.down()
  await page.mouse.move(remotePane.x + 100, remotePane.y + 140, { steps: 15 })
  await page.mouse.up()
  assert.ok(await page.evaluate(() => window.calls.some(([key]) => key === 'onUploadFiles')))
  await page.locator('.file-tab-actions button[aria-pressed]').click()
  assert.ok(await page.evaluate(() => window.calls.some(([key]) => key === 'root')))
  await page.locator('.file-tabs-left').getByRole('button', { name: '命令', exact: true }).click()
  await page.locator('.file-tabs-left').getByRole('button', { name: '文件', exact: true }).click()
  await page.locator('.file-pane-mode-select').click()
  await page.getByRole('menuitem', { name: '远程目录树', exact: true }).click()
  await page.locator('.remote-directory-pane').waitFor()
  await page.screenshot({ path: join(directory, 'remote-tree.png') })
  assert.ok((await box(page.locator('.remote-directory-pane'))).y < (await box(page.locator('.remote-pane'))).y)
  await page.locator('.file-pane-mode-select').click()
  await page.getByRole('menuitem', { name: '本地文件', exact: true }).click()
  await page.evaluate(() => window.fixture.setLayout('file-only'))
  await page.locator('.session-workspace.file-only').waitFor()
  assert.equal(await terminal.count(), 0)
  assert.equal(await page.locator('.file-split.is-stacked').count(), 0)
  await page.evaluate(() => window.fixture.setSettings(true))
  await page.locator('.settings-modal').waitFor()
  const settingsText = await page.locator('.connection-manager-sidebar').innerText()
  assert.doesNotMatch(settingsText, /AI|MCP|Agent/)
  assert.doesNotMatch(settingsText, /语言/)
  assert.match(settingsText, /快捷键/)
  assert.ok(
    settingsText.indexOf('快捷键') < settingsText.indexOf('管理工具'),
    'Shortcuts occupy the former update position'
  )
  assert.ok(settingsText.indexOf('应用更新') > settingsText.indexOf('系统与日志'), 'Updates are last')
  for (const label of ['应用图标', '标签页布局', '窗口启动']) {
    assert.equal(await page.getByRole('heading', { name: label, exact: true }).count(), 0)
  }
  await page.screenshot({ path: join(directory, 'beta5-interface.png') })
  await page.getByRole('heading', { name: '语言', exact: true }).waitFor()
  await page.getByRole('heading', { name: '关闭窗口时' }).waitFor()
  await page.getByRole('button', { name: '关闭窗口时', exact: true }).click()
  await page.getByRole('menuitem', { name: '最小化到系统托盘', exact: true }).click()
  assert.ok(
    await page.evaluate(() =>
      window.calls.some(([name, input]) => name === 'setUiPreferences' && input.closeBehavior === 'hide')
    )
  )
  await page.locator('.connection-manager-sidebar-item').filter({ hasText: '快捷键' }).click()
  const recorder = page.getByRole('button', { name: '切换到第 2 个标签页: 修改快捷键', exact: true })
  await recorder.click()
  await page.keyboard.press('Alt+1')
  await page.getByText('此快捷键已被其他操作占用。', { exact: true }).waitFor()
  await page.keyboard.press('Alt+F4')
  await page.getByText('此组合为系统、终端或编辑操作保留，请使用 Alt 或 Ctrl+Shift 组合。', { exact: true }).waitFor()
  await page.keyboard.press('Alt+q')
  await page.getByRole('heading', { name: '快捷键', exact: true }).click()
  await page.keyboard.press('Alt+q')
  assert.ok(await page.evaluate(() => window.calls.some(([name, id]) => name === 'activate' && id === 'second')))
  await page.screenshot({ path: join(directory, 'beta5-shortcuts.png') })
  await page.getByRole('button', { name: '还原全部快捷键', exact: true }).click()
  await page.locator('.connection-manager-sidebar-item').filter({ hasText: '配置同步' }).click()
  await page.getByRole('heading', { name: 'GitHub Gist', exact: true }).waitFor()
  assert.doesNotMatch(await page.locator('.connection-manager-main').innerText(), /WebDAV|S3/)
  assert.doesNotMatch(await page.locator('.connection-manager-sidebar').innerText(), /会话安全/)
  assert.equal(await page.getByRole('button', { name: '上传配置', exact: true }).isDisabled(), true)
  await page
    .locator('input')
    .and(page.getByLabel('同步密码', { exact: true }))
    .fill('FixturePassword123')
  await page.getByLabel('确认同步密码', { exact: true }).fill('MismatchPassword123')
  await page.getByRole('button', { name: '保存同步密码', exact: true }).click()
  await page.getByText('两次输入的密码不一致。', { exact: true }).waitFor()
  await page.getByLabel('确认同步密码', { exact: true }).fill('FixturePassword123')
  await page.getByRole('button', { name: '保存同步密码', exact: true }).click()
  await page.getByText('同步密码已保存', { exact: true }).waitFor()
  await page.locator('.gist-password-editor').waitFor({ state: 'detached' })
  await page.getByRole('button', { name: '更换密码', exact: true }).click()
  assert.equal(
    await page
      .locator('input')
      .and(page.getByLabel('同步密码', { exact: true }))
      .inputValue(),
    ''
  )
  await page
    .locator('input')
    .and(page.getByLabel('同步密码', { exact: true }))
    .fill('ReplacementPassword123')
  await page.getByLabel('确认同步密码', { exact: true }).fill('ReplacementPassword123')
  await page.getByRole('button', { name: '保存同步密码', exact: true }).click()
  await page.locator('.gist-password-editor').waitFor({ state: 'detached' })
  await page.getByRole('button', { name: '上传配置', exact: true }).waitFor({ state: 'visible' })
  await page.getByLabel('GitHub Token', { exact: true }).fill('fixture-token')
  await page.getByRole('button', { name: '上传配置', exact: true }).click()
  await page.getByText('上传成功', { exact: true }).waitFor()
  assert.equal(await page.getByLabel('Gist ID', { exact: true }).inputValue(), 'abc123')
  assert.equal(await page.getByLabel('GitHub Token', { exact: true }).inputValue(), '')
  await page.getByRole('button', { name: '下载配置', exact: true }).click()
  await page.getByRole('button', { name: '确定', exact: true }).click()
  await page.getByText('下载成功', { exact: true }).waitFor()
  assert.ok(
    await page.evaluate(() =>
      window.calls.some(([name, mode]) => name === 'downloadGistSync' && mode === 'merge-local')
    )
  )
  await page.waitForFunction(() => !document.querySelector('.gist-sync-fields').disabled)
  for (const theme of ['kimiterminal-dark', 'kimiterminal-light', 'codex-dark', 'codex-light']) {
    await page.evaluate((value) => window.setTheme(value), theme)
    for (const width of [1280, 800, 640]) {
      await page.setViewportSize({ width, height: 800 })
      const main = page.locator('.connection-manager-main')
      assert.ok(await main.evaluate((el) => el.scrollWidth <= el.clientWidth + 1), 'No horizontal overflow')
      const mode = await page.getByRole('button', { name: '连接恢复方式', exact: true }).boundingBox()
      const download = await page.getByRole('button', { name: '下载配置', exact: true }).boundingBox()
      assert.ok(mode.width <= 181, 'Restore mode does not stretch across the page')
      assert.ok(mode.x + mode.width <= download.x || mode.y + mode.height <= download.y, 'Actions never overlap')
      await main.evaluate((el) => {
        el.scrollTop = 0
      })
      await page.screenshot({ path: join(directory, 'beta5-gist-' + theme + '-' + width + '.png') })
    }
  }
  await page.evaluate(() => window.setTheme('kimiterminal-dark'))
  await page.setViewportSize({ width: 1280, height: 800 })
  await page.getByRole('button', { name: '更换密码', exact: true }).click()
  await page.locator('.connection-manager-main').evaluate((el) => {
    el.scrollTop = 0
  })
  await page.screenshot({ path: join(directory, 'beta5-gist-password.png') })

  assert.deepEqual(errors, [])
  console.log(
    'PASS: left SFTP layout, unclipped capability popover in four themes and short windows, Escape/outside dismissal, resize/persistence, file open, upload/download, drag upload, context operations, Root, command view, directory tree, file-only layout, settings without AI'
  )
} finally {
  await browser.close()
  await server.close()
}
