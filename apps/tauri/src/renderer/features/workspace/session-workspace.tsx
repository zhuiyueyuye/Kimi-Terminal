// 本项目由 fileterm 二开而来
import { createPortal } from 'react-dom'
import { WorkspaceFileHostContext } from '../layout/workspace-file-host'
import { use, useState, type CSSProperties, type Dispatch, type DragEvent, type SetStateAction } from 'react'
import type {
  CommandExecutionOptions,
  CommandFolder,
  CommandTemplateInput,
  CommandTemplate,
  LocalFileItem,
  RemoteFileItem,
  FilePaneMode,
  SessionSnapshot,
  WorkspaceTab
} from '@fileterm/core'
import { TerminalView } from '../../components/terminal-view'
import type { SendScope, SessionSendTarget } from '../common/session-send-targets'
import { AppIcon } from '../common/app-icon'
import { FileManager } from '../files/file-manager'
import { TerminalDock } from '../terminal/terminal-dock'
import { t } from '../../i18n'
import { SplitPaneLayout } from './split-pane-layout'
import type { FilePanelSnapTarget } from './file-panel-snap'
import { useFileSidebar, MIN_FILE_SIDEBAR_WIDTH } from './use-file-sidebar'
import './session-file-sidebar.css'

export function SessionWorkspace({
  activeTab,
  terminalActiveTab,
  splitRootTab,
  splitPaneSessions,
  activePaneTabId,
  onClosePane,
  onCloseTab,
  onSplitPane,
  onActivatePane,
  onSetPaneWeights,
  activeView,
  onActiveViewChange,
  filePaneMode,
  onSetProfileFilePaneMode,
  commandPaneWidth,
  onCommandPaneWidthChange,
  activeSession,
  terminalActiveSession,
  rememberFilePanelRatio,
  sendTargets,
  terminalDockSendScope,
  terminalDockSelectedTabIds,
  localItems,
  localPath,
  localPanePath,
  isLocalNetworkShare,
  isLocalDirectoryLoading,
  isWorkspaceRefreshing,
  isWorkspaceSwitching,
  canPasteToLocal,
  canPasteToRemote,
  clipboardStatusText,
  localCutPaths,
  remoteCutPaths,
  commandFolders,
  commandTemplates,
  isBusy,
  onCopyItems,
  onCutItems,
  onClearCutState,
  onExecuteCommand,
  onSendTerminalCommand,
  onSaveTemporaryCommand,
  onUpdateCommand,
  onTerminalDockSendScopeChange,
  onTerminalDockSelectedTabIdsChange,
  onOpenCommandManager,
  onOpenFileTransfers,
  onOpenLocalItem,
  onOpenLocalPath,
  onBackToLocalComputer,
  onOpenRemoteItem,
  onOpenRemotePath,
  onPasteIntoPane,
  onRequestChangePermissions,
  onRequestDelete,
  onRequestNewFile,
  onRequestNewFolder,
  onRequestQuickDelete,
  onRequestRename,
  onToggleFollowShellCwd,
  onToggleRemoteFileAccessMode,
  remoteFileAccessMode,
  isRemoteDirectoryLoading,
  onRefresh,
  onUploadFiles,
  onChooseUploadFiles,
  onDownloadFiles,
  onDownloadLocalNetworkFiles,
  onDropUpload,
  isWorkspaceFocusMode,
  isActive = true
}: {
  activeTab: WorkspaceTab
  terminalActiveTab: WorkspaceTab
  splitRootTab?: WorkspaceTab
  splitPaneSessions: Record<string, SessionSnapshot>
  activePaneTabId?: string
  onClosePane(paneTabId: string): void
  onCloseTab(): void
  onSplitPane(paneTabId: string, direction: 'row' | 'column'): void
  onActivatePane(paneTabId: string): void
  onSetPaneWeights(panePath: number[], weights: number[]): void
  activeView: 'file' | 'command' | 'tunnel'
  onActiveViewChange(view: 'file' | 'command' | 'tunnel'): void
  filePaneMode: FilePaneMode
  onSetProfileFilePaneMode(profileId: string, mode: FilePaneMode): Promise<void>
  commandPaneWidth: number
  onCommandPaneWidthChange(width: number): void
  activeSession: SessionSnapshot
  terminalActiveSession: SessionSnapshot
  filePanelHeight: number
  onFilePanelHeightChange: Dispatch<SetStateAction<number>>
  filePanelRatio: number
  onFilePanelRatioCommit(ratio: number): void
  filePanelSnapTarget: FilePanelSnapTarget | null
  onFilePanelSnapTargetCommit(target: FilePanelSnapTarget | null): void
  rememberFilePanelRatio: boolean
  sendTargets: SessionSendTarget[]
  terminalDockSendScope: SendScope
  terminalDockSelectedTabIds: string[]
  localItems: LocalFileItem[]
  localPath: string
  localPanePath: string
  isLocalNetworkShare: boolean
  isLocalDirectoryLoading: boolean
  isWorkspaceRefreshing: boolean
  isWorkspaceSwitching: boolean
  canPasteToLocal: boolean
  canPasteToRemote: boolean
  clipboardStatusText: string | null
  localCutPaths: string[]
  remoteCutPaths: string[]
  commandFolders: CommandFolder[]
  commandTemplates: CommandTemplate[]
  isBusy: boolean
  onCopyItems(pane: 'local' | 'remote', items: Array<LocalFileItem | RemoteFileItem>): void
  onCutItems(pane: 'local' | 'remote', items: Array<LocalFileItem | RemoteFileItem>): void
  onClearCutState(): void
  onExecuteCommand(
    commandId: string,
    args: string[],
    options: CommandExecutionOptions,
    scope: SendScope,
    selectedTabIds: string[]
  ): void
  onSendTerminalCommand(
    command: string,
    options?: CommandExecutionOptions,
    scope?: SendScope,
    selectedTabIds?: string[]
  ): Promise<void>
  onSaveTemporaryCommand(command: string, appendCarriageReturn: boolean): Promise<boolean> | boolean | void
  onUpdateCommand(commandId: string, input: CommandTemplateInput): Promise<boolean> | boolean | void
  onTerminalDockSendScopeChange(scope: SendScope, rememberSelection: boolean): void
  onTerminalDockSelectedTabIdsChange(tabIds: string[], rememberSelection: boolean): void
  onOpenCommandManager(): void
  onOpenFileTransfers(): void
  onOpenLocalItem(item: LocalFileItem): void
  onOpenLocalPath(path: string): void
  onBackToLocalComputer(): void
  onOpenRemoteItem(item: RemoteFileItem): void
  onOpenRemotePath(path: string): void
  onPasteIntoPane(pane: 'local' | 'remote'): void
  onRequestChangePermissions(pane: 'local' | 'remote', item: LocalFileItem | RemoteFileItem): void
  onRequestDelete(pane: 'local' | 'remote', items: Array<LocalFileItem | RemoteFileItem>): void
  onRequestNewFile(pane: 'local' | 'remote', directoryPath: string): void
  onRequestNewFolder(pane: 'local' | 'remote', directoryPath: string): void
  onRequestQuickDelete(pane: 'local' | 'remote', items: Array<LocalFileItem | RemoteFileItem>): void
  onRequestRename(pane: 'local' | 'remote', item: LocalFileItem | RemoteFileItem): void
  onToggleFollowShellCwd(): void
  onToggleRemoteFileAccessMode(): void
  remoteFileAccessMode: 'user' | 'root'
  isRemoteDirectoryLoading: boolean
  onRefresh(): void
  onUploadFiles(items: LocalFileItem[]): void
  onChooseUploadFiles(): void
  onDownloadFiles(items: RemoteFileItem[], targetDirectory?: string): void
  onDownloadLocalNetworkFiles(items: LocalFileItem[]): void
  onDropUpload(event: DragEvent<HTMLDivElement>): void
  isWorkspaceFocusMode: boolean
  isActive?: boolean
}) {
  const fileHost = use(WorkspaceFileHostContext)
  const isFileOnly = activeTab.layout === 'file-only'
  const isTerminalOnly = activeTab.layout === 'terminal-only'
  const [isFilePanelCollapsed, setIsFilePanelCollapsed] = useState(false)
  const { workspaceRef, width, maxWidth, isDragging, startResize, resizeWithKeyboard } = useFileSidebar(
    activeTab.profileId,
    rememberFilePanelRatio,
    isActive
  )
  const isFilePanelEffectivelyCollapsed = (isFilePanelCollapsed || isWorkspaceFocusMode) && !isFileOnly
  const handleToggleFilePanelCollapsed = () => setIsFilePanelCollapsed((current) => !current)

  const reconnectMode = terminalActiveSession.reconnectMode ?? 'none'
  const reconnectOnEnter =
    reconnectMode === 'enter' || reconnectMode === 'auto'
      ? async () => {
          await window.fileterm?.reconnectTab(terminalActiveTab.id)
        }
      : undefined
  const canSplitTerminal = terminalActiveTab.sessionType === 'ssh'

  const useFileHost = Boolean(fileHost && !isFileOnly && !isTerminalOnly)
  const filePanel = (
    <div className="session-bottom-panel" inert={isFilePanelEffectivelyCollapsed}>
      {isActive ? (
        <FileManager
          stacked={!isFileOnly}
          sidebar={useFileHost}
          activeSession={activeSession}
          activeTab={activeTab}
          activeView={activeView}
          onActiveViewChange={onActiveViewChange}
          filePaneMode={filePaneMode}
          onSetProfileFilePaneMode={onSetProfileFilePaneMode}
          commandPaneWidth={commandPaneWidth}
          onCommandPaneWidthChange={onCommandPaneWidthChange}
          sendTargets={sendTargets}
          commandFolders={commandFolders}
          commandTemplates={commandTemplates}
          isBusy={isBusy}
          localItems={localItems}
          localPath={localPath}
          localPanePath={localPanePath}
          isLocalNetworkShare={isLocalNetworkShare}
          isLocalDirectoryLoading={isLocalDirectoryLoading}
          isWorkspaceRefreshing={isWorkspaceRefreshing}
          isWorkspaceSwitching={isWorkspaceSwitching}
          canPasteToLocal={canPasteToLocal}
          canPasteToRemote={canPasteToRemote}
          clipboardStatusText={clipboardStatusText}
          localCutPaths={localCutPaths}
          remoteCutPaths={remoteCutPaths}
          onCopyItems={onCopyItems}
          onCutItems={onCutItems}
          onClearCutState={onClearCutState}
          onExecuteCommand={onExecuteCommand}
          onSendTerminalCommand={onSendTerminalCommand}
          onSaveTemporaryCommand={onSaveTemporaryCommand}
          onUpdateCommand={onUpdateCommand}
          onOpenCommandManager={onOpenCommandManager}
          onOpenFileTransfers={onOpenFileTransfers}
          onOpenLocalItem={onOpenLocalItem}
          onOpenLocalPath={onOpenLocalPath}
          onBackToLocalComputer={onBackToLocalComputer}
          onOpenRemoteItem={onOpenRemoteItem}
          onOpenRemotePath={onOpenRemotePath}
          onPasteIntoPane={onPasteIntoPane}
          onRequestChangePermissions={onRequestChangePermissions}
          onRequestDelete={onRequestDelete}
          onRequestNewFile={onRequestNewFile}
          onRequestNewFolder={onRequestNewFolder}
          onRequestQuickDelete={onRequestQuickDelete}
          onRequestRename={onRequestRename}
          onToggleFollowShellCwd={onToggleFollowShellCwd}
          onToggleRemoteFileAccessMode={onToggleRemoteFileAccessMode}
          remoteFileAccessMode={remoteFileAccessMode}
          isRemoteDirectoryLoading={isRemoteDirectoryLoading}
          onRefresh={onRefresh}
          onUploadFiles={onUploadFiles}
          onChooseUploadFiles={onChooseUploadFiles}
          onDownloadFiles={onDownloadFiles}
          onDownloadLocalNetworkFiles={onDownloadLocalNetworkFiles}
          onDropUpload={onDropUpload}
        />
      ) : null}
    </div>
  )

  return (
    <section
      className={`session-workspace has-file-sidebar ${useFileHost ? 'has-external-file-panel' : ''} ${isFileOnly ? 'file-only' : ''} ${isTerminalOnly ? 'terminal-only' : ''} ${isFilePanelEffectivelyCollapsed ? 'file-panel-collapsed' : ''} ${isDragging ? 'is-file-panel-dragging' : ''}`}
      ref={workspaceRef}
      style={{ '--file-sidebar-width': `${isFilePanelEffectivelyCollapsed ? 0 : width}px` } as CSSProperties}
    >
      {!isTerminalOnly
        ? useFileHost && fileHost
          ? isActive
            ? createPortal(filePanel, fileHost)
            : null
          : filePanel
        : null}
      {!useFileHost && !isFileOnly && !isTerminalOnly && !isFilePanelEffectivelyCollapsed ? (
        <div
          className="session-split-resizer"
          onPointerDown={startResize}
          onKeyDown={resizeWithKeyboard}
          aria-label={t.resizeFilePanel}
          aria-orientation="vertical"
          aria-valuemin={MIN_FILE_SIDEBAR_WIDTH}
          aria-valuemax={maxWidth}
          aria-valuenow={Math.round(width)}
          tabIndex={0}
          role="separator"
        />
      ) : null}
      {!isFileOnly ? (
        <div className={`terminal-area has-terminal-dock ${splitRootTab?.paneRoot ? 'is-terminal-split' : ''}`}>
          {splitRootTab?.paneRoot ? (
            <SplitPaneLayout
              rootTab={splitRootTab}
              sessions={splitPaneSessions}
              isWorkspaceActive={isActive}
              activePaneTabId={activePaneTabId}
              onClosePane={onClosePane}
              onCloseTab={onCloseTab}
              onSplitPane={onSplitPane}
              onActivatePane={onActivatePane}
              onResizeEnd={onSetPaneWeights}
            />
          ) : (
            <TerminalView
              // Keep one xterm parser/write queue per session. Reusing the
              // same instance across tabs makes a fast TUI's pending writes
              // race with transcript replay and can leave a blank canvas.
              key={terminalActiveTab.id}
              profileId={terminalActiveTab.profileId}
              tabId={terminalActiveTab.id}
              bootText={terminalActiveSession.terminalTranscript ?? ''}
              sessionType={terminalActiveTab.sessionType}
              isActive={isActive}
              connected={terminalActiveSession.connected === true}
              connecting={terminalActiveTab.status === 'connecting'}
              onReconnect={reconnectOnEnter}
              onSplitPane={canSplitTerminal ? (direction) => onSplitPane(terminalActiveTab.id, direction) : undefined}
              onCloseTab={onCloseTab}
            />
          )}
          {isActive ? (
            <TerminalDock
              activeTab={terminalActiveTab}
              connected={terminalActiveSession.connected === true}
              selectedTabIds={terminalDockSelectedTabIds}
              sendScope={terminalDockSendScope}
              sendTargets={sendTargets}
              onSelectedTabIdsChange={onTerminalDockSelectedTabIdsChange}
              onSendCommand={onSendTerminalCommand}
              onSendScopeChange={onTerminalDockSendScopeChange}
              onReconnect={reconnectOnEnter}
            />
          ) : null}
          {!useFileHost && !isFileOnly && !isTerminalOnly && !isWorkspaceFocusMode ? (
            <button
              aria-label={isFilePanelCollapsed ? t.terminalDockShowFilePanel : t.terminalDockHideFilePanel}
              aria-pressed={isFilePanelCollapsed}
              className={`file-panel-drawer-toggle ${isFilePanelCollapsed ? 'is-collapsed' : ''}`}
              title={isFilePanelCollapsed ? t.terminalDockShowFilePanel : t.terminalDockHideFilePanel}
              type="button"
              onClick={handleToggleFilePanelCollapsed}
            >
              <AppIcon name="chevron-right" size={15} />
            </button>
          ) : null}
        </div>
      ) : null}
    </section>
  )
}
