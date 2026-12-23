import { MaterialIcon } from '../../components/common/material-icon/material-icon'
import { shortcutBinding } from '../../app/keyboard-shortcuts'
import { t } from '../../i18n'
import { useBroadcastInput } from '../common/broadcast-input-context'
import './workspace-tools.css'

export function WorkspaceTools({
  focused,
  onSettings,
  onToggleFocus
}: {
  focused: boolean
  onSettings(): void
  onToggleFocus(): void
}) {
  const focusLabel = focused ? t.exitWorkspaceFocusMode : t.enterWorkspaceFocusMode
  return (
    <div className="workspace-global-tools">
      <BroadcastButton />
      <button type="button" aria-label={t.settings} title={t.settings} onClick={onSettings}>
        <MaterialIcon name="settings" />
      </button>
      <button
        type="button"
        aria-label={focusLabel}
        title={`${focusLabel} (${shortcutBinding('workspaceFocus').replace('Meta', 'Cmd')})`}
        aria-pressed={focused}
        onClick={onToggleFocus}
      >
        <span
          aria-hidden="true"
          className={`workspace-focus-icon window-tool-icon--${focused ? 'close-fullscreen' : 'open-in-full'}`}
        />
      </button>
    </div>
  )
}

export function BroadcastButton() {
  const broadcast = useBroadcastInput()
  return (
    <button
      type="button"
      className="broadcast-input-toggle"
      aria-pressed={broadcast.enabled}
      title={`广播输入 (${shortcutBinding('broadcast')})`}
      onMouseDown={(event) => {
        event.preventDefault()
        event.stopPropagation()
      }}
      onDoubleClick={(event) => {
        event.preventDefault()
        event.stopPropagation()
      }}
      onClick={(event) => {
        event.stopPropagation()
        broadcast.toggleEnabled()
      }}
    >
      广播输入
    </button>
  )
}
