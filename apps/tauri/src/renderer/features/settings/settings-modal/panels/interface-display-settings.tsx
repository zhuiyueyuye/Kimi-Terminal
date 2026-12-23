// 本项目由 fileterm 二开而来
import { useEffect, useRef, useState } from 'react'
import { getTerminalFontWeight, setTerminalFontWeight } from '../../../../app/font-metrics'
import type { TerminalFontWeight, FileTermDesktopApi, TerminalRenderer } from '@fileterm/core'
import { MAX_UI_ZOOM_PERCENT, MIN_UI_ZOOM_PERCENT, UI_ZOOM_PERCENT_STEP } from '@fileterm/core'
import { DropdownSelect } from '../../../common/dropdown-select'
import { SelectionControl } from '../../../common/selection-control'
import { type LocaleMessages } from '../../../../i18n'
import { supportsTerminalRenderer } from '../../../../app/terminal-renderer-preference'
import { useSettingsModalContext } from '../context'

type InterfaceDisplaySettingsContext = {
  t: LocaleMessages
  desktopApi: FileTermDesktopApi | undefined
  filePanelRememberRatio: boolean
  isSavingFilePanelPreference: boolean
  filePanelPreferenceError: string | null
  setFilePanelRememberRatioPreference(nextValue: boolean): void
  showMacosMenuBarIcon: boolean
  isSavingMacosMenuBarIcon: boolean
  macosMenuBarIconPreferenceError: string | null
  setMacosMenuBarIconPreference(nextValue: boolean): void
  uiZoomLocked: boolean
  isSavingUiZoomPreference: boolean
  uiZoomPreferenceError: string | null
  setUiZoomLockPreference(nextValue: boolean): void
  uiZoomPercent: number
  isSavingUiZoomPercent: boolean
  uiZoomPercentError: string | null
  setUiZoomPercentPreference(nextValue: number): void
}

type TerminalDisplaySettingsContext = {
  t: LocaleMessages
  desktopApi: FileTermDesktopApi | undefined
  terminalRenderer: TerminalRenderer
  isSavingTerminalRendererPreference: boolean
  terminalRendererPreferenceError: string | null
  saveTerminalRendererPreference(nextValue: TerminalRenderer): void
  terminalZoomLocked: boolean
  isSavingTerminalZoomPreference: boolean
  terminalZoomPreferenceError: string | null
  setTerminalZoomLockPreference(nextValue: boolean): void
}

/** Renderer selection applies to local and remote terminal surfaces. */
export function TerminalDisplaySettingsSection() {
  const {
    t,
    desktopApi,
    terminalRenderer,
    isSavingTerminalRendererPreference,
    terminalRendererPreferenceError,
    saveTerminalRendererPreference,
    terminalZoomLocked,
    isSavingTerminalZoomPreference,
    terminalZoomPreferenceError,
    setTerminalZoomLockPreference
  } = useSettingsModalContext<TerminalDisplaySettingsContext>()
  const showRendererPreference = supportsTerminalRenderer(desktopApi?.platform)
  const [weight, setWeight] = useState(getTerminalFontWeight)
  const [savingWeight, setSavingWeight] = useState(false)
  const [weightError, setWeightError] = useState(false)
  const savingWeightRef = useRef(false)
  useEffect(
    () => desktopApi?.onUiPreferencesChanged((preferences) => setWeight(preferences.terminalFontWeight)),
    [desktopApi]
  )
  const saveWeight = async (nextWeight: TerminalFontWeight) => {
    if (!desktopApi || savingWeightRef.current) return
    savingWeightRef.current = true
    setSavingWeight(true)
    setWeightError(false)
    try {
      const preferences = await desktopApi.setUiPreferences({ terminalFontWeight: nextWeight })
      setWeight(preferences.terminalFontWeight)
      setTerminalFontWeight(preferences.terminalFontWeight)
    } catch {
      setWeightError(true)
    } finally {
      savingWeightRef.current = false
      setSavingWeight(false)
    }
  }

  return (
    <section className="settings-section">
      <h3>{t.terminalDisplaySettings}</h3>
      <div className="theme-config-control" aria-busy={savingWeight}>
        <span className="theme-config-label">{t.terminalFontWeight}</span>
        <DropdownSelect
          ariaLabel={t.terminalFontWeight}
          className="theme-config-select"
          disabled={!desktopApi || savingWeight}
          value={String(weight)}
          onChange={(value) => void saveWeight(Number(value) as TerminalFontWeight)}
          options={[
            { value: '400', label: t.terminalFontWeightNormal },
            { value: '500', label: t.terminalFontWeightMedium },
            { value: '600', label: t.terminalFontWeightSemibold }
          ]}
        />
      </div>
      <p className="settings-tools-hint">{t.terminalFontWeightHint}</p>
      {weightError ? (
        <p className="modal-error" role="alert">
          {t.terminalFontWeightSaveFailed}
        </p>
      ) : null}
      {showRendererPreference ? (
        <>
          <p className="settings-tools-hint">{t.terminalDisplaySettingsHint}</p>
          <div
            aria-busy={isSavingTerminalRendererPreference}
            className="theme-config-control"
            inert={isSavingTerminalRendererPreference}
          >
            <span className="theme-config-label">{t.terminalRenderer}</span>
            <DropdownSelect
              ariaLabel={t.terminalRenderer}
              className="theme-config-select"
              disabled={isSavingTerminalRendererPreference}
              onChange={(value) => saveTerminalRendererPreference(value as TerminalRenderer)}
              options={[
                { value: 'dom', label: 'DOM' },
                { value: 'webgl', label: 'WebGL' }
              ]}
              value={terminalRenderer}
            />
          </div>
          <p className="settings-tools-hint">{t.terminalRendererHint}</p>
          {terminalRendererPreferenceError ? <p className="modal-error">{terminalRendererPreferenceError}</p> : null}
        </>
      ) : null}
      <div
        aria-busy={isSavingTerminalZoomPreference}
        className="overview-preference-list"
        inert={isSavingTerminalZoomPreference}
      >
        <label className="overview-preference-row">
          <span className="overview-preference-copy">
            <strong>{t.lockTerminalZoom}</strong>
            <p>{t.lockTerminalZoomHint}</p>
          </span>
          <span className="command-toggle overview-preference-toggle">
            <SelectionControl
              checked={terminalZoomLocked}
              disabled={!desktopApi}
              onChange={(event) => setTerminalZoomLockPreference(event.target.checked)}
              type="checkbox"
            />
          </span>
        </label>
      </div>
      {terminalZoomPreferenceError ? <p className="modal-error">{terminalZoomPreferenceError}</p> : null}
    </section>
  )
}

