// 本项目由 fileterm 二开而来。
import { useRef, useState } from 'react'
import {
  DEFAULT_UI_ZOOM_PERCENT,
  DEFAULT_LOCAL_TERMINAL_SHELLS,
  DEFAULT_OVERVIEW_SECTION_ORDER,
  DEFAULT_SSH_CONNECTION_DEFAULTS,
  type AppUpdateStatus,
  type AppIconVariant,
  type BackupDownloadMode,
  type ImportedFont,
  type LocalTerminalShellOption,
  type LocalTerminalShellPreferences,
  type OverviewSectionId,
  type SshConnectionDefaults,
  type TerminalRenderer,
  type GistSyncConfig
} from '@fileterm/core'
import type { ManagerDropPosition } from '../../../common/manager-drag'
import { getTerminalRendererPreference } from '../../../../app/terminal-renderer-preference'
import { type SettingsTab, type SyncFeedback as SettingsSyncFeedback } from '../constants'

export function useSettingsModalState(initialTab: SettingsTab) {
  const [activeTab, setActiveTab] = useState<SettingsTab>(initialTab)
  const [settingsSearchQuery, setSettingsSearchQuery] = useState('')
  const [updateStatus, setUpdateStatus] = useState<AppUpdateStatus | null>(null)
  const [autoCheckUpdates, setAutoCheckUpdates] = useState(false)
  const [updateChannel, setUpdateChannel] = useState<'stable' | 'beta'>('beta')
  const [isSavingUpdatePreference, setIsSavingUpdatePreference] = useState(false)
  const [updatePreferenceError, setUpdatePreferenceError] = useState<string | null>(null)
  const [terminalZoomLocked, setTerminalZoomLocked] = useState(false)
  const [terminalRenderer, setTerminalRenderer] = useState<TerminalRenderer>(getTerminalRendererPreference)
  const [isSavingTerminalRendererPreference, setIsSavingTerminalRendererPreference] = useState(false)
  const [terminalRendererPreferenceError, setTerminalRendererPreferenceError] = useState<string | null>(null)
  const [isSavingTerminalZoomPreference, setIsSavingTerminalZoomPreference] = useState(false)
  const [terminalZoomPreferenceError, setTerminalZoomPreferenceError] = useState<string | null>(null)
  const [uiZoomLocked, setUiZoomLocked] = useState(false)
  const [isSavingUiZoomPreference, setIsSavingUiZoomPreference] = useState(false)
  const [uiZoomPreferenceError, setUiZoomPreferenceError] = useState<string | null>(null)
  const [localTerminalShells, setLocalTerminalShells] = useState<LocalTerminalShellPreferences>(() => ({
    ...DEFAULT_LOCAL_TERMINAL_SHELLS
  }))
  const [localTerminalShellDrafts, setLocalTerminalShellDrafts] = useState<LocalTerminalShellPreferences>(() => ({
    ...DEFAULT_LOCAL_TERMINAL_SHELLS
  }))
  const [localTerminalShellOptions, setLocalTerminalShellOptions] = useState<LocalTerminalShellOption[]>([])
  const [isLoadingLocalTerminalShellOptions, setIsLoadingLocalTerminalShellOptions] = useState(false)
  const [localTerminalShellScanVersion, setLocalTerminalShellScanVersion] = useState(0)
  const [isSavingLocalTerminalShells, setIsSavingLocalTerminalShells] = useState(false)
  const [localTerminalShellMessage, setLocalTerminalShellMessage] = useState<string | null>(null)
  const [localTerminalShellError, setLocalTerminalShellError] = useState<string | null>(null)
  const [filePanelRememberRatio, setFilePanelRememberRatio] = useState(true)
  const [isSavingFilePanelPreference, setIsSavingFilePanelPreference] = useState(false)
  const [filePanelPreferenceError, setFilePanelPreferenceError] = useState<string | null>(null)
  const [rememberWindowSize, setRememberWindowSize] = useState(false)
  const [isSavingWindowSizePreference, setIsSavingWindowSizePreference] = useState(false)
  const [windowSizePreferenceError, setWindowSizePreferenceError] = useState<string | null>(null)
  const [showMacosMenuBarIcon, setShowMacosMenuBarIcon] = useState(true)
  const [isSavingMacosMenuBarIcon, setIsSavingMacosMenuBarIcon] = useState(false)
  const [macosMenuBarIconPreferenceError, setMacosMenuBarIconPreferenceError] = useState<string | null>(null)
  const [appIcon, setAppIcon] = useState<AppIconVariant>('classic')
  const [isSavingAppIcon, setIsSavingAppIcon] = useState(false)
  const [appIconPreferenceError, setAppIconPreferenceError] = useState<string | null>(null)
  const [uiZoomPercent, setUiZoomPercent] = useState(DEFAULT_UI_ZOOM_PERCENT)
  const [isSavingUiZoomPercent, setIsSavingUiZoomPercent] = useState(false)
  const [uiZoomPercentError, setUiZoomPercentError] = useState<string | null>(null)
  const [importedFonts, setImportedFonts] = useState<ImportedFont[]>([])
  const [isImportingFont, setIsImportingFont] = useState(false)
  const [fontImportError, setFontImportError] = useState<string | null>(null)
  const [fontToDelete, setFontToDelete] = useState<ImportedFont | null>(null)
  const [themeConfigOperation, setThemeConfigOperation] = useState<'import' | 'copy' | null>(null)
  const themeConfigOperationRef = useRef<typeof themeConfigOperation>(null)
  const [themeConfigMessage, setThemeConfigMessage] = useState<{
    text: string
    kind: 'success' | 'error' | 'warning'
  } | null>(null)
  const [customThemeName, setCustomThemeName] = useState('')
  const [editingCustomThemeId, setEditingCustomThemeId] = useState<string | null>(null)
  const [showDeleteThemeConfirm, setShowDeleteThemeConfirm] = useState(false)
  const [connectionDefaults, setConnectionDefaults] = useState<SshConnectionDefaults>(() => ({
    ...DEFAULT_SSH_CONNECTION_DEFAULTS
  }))
  const [isSavingConnectionDefaults, setIsSavingConnectionDefaults] = useState(false)
  const [connectionDefaultsError, setConnectionDefaultsError] = useState<string | null>(null)
  const [overviewShowStats, setOverviewShowStats] = useState(true)
  const [overviewShowRecent, setOverviewShowRecent] = useState(true)
  const [overviewShowAllConnections, setOverviewShowAllConnections] = useState(true)
  const [overviewShowQuickActions, setOverviewShowQuickActions] = useState(true)
  const [overviewSectionOrder, setOverviewSectionOrder] = useState<OverviewSectionId[]>(() => [
    ...DEFAULT_OVERVIEW_SECTION_ORDER
  ])
  const [draggingOverviewSection, setDraggingOverviewSection] = useState<OverviewSectionId | null>(null)
  const [dragOverOverviewSection, setDragOverOverviewSection] = useState<OverviewSectionId | null>(null)
  const [overviewDragPosition, setOverviewDragPosition] = useState<ManagerDropPosition | null>(null)
  const [isSavingOverviewPreference, setIsSavingOverviewPreference] = useState(false)
  const [overviewPreferenceError, setOverviewPreferenceError] = useState<string | null>(null)
  const [syncConfig, setSyncConfig] = useState<GistSyncConfig | null>(null)
  const [gistToken, setGistToken] = useState('')
  const [syncFeedback, setSyncFeedback] = useState<SettingsSyncFeedback | null>(null)
  const [backupDownloadMode, setBackupDownloadMode] = useState<BackupDownloadMode>('merge-local')
  const [syncOperation, setSyncOperation] = useState<'load' | 'save' | 'test' | 'upload' | 'download' | null>(null)
  const syncOperationRef = useRef<typeof syncOperation>(null)
  const overviewDragStateRef = useRef<{
    source: OverviewSectionId | null
    target: OverviewSectionId | null
    position: ManagerDropPosition | null
  }>({ source: null, target: null, position: null })
  const suppressOverviewCardClickRef = useRef(false)

  return {
    activeTab,
    setActiveTab,
    settingsSearchQuery,
    setSettingsSearchQuery,
    updateStatus,
    setUpdateStatus,
    autoCheckUpdates,
    setAutoCheckUpdates,
    updateChannel,
    setUpdateChannel,
    isSavingUpdatePreference,
    setIsSavingUpdatePreference,
    updatePreferenceError,
    setUpdatePreferenceError,
    terminalZoomLocked,
    setTerminalZoomLocked,
    terminalRenderer,
    setTerminalRenderer,
    isSavingTerminalRendererPreference,
    setIsSavingTerminalRendererPreference,
    terminalRendererPreferenceError,
    setTerminalRendererPreferenceError,
    isSavingTerminalZoomPreference,
    setIsSavingTerminalZoomPreference,
    terminalZoomPreferenceError,
    setTerminalZoomPreferenceError,
    uiZoomLocked,
    setUiZoomLocked,
    isSavingUiZoomPreference,
    setIsSavingUiZoomPreference,
    uiZoomPreferenceError,
    setUiZoomPreferenceError,
    localTerminalShells,
    setLocalTerminalShells,
    localTerminalShellDrafts,
    setLocalTerminalShellDrafts,
    localTerminalShellOptions,
    setLocalTerminalShellOptions,
    isLoadingLocalTerminalShellOptions,
    setIsLoadingLocalTerminalShellOptions,
    localTerminalShellScanVersion,
    setLocalTerminalShellScanVersion,
    isSavingLocalTerminalShells,
    setIsSavingLocalTerminalShells,
    localTerminalShellMessage,
    setLocalTerminalShellMessage,
    localTerminalShellError,
    setLocalTerminalShellError,
    filePanelRememberRatio,
    setFilePanelRememberRatio,
    isSavingFilePanelPreference,
    setIsSavingFilePanelPreference,
    filePanelPreferenceError,
    setFilePanelPreferenceError,
    rememberWindowSize,
    setRememberWindowSize,
    isSavingWindowSizePreference,
    setIsSavingWindowSizePreference,
    windowSizePreferenceError,
    setWindowSizePreferenceError,
    showMacosMenuBarIcon,
    setShowMacosMenuBarIcon,
    isSavingMacosMenuBarIcon,
    setIsSavingMacosMenuBarIcon,
    macosMenuBarIconPreferenceError,
    setMacosMenuBarIconPreferenceError,
    appIcon,
    setAppIcon,
    isSavingAppIcon,
    setIsSavingAppIcon,
    appIconPreferenceError,
    setAppIconPreferenceError,
    uiZoomPercent,
    setUiZoomPercent,
    isSavingUiZoomPercent,
    setIsSavingUiZoomPercent,
    uiZoomPercentError,
    setUiZoomPercentError,
    importedFonts,
    setImportedFonts,
    isImportingFont,
    setIsImportingFont,
    fontImportError,
    setFontImportError,
    fontToDelete,
    setFontToDelete,
    themeConfigOperation,
    setThemeConfigOperation,
    themeConfigOperationRef,
    themeConfigMessage,
    setThemeConfigMessage,
    customThemeName,
    setCustomThemeName,
    editingCustomThemeId,
    setEditingCustomThemeId,
    showDeleteThemeConfirm,
    setShowDeleteThemeConfirm,
    connectionDefaults,
    setConnectionDefaults,
    isSavingConnectionDefaults,
    setIsSavingConnectionDefaults,
    connectionDefaultsError,
    setConnectionDefaultsError,
    overviewShowStats,
    setOverviewShowStats,
    overviewShowRecent,
    setOverviewShowRecent,
    overviewShowAllConnections,
    setOverviewShowAllConnections,
    overviewShowQuickActions,
    setOverviewShowQuickActions,
    overviewSectionOrder,
    setOverviewSectionOrder,
    draggingOverviewSection,
    setDraggingOverviewSection,
    dragOverOverviewSection,
    setDragOverOverviewSection,
    overviewDragPosition,
    setOverviewDragPosition,
    isSavingOverviewPreference,
    setIsSavingOverviewPreference,
    overviewPreferenceError,
    setOverviewPreferenceError,
    syncConfig,
    setSyncConfig,
    gistToken,
    setGistToken,
    syncFeedback,
    setSyncFeedback,
    backupDownloadMode,
    setBackupDownloadMode,
    syncOperation,
    setSyncOperation,
    syncOperationRef,
    overviewDragStateRef,
    suppressOverviewCardClickRef,
    desktopApi: window.fileterm,
    updatePreviewState: import.meta.env.DEV ? import.meta.env.VITE_UPDATE_PREVIEW : undefined
  }
}

export type SettingsModalState = ReturnType<typeof useSettingsModalState>

export type SettingsModalDesktopApi = SettingsModalState['desktopApi']
