// 本项目由 fileterm 二开而来
import { DropdownSelect } from '../../../common/dropdown-select'
import { FeedbackText } from '../../../common/feedback-text'
import { t } from '../../../../i18n'
import { useWorkflowPreferences } from './use-workflow-preferences'

export function CloseBehaviorSettings() {
  const { preferences, error, busy, save } = useWorkflowPreferences()
  return (
    <section className="settings-section">
      <h3>{t.closeBehaviorTitle}</h3>
      <p className="settings-tools-hint">{t.closeBehaviorHint}</p>
      <DropdownSelect
        ariaLabel={t.closeBehaviorTitle}
        disabled={busy || !preferences}
        value={preferences?.closeBehavior ?? 'ask'}
        options={[
          { value: 'ask', label: t.closeBehaviorAsk },
          { value: 'hide', label: t.closeConfirmHide },
          { value: 'quit', label: t.closeConfirmQuit }
        ]}
        onChange={(value) => void save({ closeBehavior: value as 'ask' | 'hide' | 'quit' })}
      />
      {error ? <FeedbackText tone="error" message={error} /> : null}
    </section>
  )
}