/** Terminal display, interface zoom, app icon and window startup sections. */
export function InterfaceDisplaySettingsSections() {
  const {
    t,
    desktopApi,
    filePanelRememberRatio,
    isSavingFilePanelPreference,
    filePanelPreferenceError,
    setFilePanelRememberRatioPreference,
    showMacosMenuBarIcon,
    isSavingMacosMenuBarIcon,
    macosMenuBarIconPreferenceError,
    setMacosMenuBarIconPreference,
    uiZoomLocked,
    isSavingUiZoomPreference,
    uiZoomPreferenceError,
    setUiZoomLockPreference,
    uiZoomPercent,
    isSavingUiZoomPercent,
    uiZoomPercentError,
    setUiZoomPercentPreference
  } = useSettingsModalContext<InterfaceDisplaySettingsContext>()

  return (
    <>
      <section className="settings-section">
        <h3>{t.displayAndFilePanelSettings}</h3>
        <p className="settings-tools-hint">{t.displayAndFilePanelSettingsHint}</p>
        <div aria-busy={isSavingUiZoomPercent} className="theme-config-control" inert={isSavingUiZoomPercent}>
          <span className="theme-config-label">{t.uiZoomPercent}</span>
          <DropdownSelect
            ariaLabel={t.uiZoomPercent}
            className="theme-config-select"
            disabled={!desktopApi}
            onChange={(value) => setUiZoomPercentPreference(Number(value))}
            options={Array.from(
              { length: (MAX_UI_ZOOM_PERCENT - MIN_UI_ZOOM_PERCENT) / UI_ZOOM_PERCENT_STEP + 1 },
              (_, index) => {
                const percent = MIN_UI_ZOOM_PERCENT + index * UI_ZOOM_PERCENT_STEP
                return { value: String(percent), label: `${percent}%` }
              }
            )}
            value={String(uiZoomPercent)}
          />
        </div>
        {uiZoomPercentError ? <p className="modal-error">{uiZoomPercentError}</p> : null}
        <div className="overview-preference-list">
          <label
            aria-busy={isSavingUiZoomPreference}
            className="overview-preference-row"
            inert={isSavingUiZoomPreference}
          >
            <span className="overview-preference-copy">
              <strong>{t.lockUiZoom}</strong>
              <p>{t.lockUiZoomHint}</p>
            </span>
            <span className="command-toggle overview-preference-toggle">
              <SelectionControl
                checked={uiZoomLocked}
                disabled={!desktopApi}
                onChange={(event) => setUiZoomLockPreference(event.target.checked)}
                type="checkbox"
              />
            </span>
          </label>
          <label
            aria-busy={isSavingFilePanelPreference}
            className="overview-preference-row"
            inert={isSavingFilePanelPreference}
          >
            <span className="overview-preference-copy">
              <strong>{t.rememberFilePanelRatio}</strong>
              <p>{t.rememberFilePanelRatioHint}</p>
            </span>
            <span className="command-toggle overview-preference-toggle">
              <SelectionControl
                checked={filePanelRememberRatio}
                disabled={!desktopApi}
                onChange={(event) => setFilePanelRememberRatioPreference(event.target.checked)}
                type="checkbox"
              />
            </span>
          </label>
        </div>
        {uiZoomPreferenceError ? <p className="modal-error">{uiZoomPreferenceError}</p> : null}
        {filePanelPreferenceError ? <p className="modal-error">{filePanelPreferenceError}</p> : null}
      </section>

      {desktopApi?.platform === 'darwin' ? (
        <section className="settings-section">
          <h3>{t.showMacosMenuBarIcon}</h3>
          <div className="overview-preference-list">
            <label
              aria-busy={isSavingMacosMenuBarIcon}
              className="overview-preference-row"
              inert={isSavingMacosMenuBarIcon}
            >
              <span className="overview-preference-copy">
                <strong>{t.showMacosMenuBarIcon}</strong>
                <p>{t.showMacosMenuBarIconHint}</p>
              </span>
              <span className="command-toggle overview-preference-toggle">
                <SelectionControl
                  checked={showMacosMenuBarIcon}
                  disabled={!desktopApi}
                  onChange={(event) => setMacosMenuBarIconPreference(event.target.checked)}
                  type="checkbox"
                />
              </span>
            </label>
          </div>
          {macosMenuBarIconPreferenceError ? <p className="modal-error">{macosMenuBarIconPreferenceError}</p> : null}
        </section>
      ) : null}
    </>
  )
}
