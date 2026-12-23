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
const directory = join(root, 'apps/tauri/build/intranet-navigation')
mkdirSync(directory, { recursive: true })
writeFileSync(join(directory, 'index.html'), '<div id="root"></div><script type="module" src="/fixture.tsx"></script>')
writeFileSync(
  join(directory, 'fixture.tsx'),
  `
import React, {useState} from 'react';
import {createRoot} from 'react-dom/client';
import {HomeWorkspace} from '${root}apps/tauri/src/renderer/features/workspace/home-workspace';
import {TabBar} from '${root}apps/tauri/src/renderer/features/layout/tab-bar';
import {WindowMenubar} from '${root}apps/tauri/src/renderer/features/layout/window-menubar';
import {ConnectionManagerModal} from '${root}apps/tauri/src/renderer/features/connections/connection-manager-modal';
import {createDefaultThemeConfig} from '@kimiterminal/core';
import {applyThemeVariables} from '${root}apps/tauri/src/renderer/app/theme-config';
import {setLocale} from '${root}apps/tauri/src/renderer/i18n';
import '${root}apps/tauri/src/renderer/styles/index.css';
setLocale('zhCN');
const noop=()=>{};
window.calls=[];
window.kimiterminal=new Proxy({platform:'win32',appVersion:'2.3.5-beta.5',appName:'KimiTerminal',getUpdateStatus:async()=>({state:'idle'}),getUiStateItem:async()=>null}, {get(target,key){if(key in target)return target[key];if(String(key).startsWith('on'))return ()=>noop;return async()=>null}});
const profiles=['开发服务器','测试服务器'].map((name,index)=>({id:'server-'+index,type:'ssh',name,host:'192.0.2.'+(index+1),port:22,username:'user',authType:'password',group:'',order:index,createdAt:0,updatedAt:0}));
function Fixture(){
  const [isHome,setHome]=useState(true);
  const [manager,setManager]=useState(false);
  const [tabs,setTabs]=useState([profiles[0]]);
  const [active,setActive]=useState(profiles[0].id);
  const [focus,setFocus]=useState(false);
  window.fixture={setHome,setFocus};
  const open=(id)=>{window.calls.push(['open',id]);setTabs(current=>current.some(p=>p.id===id)?current:[...current,profiles.find(p=>p.id===id)]);setActive(id);setHome(false);setManager(false)};
  const tabBarProps={activeHomeTabId:isHome?'home':null,activeSessionTabId:active,isWorkspaceFocusMode:focus,onAddHomeTab:()=>setHome(true),onActivateHome:()=>setHome(true),onActivateSession:(id)=>{setHome(false);setActive(id)},onCloseHomeTab:noop,onCloseSessionTab:noop,onDragEnd:noop,onDragEnter:noop,onDragStart:noop,onOpenTabContext:noop,onOpenSettings:noop,onToggleWindowMaximize:noop,onToggleWorkspaceFocus:()=>setFocus(!focus),onOpenConnectionManager:()=>setManager(true),orderedTabs:[{key:'home:home',kind:'local',id:'home',title:'新建标签',tabKind:'home'},...tabs.map(p=>({key:p.id,kind:'session',tab:{id:p.id,profileId:p.id,title:p.name,sessionType:'ssh',status:'connected'}}))]};
  const managerProps={profiles,folders:[],onOpenProfile:open,onClose:()=>setManager(false),onCreate:noop,onDeleteProfile:noop,onEditProfile:noop,onCreateFolder:noop,onDeleteFolder:noop,onUpdateFolder:noop,onUpdateOrder:noop};
  const homeProps={profiles,backgroundTabs:[],sessions:{},folders:[],commandFolders:[],commandTemplates:[],theme:'kimiterminal-dark',themeConfig:createDefaultThemeConfig('dark'),customThemes:[],locale:'zhCN',overviewShowStats:true,overviewShowRecent:true,overviewShowAllConnections:true,overviewShowQuickActions:true,overviewSectionOrder:['stats','recent','allConnections','quickActions'],onOpen:open,isSidebarCollapsed:false,tabBarProps,isResizingSidebar:false};
  for(const key of ['onOpenFileTransfers','onOpenLocalTerminal','onCreateConnection','onEditConnection','onDeleteConnection','onCreateConnectionFolder','onDeleteConnectionFolder','onUpdateConnectionFolder','onUpdateConnectionOrder','onImportConnections','onExportConnections','onCreateCommand','onUpdateCommand','onDeleteCommand','onCreateCommandFolder','onDeleteCommandFolder','onUpdateCommandFolder','onUpdateCommandOrder','onSetTheme','onSetThemeConfig','onSetCustomThemes','onSetLocale','onOpenLogsDirectory','onResizeStart','onAttachBackgroundSession','onCloseBackgroundSession']) homeProps[key]=noop;
  return <>
    <div className={'fs-shell has-window-menubar '+(isHome?'is-home-active':'')} style={{'--sidebar-width':'214px','--brand-width':'214px'}}>
      <WindowMenubar desktopApi={window.kimiterminal} isMaximized={false} terminalZoomLocked={false} uiZoomLocked={false} onUiZoomPercentChange={noop} onToggleUiZoomLock={noop} onToggleTerminalZoomLock={noop}/>
      {isHome ? <main className="fs-main full-width no-status"><HomeWorkspace {...homeProps}/></main> : <><TabBar {...tabBarProps}/><main className="fs-main full-width no-status"><pre style={{padding:24}}>user@server:~$ （终端导航布局夹具）</pre></main></>}
    </div>
    {manager ? <ConnectionManagerModal {...managerProps}/> : null}
  </>;
}
window.setTheme=theme=>applyThemeVariables(theme);
applyThemeVariables('kimiterminal-dark');document.documentElement.dataset.platform='win32';
createRoot(document.getElementById('root')).render(<Fixture/>);
`
)
const server = await createServer({
  configFile: false,
  root: directory,
  plugins: [react()],
  server: { host: '127.0.0.1', port: 5200, strictPort: true, fs: { allow: [root] } },
  logLevel: 'error'
})
await server.listen()
const browser = await chromium.launch({ channel: process.env.KIMITERMINAL_TEST_BROWSER || 'msedge', headless: true })
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 820 } })
  const errors = []
  page.on('pageerror', (error) => errors.push(error.message))
  await page.goto(server.resolvedUrls.local[0])
  await page.addStyleTag({ content: 'html,body,#root{height:100%;margin:0}#root{overflow:hidden}' })
  await page.locator('.home-sidebar').waitFor()
  const sidebar = page.locator('.sidebar-nav')
  assert.equal(await sidebar.getByRole('button', { name: '后台会话', exact: true }).count(), 0)
  assert.equal(await sidebar.getByRole('button', { name: '文件传输', exact: true }).count(), 0)
  assert.equal(
    await page
      .locator('.window-menu-items button')
      .first()
      .evaluate((el) => getComputedStyle(el).fontSize),
    '14px'
  )
  await page.screenshot({ path: join(directory, 'beta5-home.png') })
  await sidebar.getByRole('button', { name: '连接管理器', exact: true }).click()
  await page.locator('.connection-manager-main').getByText('开发服务器', { exact: true }).dblclick()
  const connect = page.locator('.connection-manager-button')
  await connect.waitFor()
  await connect.click()
  await page.locator('.connection-manager-main').getByText('测试服务器', { exact: true }).dblclick()
  await page.locator('.connection-manager-modal').waitFor({ state: 'detached' })
  assert.equal(await page.locator('.session-tab').count(), 2, 'Opening another connection retains the first tab')
  assert.match(await page.locator('.session-tab.active').innerText(), /测试服务器/)
  assert.deepEqual(await page.evaluate(() => window.calls), [
    ['open', 'server-0'],
    ['open', 'server-1']
  ])
  for (const theme of ['kimiterminal-dark', 'kimiterminal-light', 'codex-dark', 'codex-light']) {
    await page.evaluate((value) => window.setTheme(value), theme)
    for (const width of [1280, 1150, 920]) {
      await page.setViewportSize({ width, height: 790 })
      const button = await connect.boundingBox()
      const tabs = await page.locator('.fs-tabs').boundingBox()
      assert.ok(
        button.x >= tabs.x + tabs.width - 1 && button.x + button.width <= width,
        'Button stays outside scrolling tabs'
      )
      assert.ok(await connect.evaluate((el) => el.scrollWidth <= el.clientWidth), 'Connection label is not clipped')
      assert.ok(
        await connect.evaluate((el) => {
          const r = el.getBoundingClientRect()
          return el.contains(document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2))
        }),
        'Button remains clickable'
      )
      await page.screenshot({ path: join(directory, 'beta5-terminal-' + theme + '-' + width + '.png') })
    }
  }
  await page.evaluate(() => window.fixture.setFocus(true))
  await connect.click()
  await page.locator('.connection-manager-modal').waitFor()
  assert.deepEqual(errors, [])
  console.log(
    'PASS: home navigation, 14px menus, connection picker, existing tab retention, four themes at three widths and focus mode'
  )
} finally {
  await browser.close()
  await server.close()
}
