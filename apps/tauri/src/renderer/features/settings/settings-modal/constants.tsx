// 本项目由 fileterm 二开而来。
import { useEffect, useState } from 'react'
import type { MaterialIconName } from '../../../components/common/material-icon/material-icon'
import {
  createCodexThemeConfig,
  createDefaultThemeConfig,
  normalizeThemeConfig,
  type LocalTerminalPlatform,
  type LocalTerminalShellOption,
  type OverviewSectionId,
  type SavedTheme,
  type TerminalAnsiColorName,
  type ThemeConfig
} from '@fileterm/core'
import { getSavedThemeConfig, getThemeConfigFromTokenPreset, type Iterm2ThemePresetId } from '../../../app/theme-config'
import { type LocaleMessages } from '../../../i18n'
import { type AppIconName } from '../../common/app-icon'

export type SettingsTab = 'connections' | 'interface' | 'local-terminal' | 'sync' | 'tools' | 'system' | 'shortcuts'

export type SyncFeedback = {
  kind: 'success' | 'error'
  message: string
}

export type SettingsSidebarItem = {
  tab: SettingsTab
  labelKey: keyof LocaleMessages
} & ({ materialIcon: MaterialIconName; appIcon?: never } | { appIcon: AppIconName; materialIcon?: never })

export const SETTINGS_SIDEBAR_ITEMS: SettingsSidebarItem[] = [
  { tab: 'interface', labelKey: 'interfaceSettings', materialIcon: 'palette' },
  { tab: 'local-terminal', labelKey: 'localTerminalSettings', appIcon: 'terminal-file' },
  { tab: 'connections', labelKey: 'connectionDefaults', materialIcon: 'settings_ethernet' },
  { tab: 'sync', labelKey: 'configSync', materialIcon: 'cloud_sync' },
  { tab: 'shortcuts', labelKey: 'keyboardShortcuts', appIcon: 'terminal-file' },
  { tab: 'tools', labelKey: 'managerToolsShortcut', materialIcon: 'apps' },
  { tab: 'system', labelKey: 'systemLogsInfo', materialIcon: 'info' }
]

export const SETTINGS_TAB_SEARCH_TERMS: Record<SettingsTab, string> = {
  interface:
    'language locale chinese english 中文 英文 语言 close exit 退出 关闭 appearance overview theme color font ui window startup size menu bar tray icon macos renderer dom webgl terminal weight 字重 渲染器 终端 外观 概览 主题 颜色 字体 窗口 启动 大小 菜单栏 托盘 图标 layout tab tabs host group row compact height titlebar 布局 标签 标签页 二级 主机 分组 单行 紧凑 高度 标题栏',
  'local-terminal': 'terminal shell powershell pwsh bash zsh fish nushell 本地终端 shell',
  connections: 'connection ssh sftp ftp telnet reconnect resource monitor 连接 默认值 重连 监控',
  sync: 'sync gist github token backup cloud configuration 同步 备份 云端',
  tools: 'manager connection command key shortcut 管理器 连接 命令 密钥 快捷键',
  system:
    'system log diagnostics platform version category performance ssh monitoring 系统 日志 诊断 平台 版本 分类 开关 性能 监控',
  shortcuts: 'keyboard shortcuts hotkeys 快捷键 按键 热键'
}

const ITERM2_THEME_PRESETS: Array<{ id: Iterm2ThemePresetId; labelKey: keyof LocaleMessages }> = [
  { id: 'iterm2-dracula', labelKey: 'themePresetDracula' },
  { id: 'iterm2-nord', labelKey: 'themePresetNord' },
  { id: 'iterm2-gruvbox', labelKey: 'themePresetGruvbox' },
  { id: 'iterm2-catppuccin', labelKey: 'themePresetCatppuccin' },
  { id: 'iterm2-solarized', labelKey: 'themePresetSolarized' },
  { id: 'iterm2-tokyonight', labelKey: 'themePresetTokyoNight' }
]

export type ThemePresetFamily = 'fileterm' | 'codex' | Iterm2ThemePresetId
export type ThemePresetVariant = ThemeConfig['variant']

