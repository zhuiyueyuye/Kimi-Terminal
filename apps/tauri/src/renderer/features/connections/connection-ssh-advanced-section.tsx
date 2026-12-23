// 本项目由 fileterm 二开而来
import type { CreateProfileInput, ResourceMonitoringMetric, SshConnectionDefaults } from '@fileterm/core'
import { t } from '../../i18n'
import { SelectionControl } from '../common/selection-control'
import {
  effectiveConnectionSetting,
  type ConnectionFormSetter,
  type SshConnectionSettingKey
} from './connection-modal-utils'

export function ConnectionSshAdvancedSection({
  connectionDefaults,
  form,
  isNetworkDevice,
  setForm,
  setSshConnectionSetting
}: {
  connectionDefaults: SshConnectionDefaults
  fallbackResourceMonitoringMetrics?: ResourceMonitoringMetric[]
  fallbackResourceMonitoringMetricOrder?: ResourceMonitoringMetric[]
  form: CreateProfileInput
  intervalSettingOptions: Array<{ value: string; label: string }>
  isNetworkDevice: boolean
  isSubmitting: boolean
  setForm: ConnectionFormSetter
  setSshConnectionSetting<K extends SshConnectionSettingKey>(key: K, value: SshConnectionDefaults[K]): void
}) {
  const isPasswordAuth = form.authType === 'password' || form.authType === 'kubernetes'

  return (
    <div className="ssh-form-page">
      <fieldset className="ssh-fieldset">
        <legend>{t.advancedSettings}</legend>
        <div className="advanced-toggle-list">
          {isPasswordAuth ? (
            <div className="advanced-toggle-row">
              <label className="ssh-checkbox advanced-toggle-label">
                <SelectionControl
                  checked={effectiveConnectionSetting(form, connectionDefaults, 'useEmptyPassword')}
                  type="checkbox"
                  onChange={(event) => {
                    const nextValue = event.target.checked
                    setSshConnectionSetting('useEmptyPassword', nextValue)
                    if (nextValue) {
                      setForm((previous) => ({ ...previous, password: '' }))
                    }
                  }}
                />
                <span className="advanced-toggle-name">{t.useEmptyPassword}</span>
              </label>
              <p className="advanced-toggle-hint">{t.useEmptyPasswordHint}</p>
            </div>
          ) : null}
          {!isNetworkDevice ? (
            <>
              <div className="advanced-toggle-row">
                <label className="ssh-checkbox advanced-toggle-label">
                  <SelectionControl
                    checked={effectiveConnectionSetting(form, connectionDefaults, 'enableExecChannel')}
                    type="checkbox"
                    onChange={(event) => setSshConnectionSetting('enableExecChannel', event.target.checked)}
                  />
                  <span className="advanced-toggle-name">{t.enableExecChannel}</span>
                </label>
                <p className="advanced-toggle-hint">{t.enableExecChannelHint}</p>
              </div>
              <div className="advanced-toggle-row">
                <label className="ssh-checkbox advanced-toggle-label">
                  <SelectionControl
                    checked={form.sftpEnabled !== false}
                    type="checkbox"
                    onChange={(event) => setForm((prev) => ({ ...prev, sftpEnabled: event.target.checked }))}
                  />
                  <span className="advanced-toggle-name">{t.sftpEnabled}</span>
                </label>
                <p className="advanced-toggle-hint">{t.sftpEnabledHint}</p>
              </div>
            </>
          ) : (
            <div className="advanced-toggle-row">
              <p className="advanced-toggle-hint">{t.networkDeviceCapabilitiesHint}</p>
            </div>
          )}
          <div className="advanced-toggle-row">
            <label className="ssh-checkbox advanced-toggle-label">
              <SelectionControl
                checked={effectiveConnectionSetting(form, connectionDefaults, 'legacyAlgorithms')}
                type="checkbox"
                onChange={(event) => setSshConnectionSetting('legacyAlgorithms', event.target.checked)}
              />
              <span className="advanced-toggle-name">{t.legacyAlgorithms}</span>
            </label>
            <p className="advanced-toggle-hint">{t.legacyAlgorithmsHint}</p>
          </div>
        </div>
      </fieldset>
    </div>
  )
}
