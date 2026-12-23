// 本项目由 fileterm 二开而来
import { useState } from 'react'
import {
  SHORTCUTS,
  FIXED_SHORTCUTS,
  eventShortcut,
  shortcutBinding,
  shortcutConflict
} from '../../../../app/keyboard-shortcuts'
import { getLocale, t } from '../../../../i18n'
import { FeedbackText } from '../../../common/feedback-text'
import { useWorkflowPreferences } from './use-workflow-preferences'
import './shortcuts-settings-panel.css'

export function ShortcutsSettingsPanel() {
  const { preferences, error, busy, save } = useWorkflowPreferences()
  const [recording, setRecording] = useState<string | null>(null)
  const [validation, setValidation] = useState('')
  const isMac = window.fileterm?.platform === 'darwin'
  const isEnglish = getLocale() === 'enUS'
  const overrides = preferences?.keyboardShortcuts ?? {}
  return (
    <div className="settings-panel">
      <section className="settings-section">
        <h3>{t.keyboardShortcuts}</h3>
        <p className="settings-tools-hint">{t.keyboardShortcutsHint}</p>
        {error || validation ? <FeedbackText tone="error" message={error || validation} /> : null}
        <div className="shortcut-settings-list">
          {SHORTCUTS.map((item) => (
            <div className="shortcut-settings-row" key={item.id}>
              <span>{isEnglish ? item.en : item.zh}</span>
              <button
                type="button"
                className="flat-button compact"
                data-shortcut-recorder="true"
                disabled={isMac || busy || !preferences}
                aria-label={`${isEnglish ? item.en : item.zh}: ${t.shortcutRecord}`}
                onClick={() => {
                  setRecording(item.id)
                  setValidation('')
                }}
                onBlur={() => setRecording(null)}
                onKeyDown={(event) => {
                  if (recording !== item.id) return
                  event.preventDefault()
                  event.stopPropagation()
                  if (event.key === 'Escape') {
                    setRecording(null)
                    return
                  }
                  if (event.nativeEvent.isComposing || event.nativeEvent.getModifierState('AltGraph')) return
                  const value = eventShortcut(event)
                  if (!value) return
                  const conflict = shortcutConflict(item.id, value, overrides)
                  if (conflict) {
                    setValidation(conflict === 'reserved' ? t.shortcutReserved : t.shortcutDuplicate)
                    return
                  }
                  setRecording(null)
                  setValidation('')
                  void save({ keyboardShortcuts: { ...overrides, [item.id]: value } })
                }}
              >
                {recording === item.id ? t.shortcutPressKeys : shortcutBinding(item.id, isMac, overrides)}
              </button>
              <button
                type="button"
                className="flat-button compact"
                disabled={isMac || busy || !overrides[item.id]}
                aria-label={`${isEnglish ? item.en : item.zh}: ${t.shortcutReset}`}
                onClick={() => {
                  const next = { ...overrides }
                  delete next[item.id]
                  if (shortcutConflict(item.id, item.windows, next)) {
                    setValidation(t.shortcutDuplicate)
                    return
                  }
                  setValidation('')
                  void save({ keyboardShortcuts: next })
                }}
              >
                {t.shortcutReset}
              </button>
            </div>
          ))}
        </div>
        <button
          type="button"
          className="flat-button compact"
          disabled={busy || !preferences || isMac}
          onClick={() => {
            setValidation('')
            void save({ keyboardShortcuts: {} })
          }}
        >
          {t.shortcutResetAll}
        </button>
      </section>
      <section className="settings-section">
        <h3>{t.shortcutFixed}</h3>
        <p className="settings-tools-hint">{t.shortcutFixedHint}</p>
        {FIXED_SHORTCUTS.map((item) => (
          <div className="shortcut-settings-row shortcut-settings-row--fixed" key={item.en}>
            <span>{isEnglish ? item.en : item.zh}</span>
            <kbd>{isMac ? item.mac : item.windows}</kbd>
          </div>
        ))}
      </section>
    </div>
  )
}
