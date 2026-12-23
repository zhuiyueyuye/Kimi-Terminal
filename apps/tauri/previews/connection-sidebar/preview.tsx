// 本项目由 fileterm 二开而来
import { useEffect, useRef, useState, type CSSProperties, type PointerEvent, type ReactNode } from 'react'
import { createRoot } from 'react-dom/client'
import type { ConnectionProfile } from '@fileterm/core'
import { AppIcon, type AppIconName } from '../../src/renderer/features/common/app-icon'
import { MaterialIcon } from '../../src/renderer/components/common/material-icon/material-icon'
import { CloseButton } from '../../src/renderer/features/common/close-button'
import { DropdownSelect } from '../../src/renderer/features/common/dropdown-select'
import { VerticalScrollbar } from '../../src/renderer/features/common/vertical-scrollbar'
import { ContextMenu } from '../../src/renderer/features/common/context-menu'
import { ConnectionManagerModal } from '../../src/renderer/features/connections/connection-manager-modal'
import { SettingsModal } from '../../src/renderer/features/settings/settings-modal'
import { RemoteCapabilityPanel } from '../../src/renderer/features/files/remote-capability-panel'
import { applyThemeVariables, type ThemeMode } from '../../src/renderer/app/theme-config'
import { setLocale } from '../../src/renderer/i18n'
import { installPreviewApi, localFiles, preferences, profiles, remoteFiles } from './preview-data'
import '../../src/renderer/styles/index.css'
import './preview.css'

installPreviewApi()
setLocale('zhCN')
applyThemeVariables('fileterm-dark')
document.documentElement.dataset.platform = 'win32'

const noop = () => {}
type PreviewTab = { id: string; title: string; profileId?: string }

function ToolButton({
  label,
  icon,
  children,
  onClick,
  pressed
}: {
  label: string
  icon?: AppIconName
  children?: ReactNode
  onClick(): void
  pressed?: boolean
}) {
  return (
    <button
      type="button"
      className="layout-draft-tool"
      title={label}
      aria-label={label}
      aria-pressed={pressed}
      onClick={onClick}
    >
      {icon ? <AppIcon name={icon} size={16} /> : children}
    </button>
  )
}

function ScrollArea({ label, children }: { label: string; children: ReactNode }) {
  const scrollRef = useRef<HTMLDivElement>(null)
  return (
    <div className="layout-draft-scroll-area">
      <div className="layout-draft-scroll-content" ref={scrollRef}>
        {children}
      </div>
      <VerticalScrollbar ariaLabel={label} scrollRef={scrollRef} />
    </div>
  )
}

function PreviewTerminal({ profile, transcript }: { profile: ConnectionProfile; transcript: string[] }) {
  const username = 'username' in profile ? profile.username : 'root'
  return (
    <div className="layout-draft-terminal" aria-label="终端示例">
      <ScrollArea label="终端输出">
        <pre>
          <span className="layout-draft-prompt">
            {username}@{profile.id}:~#{' '}
          </span>
          cat /etc/os-release{'\n'}
          {
            'NAME="Fedora Linux"\nVERSION="44 (Workstation Edition)"\nID=fedora\nVERSION_ID=44\nPRETTY_NAME="Fedora Linux 44 (Workstation Edition)"\n'
          }
          <span className="layout-draft-terminal-muted">
            {
              'ANSI_COLOR="0;38;2;60;110;180"\nHOME_URL="https://fedoraproject.org/"\nDOCUMENTATION_URL="https://docs.fedoraproject.org/"\n'
            }
          </span>
          {'\n'}
          <span className="layout-draft-prompt">
            {username}@{profile.id}:~#{' '}
          </span>
          ls -lh{'\n'}
          {'total 24K\n'}
          {'drwxr-xr-x  4 root root 4.0K Dec  8 09:12  '}
          <span className="layout-draft-terminal-folder">apps</span>
          {'\n'}
          {'drwxr-xr-x  2 root root 4.0K Dec  8 09:30  '}
          <span className="layout-draft-terminal-folder">backups</span>
          {'\n'}
          {'drwxr-xr-x  3 root root 4.0K Dec  8 09:32  '}
          <span className="layout-draft-terminal-folder">logs</span>
          {'\n'}
          {'-rwxr-xr-x  1 root root 1.2K Dec  8 09:11  '}
          <span className="layout-draft-prompt">deploy.sh</span>
          {'\n'}
          {'-rw-r--r--  1 root root  864 Dec  8 08:56  README.md\n\n'}
          {transcript.length ? transcript.join('\n') + '\n\n' : ''}
          <span className="layout-draft-prompt">
            {username}@{profile.id}:~#{' '}
          </span>
          <span className="layout-draft-cursor" />
        </pre>
      </ScrollArea>
    </div>
  )
}

