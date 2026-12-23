// 本项目由 fileterm 二开而来
import type { SavedTheme, ThemeConfig } from '@fileterm/core'
import type { ThemeMode } from '../../../../app/theme-config'
import type { SettingsTab } from '../constants'

export type SettingsModalControllerOptions = {
  theme: ThemeMode
  themeConfig: ThemeConfig
  customThemes: SavedTheme[]
  onSetTheme(value: ThemeMode): void
  onSetThemeConfig(value: ThemeConfig): void
  onSetCustomThemes(value: SavedTheme[]): void
  locale: 'zhCN' | 'enUS'
  onSetLocale(value: 'zhCN' | 'enUS'): void
  onOpenCommandManager(): void
  onOpenConnectionManager(): void
  onOpenLogsDirectory(): void
  initialTab: SettingsTab
  inline: boolean
}