export const THEME_HEX_COLOR_PATTERN = /^#(?:[\da-f]{3,4}|[\da-f]{6}|[\da-f]{8})$/i
export const THEME_CONFIG_EXPORT_PREFIX = 'fileterm-theme-v1:'
export const THEME_CONFIG_IMPORT_PREFIXES = [THEME_CONFIG_EXPORT_PREFIX, 'codex-theme-v1:'] as const

export const ANSI_COLOR_NAMES: TerminalAnsiColorName[] = [
  'black',
  'red',
  'green',
  'yellow',
  'blue',
  'magenta',
  'cyan',
  'white',
  'brightBlack',
  'brightRed',
  'brightGreen',
  'brightYellow',
  'brightBlue',
  'brightMagenta',
  'brightCyan',
  'brightWhite'
]

export const ANSI_COLOR_LABELS: Record<TerminalAnsiColorName, string> = {
  black: 'Black',
  red: 'Red',
  green: 'Green',
  yellow: 'Yellow',
  blue: 'Blue',
  magenta: 'Magenta',
  cyan: 'Cyan',
  white: 'White',
  brightBlack: 'Bright Black',
  brightRed: 'Bright Red',
  brightGreen: 'Bright Green',
  brightYellow: 'Bright Yellow',
  brightBlue: 'Bright Blue',
  brightMagenta: 'Bright Magenta',
  brightCyan: 'Bright Cyan',
  brightWhite: 'Bright White'
}

export const LOCAL_TERMINAL_SHELL_CONFIGS: Array<{
  platform: LocalTerminalPlatform
  labelKey: 'localTerminalShellWindows' | 'localTerminalShellMacos' | 'localTerminalShellLinux'
  hintKey: 'localTerminalShellWindowsHint' | 'localTerminalShellMacosHint' | 'localTerminalShellLinuxHint'
  placeholder: string
}> = [
  {
    platform: 'win32',
    labelKey: 'localTerminalShellWindows',
    hintKey: 'localTerminalShellWindowsHint',
    placeholder: 'pwsh.exe'
  },
  {
    platform: 'darwin',
    labelKey: 'localTerminalShellMacos',
    hintKey: 'localTerminalShellMacosHint',
    placeholder: '/bin/zsh'
  },
  {
    platform: 'linux',
    labelKey: 'localTerminalShellLinux',
    hintKey: 'localTerminalShellLinuxHint',
    placeholder: '/bin/bash'
  }
]

export function localTerminalShellOptionsFor(detectedOptions: LocalTerminalShellOption[]) {
  const options = detectedOptions.map((option) => ({
    shell: option.shell,
    label: `${option.label} · ${option.path}`
  }))
  const seen = new Set<string>()
  return options
    .filter((option) => {
      if (seen.has(option.shell)) return false
      seen.add(option.shell)
      return true
    })
    .map((option) => ({ value: option.shell, label: option.label }))
}

export const THEME_PRESETS: Array<{
  id: ThemePresetFamily
  labelKey: keyof LocaleMessages
  getConfig: (variant: ThemePresetVariant) => ThemeConfig
}> = [
  {
    id: 'fileterm',
    labelKey: 'themePresetFileTerm',
    getConfig: (variant) => createDefaultThemeConfig(variant)
  },
  {
    id: 'codex',
    labelKey: 'themePresetCodex',
    getConfig: (variant) => createCodexThemeConfig(variant)
  },
  ...ITERM2_THEME_PRESETS.map((preset) => ({
    ...preset,
    getConfig: (variant: ThemePresetVariant) => getThemeConfigFromTokenPreset(preset.id, variant)
  }))
]

