// 本项目由 fileterm 二开而来
import {
  createDefaultThemeConfig,
  DEFAULT_LOCAL_TERMINAL_SHELLS,
  DEFAULT_MCP_AGENT_PREFERENCES,
  DEFAULT_SSH_CONNECTION_DEFAULTS,
  DIAGNOSTIC_LOG_CATEGORIES,
  type ConnectionProfile,
  type DiagnosticLogCategories,
  type FileTermDesktopApi,
  type UiPreferences
} from '@fileterm/core'

export const profiles = [
  { id: 'fedora', name: 'Fedora 开发机', host: '192.168.126.1', username: 'root' },
  { id: 'test', name: '测试服务器', host: '192.0.2.12', username: 'deploy' },
  { id: 'database', name: '数据库服务器', host: '192.0.2.21', username: 'admin' },
  { id: 'gateway', name: '内网网关', host: '192.0.2.1', username: 'admin' },
  { id: 'backup', name: '备份服务器', host: '192.0.2.31', username: 'backup' }
].map((profile, order) => ({
  ...profile,
  type: 'ssh',
  port: 22,
  authType: 'password',
  remotePath: '/root',
  group: '',
  order,
  createdAt: '2026-12-08T00:00:00Z',
  updatedAt: '2026-12-08T00:00:00Z'
})) as ConnectionProfile[]

export const remoteFiles = [
  { name: '..', folder: true },
  { name: '.cache', folder: true },
  { name: '.config', folder: true },
  { name: '.ssh', folder: true },
  { name: 'apps', folder: true },
  { name: 'backups', folder: true },
  { name: 'logs', folder: true },
  { name: '.bashrc', folder: false },
  { name: '.bash_profile', folder: false },
  { name: 'deploy.sh', folder: false },
  { name: 'README.md', folder: false }
]

export const localFiles = [
  { name: '..', folder: true },
  { name: 'Desktop', folder: true },
  { name: 'Documents', folder: true },
  { name: 'Downloads', folder: true },
  { name: 'configs', folder: true },
  { name: 'release.tar.gz', folder: false }
]

export const preferences = {
  theme: 'fileterm-dark',
  themeConfig: createDefaultThemeConfig('dark'),
  customThemes: [],
  locale: 'zhCN',
  closeBehavior: 'ask',
  keyboardShortcuts: {},
  connectionDefaults: DEFAULT_SSH_CONNECTION_DEFAULTS,
  localTerminalShells: DEFAULT_LOCAL_TERMINAL_SHELLS,
  diagnosticLogCategories: Object.fromEntries(
    DIAGNOSTIC_LOG_CATEGORIES.map((category) => [category, false])
  ) as DiagnosticLogCategories,
  basicLoggingEnabled: true,
  diagnosticLogDefaultsVersion: 2,
  filetermThemeResetAppVersion: '2.3.5-beta.5',
  resourceMonitoringMetrics: [],
  resourceMonitoringMetricOrder: [],
  overviewSectionOrder: ['stats', 'recent', 'allConnections', 'quickActions'],
  mcpAgent: DEFAULT_MCP_AGENT_PREFERENCES,
  autoCheckUpdates: false,
  updateChannel: 'beta',
  terminalRenderer: 'dom',
  terminalFontWeight: 400,
  terminalZoomLocked: false,
  uiZoomLocked: false,
  uiZoomPercent: 100,
  filePanelRememberRatio: true,
  rememberWindowSize: true,
  showMacosMenuBarIcon: true,
  appIcon: 'classic',
  tabBarLayout: 'single-row',
  compactTabBar: false,
  overviewShowStats: true,
  overviewShowRecent: true,
  overviewShowAllConnections: true,
  overviewShowQuickActions: true
} as UiPreferences

// The preview uses example data and an in-memory bridge. It never opens SSH
// connections or touches the installed application's configuration.
export function installPreviewApi() {
  const listeners = new Set<(value: UiPreferences) => void>()
  const api = {
    platform: 'win32',
    appName: 'FileTerm',
    appVersion: '2.3.5-beta.5',
    getUiPreferences: async () => ({ ...preferences }),
    setUiPreferences: async (input: Partial<UiPreferences>) => {
      Object.assign(preferences, input)
      for (const listener of listeners) listener({ ...preferences })
      return { ...preferences }
    },
    onUiPreferencesChanged: (listener: (value: UiPreferences) => void) => {
      listeners.add(listener)
      return () => listeners.delete(listener)
    },
    getUpdateStatus: async () => ({ state: 'idle' }),
    getUiStateItem: async () => null,
    getGistSyncConfig: async () => ({ gistId: '', hasToken: false, hasEncryptionPassword: false }),
    getVersion: async () => '2.3.5-beta.5'
  }
  window.fileterm = new Proxy(api, {
    get(target, key) {
      if (key in target) return Reflect.get(target, key)
      if (String(key).startsWith('on')) return () => () => {}
      if (String(key).startsWith('list')) return async () => []
      return async () => null
    }
  }) as unknown as FileTermDesktopApi
}
