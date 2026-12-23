// 本项目由 fileterm 二开而来。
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
  const broadcast = useBroadcastInput()
  const focusLabel = focused ? t.exitWorkspaceFocusMode : t.enterWorkspaceFocusMode
  return (
    <div className="workspace-global-tools">
      <label className="broadcast-input-toggle">
        <input type="checkbox" checked={broadcast.enabled} onChange={broadcast.toggleEnabled} aria-label="广播输入" />
        <span>广播输入</span>
      </label>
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
