// 本项目由 fileterm 二开而来。
import { memo } from 'react'
import '@xterm/xterm/css/xterm.css'
import '../xterm-adapters/xterm-compat.css'
import { VerticalScrollbar } from '../features/common/vertical-scrollbar'
import { SerialToolbar } from '../features/serial/serial-toolbar'
import { TerminalContextMenu } from './terminal-context-menu'
import { TerminalFindBar } from './terminal-find-bar'
import { useTerminalView, type TerminalViewProps } from './use-terminal-view'
import { useBroadcastInput } from '../features/common/broadcast-input-context'
import './terminal-sync-status.css'

export const TerminalView = memo(function TerminalView(props: TerminalViewProps) {
  const {
    profileId,
    tabId,
    sessionType,
    connected = false,
    onActivate,
    onSplitPane,
    onClosePane,
    canClosePane = false
  } = props
  const broadcast = useBroadcastInput()
  const isBroadcastSession = sessionType === 'ssh' && broadcast.enabled
  const sessionSyncEnabled = broadcast.isSessionEnabled(tabId)
  const terminalProps = {
    ...props,
    onBroadcastInput: sessionType === 'ssh' ? (data: string) => broadcast.broadcast(tabId, data) : undefined
  }
  const {
    hostRef,
    terminalScrollController,
    findInputRef,
    hasSelection,
    contextMenu,
    findOpen,
    findQuery,
    findMiss,
    findMatchCount,
    activeFindIndex,
    findCaseSensitive,
    findRegex,
    shortcuts,
    setContextMenu,
    setFindQuery,
    setFindMiss,
    setActiveFindIndex,
    setFindCaseSensitive,
    setFindRegex,
    closeFind,
    searchTerminal,
    runCopy,
    runPaste,
    runPasteSelection,
    runFind,
    runSaveSessionLog,
    runClear,
    runSplitPane,
    runClosePane
  } = useTerminalView(terminalProps)

  return (
    <div
      className={`terminal-view ${sessionType === 'serial' ? 'terminal-view--serial' : ''}`}
      onFocusCapture={onActivate}
      onMouseDown={onActivate}
    >
      {isBroadcastSession ? (
        <div className={`sync-status-banner ${sessionSyncEnabled ? 'is-on' : 'is-off'}`} role="status">
          <span>{sessionSyncEnabled ? '● SYNC ON' : '○ SYNC OFF'}</span>
          <button type="button" onClick={() => broadcast.toggleSession(tabId)}>
            {sessionSyncEnabled ? 'Off' : 'ON'}
          </button>
        </div>
      ) : null}
      {sessionType === 'serial' ? <SerialToolbar connected={connected} profileId={profileId} tabId={tabId} /> : null}
      <div className="terminal-host">
        <div className="terminal-inner" ref={hostRef} />
      </div>
      <VerticalScrollbar scrollController={terminalScrollController} />
      {findOpen ? (
        <TerminalFindBar
          findInputRef={findInputRef}
          findQuery={findQuery}
          setFindQuery={setFindQuery}
          setFindMiss={setFindMiss}
          setActiveFindIndex={setActiveFindIndex}
          findMiss={findMiss}
          findMatchCount={findMatchCount}
          activeFindIndex={activeFindIndex}
          findCaseSensitive={findCaseSensitive}
          setFindCaseSensitive={setFindCaseSensitive}
          findRegex={findRegex}
          setFindRegex={setFindRegex}
          closeFind={closeFind}
          searchTerminal={searchTerminal}
        />
      ) : null}
      {contextMenu ? (
        <TerminalContextMenu
          position={contextMenu}
          selectedText={contextMenu.selectedText ?? ''}
          hasSelection={hasSelection}
          shortcuts={shortcuts}
          hasSplitPane={Boolean(onSplitPane)}
          hasCloseablePane={Boolean(onClosePane && canClosePane)}
          setContextMenu={setContextMenu}
          runCopy={runCopy}
          runPaste={runPaste}
          runPasteSelection={runPasteSelection}
          runFind={runFind}
          runSaveSessionLog={runSaveSessionLog}
          runClear={runClear}
          runSplitPane={runSplitPane}
          runClosePane={runClosePane}
        />
      ) : null}
    </div>
  )
})