function Preview() {
  const [tabs, setTabs] = useState<PreviewTab[]>([
    { id: 'home', title: '新建标签' },
    { id: 'fedora', title: profiles[0].name, profileId: 'fedora' },
    { id: 'test', title: profiles[1].name, profileId: 'test' }
  ])
  const [activeTabId, setActiveTabId] = useState('fedora')
  const [showManager, setShowManager] = useState(false)
  const [showSettings, setShowSettings] = useState(false)
  const [focused, setFocused] = useState(false)
  const [searchVisible, setSearchVisible] = useState(false)
  const [search, setSearch] = useState('')
  const [fileFilter, setFileFilter] = useState('')
  const [fileMode, setFileMode] = useState('remote')
  const [panelView, setPanelView] = useState('file')
  const [path, setPath] = useState('/root')
  const [selectedFile, setSelectedFile] = useState('')
  const [follow, setFollow] = useState(true)
  const [sidebarWidth, setSidebarWidth] = useState(280)
  const [connectionHeight, setConnectionHeight] = useState(238)
  const [theme, setTheme] = useState<ThemeMode>('fileterm-dark')
  const [themeConfig, setThemeConfig] = useState(preferences.themeConfig)
  const [command, setCommand] = useState('')
  const [transcript, setTranscript] = useState<string[]>([])
  const [notice, setNotice] = useState('交互预览 · 示例连接')
  const [menu, setMenu] = useState<{ kind: string; x: number; y: number } | null>(null)
  const searchRef = useRef<HTMLInputElement>(null)
  const dialogTriggerRef = useRef<HTMLElement | null>(null)
  const dragCleanupRef = useRef<() => void>(noop)
  const nextTabId = useRef(1)
  const activeTab = tabs.find((tab) => tab.id === activeTabId)
  const profile = profiles.find((item) => item.id === activeTab?.profileId) ?? profiles[0]
  const filteredProfiles = profiles.filter((item) => item.name.toLowerCase().includes(search.toLowerCase()))
  const files = (fileMode === 'local' ? localFiles : remoteFiles).filter((item) => item.name.includes(fileFilter))
  const dialogOpen = showManager || showSettings

  useEffect(() => {
    if (searchVisible) searchRef.current?.focus()
  }, [searchVisible])
  useEffect(() => () => dragCleanupRef.current(), [])
  useEffect(() => {
    if (!dialogOpen) return
    const timer = window.setTimeout(
      () => document.querySelector<HTMLInputElement>('.connection-manager-modal input')?.focus(),
      0
    )
    const handleKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape') {
        setShowManager(false)
        setShowSettings(false)
      }
      if (event.key !== 'Tab') return
      const controls = [
        ...document.querySelectorAll<HTMLElement>(
          '.connection-manager-modal button:not(:disabled), .connection-manager-modal input:not(:disabled), .connection-manager-modal [tabindex="0"]'
        )
      ].filter((el) => el.getClientRects().length)
      const first = controls[0]
      const last = controls.at(-1)
      if (event.shiftKey && document.activeElement === first) {
        event.preventDefault()
        last?.focus()
      } else if (!event.shiftKey && document.activeElement === last) {
        event.preventDefault()
        first?.focus()
      }
    }
    document.addEventListener('keydown', handleKey)
    return () => {
      clearTimeout(timer)
      document.removeEventListener('keydown', handleKey)
      dialogTriggerRef.current?.focus()
    }
  }, [dialogOpen])
  useEffect(() => {
    const handler = (event: KeyboardEvent) => {
      if (dialogOpen || !event.altKey || event.ctrlKey || event.shiftKey || event.metaKey) return
      const number = Number(event.key)
      const tab = number === 9 ? tabs.at(-1) : tabs[number - 1]
      if (number >= 1 && number <= 9 && tab) {
        event.preventDefault()
        setActiveTabId(tab.id)
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [dialogOpen, tabs])

  const openManager = () => {
    dialogTriggerRef.current = document.activeElement as HTMLElement
    setShowManager(true)
  }
  const openSettings = () => {
    dialogTriggerRef.current = document.activeElement as HTMLElement
    setShowSettings(true)
  }
  const openProfile = (id: string) => {
    const selected = profiles.find((item) => item.id === id)
    if (!selected) return
    const existing = tabs.find((tab) => tab.profileId === id)
    const tabId = existing?.id ?? id
    if (!existing) setTabs((current) => [...current, { id: tabId, title: selected.name, profileId: id }])
    setActiveTabId(tabId)
    setShowManager(false)
    setTranscript([])
    setNotice('交互预览 · ' + selected.name)
  }
  const closeTab = (id: string) => {
    const remaining = tabs.filter((tab) => tab.id !== id)
    setTabs(remaining)
    if (activeTabId === id) setActiveTabId(remaining.at(-1)?.id ?? '')
  }
  const startResize = (event: PointerEvent<HTMLElement>, axis: 'x' | 'y') => {
    event.preventDefault()
    const start = axis === 'x' ? event.clientX : event.clientY
    const initial = axis === 'x' ? sidebarWidth : connectionHeight
    const move = (next: globalThis.PointerEvent) => {
      const delta = (axis === 'x' ? next.clientX : next.clientY) - start
      if (axis === 'x') setSidebarWidth(Math.max(230, Math.min(440, initial + delta)))
      else setConnectionHeight(Math.max(120, Math.min(window.innerHeight - 250, initial + delta)))
    }
    const cleanup = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', cleanup)
    }
    dragCleanupRef.current()
    dragCleanupRef.current = cleanup
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', cleanup)
  }
  const openMenu = (kind: string, element: HTMLElement) => {
    const rect = element.getBoundingClientRect()
    setMenu({ kind, x: rect.left, y: rect.bottom + 4 })
  }

  return (
    <>
      <div
        className={`connection-layout-preview ${focused ? 'is-focused' : ''}`}
        style={
          {
            '--layout-draft-sidebar-width': `${sidebarWidth}px`,
            '--layout-draft-connections-height': `${connectionHeight}px`
          } as CSSProperties
        }
      >
        <header className="layout-draft-menubar">
          <nav aria-label="应用菜单">
            {['文件', '视图', '窗口'].map((label) => (
              <button type="button" key={label} onClick={(event) => openMenu(label, event.currentTarget)}>
                {label}
              </button>
            ))}
          </nav>
          <div className="layout-draft-global-tools">
            <ToolButton label="设置" onClick={openSettings}>
              <MaterialIcon name="settings" />
            </ToolButton>
            <ToolButton
              label={focused ? '还原工作区' : '放大工作区'}
              pressed={focused}
              onClick={() => setFocused((value) => !value)}
            >
              <i className={focused ? 'layout-draft-collapse-icon' : 'layout-draft-expand-icon'} />
            </ToolButton>
          </div>
          <div className="layout-draft-window-controls" aria-label="窗口按钮示意">
            <ToolButton
              label="最小化窗口（示意）"
              icon="window-minimize"
              onClick={() => setNotice('窗口按钮仅作位置示意')}
            />
            <ToolButton
              label="最大化窗口（示意）"
              icon="window-maximize"
              onClick={() => setNotice('窗口按钮仅作位置示意')}
            />
            <ToolButton label="关闭窗口（示意）" icon="close" onClick={() => setNotice('可直接关闭浏览器预览标签')} />
          </div>
        </header>

        <aside className="layout-draft-sidebar" aria-label="连接和文件侧栏">
          <section className="layout-draft-connections">
            <header className="layout-draft-panel-header">
              <h2>连接管理器</h2>
              <div>
                <ToolButton
                  label="搜索连接"
                  icon="search"
                  pressed={searchVisible}
                  onClick={() => {
                    setSearchVisible((value) => !value)
                    setSearch('')
                  }}
                />
                <ToolButton label="展开连接管理器" onClick={openManager}>
                  <MaterialIcon name="settings_ethernet" />
                </ToolButton>
              </div>
            </header>
            {searchVisible ? (
              <div className="layout-draft-search">
                <AppIcon name="search" />
                <input
                  ref={searchRef}
                  aria-label="搜索连接名称"
                  placeholder="搜索连接名称"
                  value={search}
                  onChange={(event) => setSearch(event.target.value)}
                />
              </div>
            ) : null}
            <ScrollArea label="连接列表">
              {filteredProfiles.map((item) => (
                <button
                  type="button"
                  className={`layout-draft-connection ${activeTab?.profileId === item.id ? 'is-selected' : ''}`}
                  aria-pressed={activeTab?.profileId === item.id}
                  title={item.name}
                  onClick={() => openProfile(item.id)}
                  key={item.id}
                >
                  {item.name}
                </button>
              ))}
              {!filteredProfiles.length ? <p className="layout-draft-empty-copy">没有匹配的连接</p> : null}
            </ScrollArea>
          </section>
          <div
            className="layout-draft-row-resizer"
            role="separator"
            aria-label="调整连接列表高度"
            aria-orientation="horizontal"
            aria-valuenow={connectionHeight}
            tabIndex={0}
            onPointerDown={(event) => startResize(event, 'y')}
            onKeyDown={(event) => {
              if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
                event.preventDefault()
                setConnectionHeight((value) =>
                  Math.max(120, Math.min(window.innerHeight - 250, value + (event.key === 'ArrowUp' ? -20 : 20)))
                )
              }
            }}
          />
          <section className="layout-draft-files">
            <div className="layout-draft-file-tabs" role="tablist" aria-label="侧栏功能">
              {[
                ['file', '文件'],
                ['command', '命令'],
                ['tunnel', '隧道']
              ].map(([value, label]) => (
                <button
                  key={value}
                  type="button"
                  role="tab"
                  aria-selected={panelView === value}
                  onClick={() => setPanelView(value)}
                >
                  {label}
                </button>
              ))}
            </div>
            {panelView === 'file' ? (
              <>
                <div className="layout-draft-file-toolbar">
                  <DropdownSelect
                    ariaLabel="文件位置"
                    value={fileMode}
                    onChange={(value) => {
                      setFileMode(value)
                      setSelectedFile('')
                      setFileFilter('')
                    }}
                    options={[
                      { value: 'remote', label: '远程文件' },
                      { value: 'local', label: '本地文件' }
                    ]}
                    menuWidth="auto"
                  />
                  <div className="layout-draft-file-actions">
                    <ToolButton
                      label="上传文件"
                      icon="upload"
                      onClick={() => setNotice('上传入口保留，可从本地选择文件')}
                    />
                    <ToolButton
                      label="下载文件"
                      icon="download"
                      onClick={() => setNotice(selectedFile ? `已选择：${selectedFile}` : '先选择要下载的文件')}
                    />
                    <ToolButton label="刷新文件" icon="refresh" onClick={() => setNotice('文件列表已刷新（示例）')} />
                    <ToolButton label="更多文件操作" onClick={eventlessMenu}>
                      <MaterialIcon name="more_horiz" />
                    </ToolButton>
                  </div>
                </div>
                <div className="layout-draft-path">
                  <ToolButton label="上级目录" icon="arrow-up" onClick={() => setPath('/')} />
                  <span title={fileMode === 'remote' ? path : 'C:\\Users\\Administrator'}>
                    {fileMode === 'remote' ? path : 'C:\\Users\\Administrator'}
                  </span>
                  <button
                    type="button"
                    className="layout-draft-follow"
                    aria-pressed={follow}
                    onClick={() => setFollow((value) => !value)}
                  >
                    跟随终端
                  </button>
                </div>
                <div className="layout-draft-search layout-draft-file-search">
                  <AppIcon name="search" />
                  <input
                    aria-label="筛选文件"
                    placeholder="筛选文件"
                    value={fileFilter}
                    onChange={(event) => setFileFilter(event.target.value)}
                  />
                </div>
                <ScrollArea label="文件列表">
                  <div className="layout-draft-file-column">名称</div>
                  {files.map((item) => (
                    <button
                      key={item.name}
                      type="button"
                      className={`layout-draft-file-row ${selectedFile === item.name ? 'is-selected' : ''}`}
                      onClick={() => setSelectedFile(item.name)}
                      onDoubleClick={() => {
                        if (item.folder) setPath(item.name === '..' ? '/' : path.replace(/\/$/, '') + '/' + item.name)
                      }}
                    >
                      <AppIcon name={item.folder ? 'folder' : 'file'} size={16} />
                      <span>{item.name}</span>
                    </button>
                  ))}
                </ScrollArea>
                <footer className="layout-draft-file-status">
                  <span>{files.length} 项</span>
                  {fileMode === 'remote' ? (
                    <RemoteCapabilityPanel
                      capabilities={{
                        protocol: 'sftp',
                        protocolVersion: '3',
                        checksumAlgorithms: ['SHA-256 (SSH exec)'],
                        extensions: ['statvfs@openssh.com'],
                        symlink: true,
                        hardlink: true,
                        serverCopy: true
                      }}
                    />
                  ) : (
                    <span>本地</span>
                  )}
                </footer>
              </>
            ) : (
              <div className="layout-draft-secondary-panel">
                <AppIcon name={panelView === 'command' ? 'terminal' : 'shield'} size={24} />
                <h3>{panelView === 'command' ? '常用命令' : 'SSH 隧道'}</h3>
                <p>{panelView === 'command' ? '命令面板保留在这里' : '隧道面板保留在这里'}</p>
                <button type="button" onClick={() => setPanelView('file')}>
                  返回文件
                </button>
              </div>
            )}
          </section>
        </aside>

        <div
          className="layout-draft-column-resizer"
          role="separator"
          aria-label="调整侧栏宽度"
          aria-orientation="vertical"
          aria-valuenow={sidebarWidth}
          tabIndex={0}
          onPointerDown={(event) => startResize(event, 'x')}
          onKeyDown={(event) => {
            if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
              event.preventDefault()
              setSidebarWidth((value) => Math.max(230, Math.min(440, value + (event.key === 'ArrowLeft' ? -20 : 20))))
            }
          }}
        />
        <div className="layout-draft-tabbar" aria-label="终端标签页">
          <div className="layout-draft-tab-scroll">
            {tabs.map((tab, index) => (
              <div
                className={`layout-draft-tab ${tab.profileId ? '' : 'is-home'} ${activeTabId === tab.id ? 'is-active' : ''}`}
                key={tab.id}
              >
                <button
                  type="button"
                  className="layout-draft-tab-select"
                  onClick={() => setActiveTabId(tab.id)}
                  title={tab.title}
                >
                  <small>{index + 1}</small>
                  <span>{tab.title}</span>
                  {tab.profileId ? <i className="layout-draft-status-dot" /> : null}
                </button>
                <CloseButton aria-label={`关闭 ${tab.title}`} size="tab" onClick={() => closeTab(tab.id)} />
              </div>
            ))}
            <ToolButton
              label="新建标签页"
              icon="plus"
              onClick={() => {
                const id = `home-${nextTabId.current++}`
                setTabs((current) => [...current, { id, title: '新建标签' }])
                setActiveTabId(id)
              }}
            />
          </div>
        </div>
        <main className="layout-draft-main">
          {activeTab?.profileId ? (
            <>
              <PreviewTerminal profile={profile} transcript={transcript} />
              <form
                className="layout-draft-command-input"
                onSubmit={(event) => {
                  event.preventDefault()
                  if (command.trim()) {
                    setTranscript((current) => [
                      ...current,
                      `$ ${command}`,
                      command.trim() === 'pwd'
                        ? path
                        : command.trim() === 'ls'
                          ? 'apps  backups  logs  deploy.sh  README.md'
                          : '布局预览：示例命令已接收'
                    ])
                    setCommand('')
                  }
                }}
              >
                <AppIcon name="terminal" size={16} />
                <input
                  aria-label="命令输入预览"
                  placeholder="输入命令，按 Enter 发送"
                  value={command}
                  onChange={(event) => setCommand(event.target.value)}
                />
                <span>当前会话</span>
                <button type="submit" aria-label="发送命令">
                  <AppIcon name="arrow-right" size={16} />
                </button>
              </form>
            </>
          ) : (
            <div className="layout-draft-start">
              <AppIcon name="connections" size={28} />
              <h1>选择一个连接</h1>
              <p>点击左侧名称打开终端</p>
              <button type="button" onClick={openManager}>
                打开连接管理器
              </button>
            </div>
          )}
        </main>
        <footer className="layout-draft-status">
          <span>{notice}</span>
          <span>{activeTab?.profileId ? 'SSH · UTF-8' : '准备连接'}</span>
        </footer>
      </div>
      {showManager ? (
        <ConnectionManagerModal
          profiles={profiles}
          folders={[]}
          onClose={() => setShowManager(false)}
          onOpenProfile={openProfile}
          onCreate={() => setNotice('预览中展示已有的示例连接')}
          onDeleteProfile={noop}
          onEditProfile={() => setNotice('此处为完整连接管理器布局预览')}
          onCreateFolder={noop}
          onDeleteFolder={noop}
          onUpdateFolder={noop}
          onUpdateOrder={noop}
        />
      ) : null}
      {showSettings ? (
        <SettingsModal
          theme={theme}
          themeConfig={themeConfig}
          customThemes={[]}
          locale="zhCN"
          onSetTheme={(value) => {
            setTheme(value)
            applyThemeVariables(value)
          }}
          onSetThemeConfig={setThemeConfig}
          onSetCustomThemes={noop}
          onSetLocale={noop}
          onOpenCommandManager={() => {
            setShowSettings(false)
            setPanelView('command')
          }}
          onOpenConnectionManager={() => {
            setShowSettings(false)
            setShowManager(true)
          }}
          onOpenLogsDirectory={noop}
          onClose={() => setShowSettings(false)}
        />
      ) : null}
      {menu ? (
        <ContextMenu
          position={{ x: menu.x, y: menu.y }}
          onClose={() => setMenu(null)}
          items={
            menu.kind === '文件操作'
              ? [
                  { label: '新建文件', action: () => setNotice('新建文件入口保留') },
                  { label: '新建文件夹', action: () => setNotice('新建文件夹入口保留') },
                  { label: '文件传输', action: () => setNotice('文件传输入口保留') },
                  { label: '切换 Root 文件视图', action: () => setNotice('Root 文件视图入口保留') }
                ]
              : menu.kind === '文件'
                ? [
                    { label: '连接管理器', action: openManager },
                    { label: '设置', action: openSettings }
                  ]
                : menu.kind === '视图'
                  ? [
                      { label: focused ? '还原工作区' : '放大工作区', action: () => setFocused((value) => !value) },
                      {
                        label: theme.includes('light') ? '切换暗色主题' : '切换亮色主题',
                        action: () => {
                          const next = theme.includes('light') ? 'fileterm-dark' : 'fileterm-light'
                          setTheme(next)
                          applyThemeVariables(next)
                        }
                      }
                    ]
                  : [{ label: '窗口控制按钮位于右上角', action: noop }]
          }
        />
      ) : null}
    </>
  )

  function eventlessMenu() {
    const trigger = document.activeElement
    if (trigger instanceof HTMLElement) openMenu('文件操作', trigger)
  }
}

createRoot(document.getElementById('root')!).render(<Preview />)