export function findMatchingThemePreset(themeConfig: ThemeConfig): (typeof THEME_PRESETS)[number] | undefined {
  if (!themeConfig) return undefined
  const normalizedTheme = normalizeThemeConfig(themeConfig, themeConfig.variant ?? 'dark')
  return THEME_PRESETS.find((preset) => {
    const matchesId =
      preset.id === 'fileterm'
        ? normalizedTheme.codeThemeId === 'fileterm' ||
          normalizedTheme.codeThemeId === 'fileterm-dark' ||
          normalizedTheme.codeThemeId === 'fileterm-light'
        : preset.id === 'codex'
          ? normalizedTheme.codeThemeId === 'codex' ||
            normalizedTheme.codeThemeId === 'codex-dark' ||
            normalizedTheme.codeThemeId === 'codex-light'
          : normalizedTheme.codeThemeId === preset.id
    // Preset identity is authoritative. User edits and saved/imported custom
    // themes are assigned `custom`, while legacy Kimi Terminal/Codex color tokens
    // can legitimately differ from the current renderer defaults.
    return matchesId
  })
}

export function sameThemeConfig(left: ThemeConfig, right: ThemeConfig) {
  return JSON.stringify(left) === JSON.stringify(right)
}

export function findSavedThemeForConfig(savedThemes: SavedTheme[], themeConfig: ThemeConfig) {
  if (!themeConfig) return undefined
  const normalizedTheme = normalizeThemeConfig(themeConfig, themeConfig.variant ?? 'dark')
  return savedThemes.find((candidate) =>
    sameThemeConfig(getSavedThemeConfig(candidate, normalizedTheme.variant), normalizedTheme)
  )
}

export function themeBaseIdForConfig(themeConfig: ThemeConfig): 'fileterm' | 'codex' {
  if (themeConfig.baseThemeId) return themeConfig.baseThemeId
  return themeConfig.codeThemeId === 'codex' || themeConfig.codeThemeId.startsWith('codex-') ? 'codex' : 'fileterm'
}

export function createCustomThemeId() {
  const randomId = typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function' ? crypto.randomUUID() : null
  return `custom-${randomId ?? `${Date.now()}-${Math.random().toString(36).slice(2, 10)}`}`
}

export function toColorInputValue(value: unknown) {
  if (typeof value !== 'string') return '#000000'
  const normalized = value.trim()
  if (/^#[\da-f]{6}$/i.test(normalized)) return normalized
  if (/^#[\da-f]{8}$/i.test(normalized)) return normalized.slice(0, 7)
  if (/^#[\da-f]{3}$/i.test(normalized)) {
    return `#${normalized
      .slice(1)
      .split('')
      .map((part) => `${part}${part}`)
      .join('')}`
  }
  if (/^#[\da-f]{4}$/i.test(normalized)) {
    return `#${normalized
      .slice(1, 4)
      .split('')
      .map((part) => `${part}${part}`)
      .join('')}`
  }
  return '#000000'
}

export function ThemeColorField({
  label,
  value,
  onChange
}: {
  label: string
  value: string | undefined | null
  onChange(value: string): void
}) {
  const safeValue = typeof value === 'string' ? value : '#000000'
  const [draft, setDraft] = useState(safeValue)

  useEffect(() => {
    setDraft(safeValue)
  }, [safeValue])

  return (
    <label className="theme-color-field">
      <span className="theme-color-field-label">{label}</span>
      <span className="theme-color-field-control">
        <input
          aria-label={label}
          className="theme-color-picker"
          onChange={(event) => onChange(event.target.value.toUpperCase())}
          type="color"
          value={toColorInputValue(safeValue)}
        />
        <input
          aria-label={`${label} HEX`}
          className="theme-color-text"
          onBlur={() => setDraft(safeValue)}
          onChange={(event) => {
            const nextValue = event.target.value ?? ''
            setDraft(nextValue)
            if (THEME_HEX_COLOR_PATTERN.test(nextValue.trim())) {
              onChange(nextValue.trim().toUpperCase())
            }
          }}
          spellCheck={false}
          value={draft}
        />
      </span>
    </label>
  )
}

export function clipboardUnavailableError(lastError: unknown) {
  return lastError instanceof Error ? lastError : new Error('Clipboard is unavailable')
}

export function sameOverviewSectionOrder(left: OverviewSectionId[], right: OverviewSectionId[]) {
  return left.length === right.length && left.every((sectionId, index) => sectionId === right[index])
}
