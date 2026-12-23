// 本项目由 fileterm 二开而来。
import { Button } from '../../../../components/common/button/button'
import { useState } from 'react'
import type { Dispatch, SetStateAction } from 'react'
import type { BackupDownloadMode, FileTermDesktopApi, GistSyncConfig } from '@fileterm/core'
import { DropdownSelect } from '../../../common/dropdown-select'
import { FeedbackText } from '../../../common/feedback-text'
import { ConfirmActionDialog } from '../../../common/confirm-action-dialog'
import { StableButtonContent } from '../../../common/stable-button-content'
import { type LocaleMessages } from '../../../../i18n'
import { useSettingsModalContext } from '../context'
import type { SyncFeedback } from '../constants'
import './sync-settings-panel.css'

type Operation = 'save' | 'test' | 'upload' | 'download'
type Context = {
  t: LocaleMessages
  desktopApi?: FileTermDesktopApi
  syncConfig: GistSyncConfig | null
  setSyncConfig: Dispatch<SetStateAction<GistSyncConfig | null>>
  gistToken: string
  setGistToken: Dispatch<SetStateAction<string>>
  syncFeedback: SyncFeedback | null
  setSyncFeedback: Dispatch<SetStateAction<SyncFeedback | null>>
  syncOperation: Operation | 'load' | null
  runSyncOperation(operation: Operation, action: () => Promise<void>): Promise<void>
  backupDownloadMode: BackupDownloadMode
  setBackupDownloadMode: Dispatch<SetStateAction<BackupDownloadMode>>
}

export function SyncSettingsPanel() {
  const {
    t,
    desktopApi,
    syncConfig,
    setSyncConfig,
    gistToken,
    setGistToken,
    syncFeedback,
    setSyncFeedback,
    syncOperation,
    runSyncOperation,
    backupDownloadMode,
    setBackupDownloadMode
  } = useSettingsModalContext<Context>()
  const [confirm, setConfirm] = useState<'upload' | 'download' | null>(null)
  const busy = syncOperation !== null
  const saveConfig = async () => {
    if (!desktopApi || !syncConfig) throw new Error(t.loadingSyncConfig)
    const saved = await desktopApi.saveGistSyncConfig({
      gistId: syncConfig.gistId,
      ...(gistToken ? { token: gistToken } : {})
    })
    setSyncConfig(saved)
    setGistToken('')
  }
  const run = (operation: Operation) =>
    void runSyncOperation(operation, async () => {
      if (!desktopApi) return
      await saveConfig()
      if (operation === 'save') {
        setSyncFeedback({ kind: 'success', message: t.syncConfigSaved })
        return
      }
      const result =
        operation === 'test'
          ? await desktopApi.testGistSync()
          : operation === 'upload'
            ? await desktopApi.uploadGistSync()
            : await desktopApi.downloadGistSync(backupDownloadMode)
      setSyncConfig(result.config)
      setSyncFeedback({ kind: 'success', message: result.message })
    })
  return (
    <div className="settings-panel gist-settings">
      <section className="settings-section">
        <h3>GitHub Gist</h3>
        <p className="gist-hint">{t.gistDescription}</p>
        {syncFeedback ? <FeedbackText message={syncFeedback.message} tone={syncFeedback.kind} /> : null}
        {!syncConfig ? (
          <p>{busy ? t.loadingSyncConfig : t.gistLoadFailed}</p>
        ) : (
          <>
            <fieldset disabled={busy} className="gist-sync-fields">
              <section className="gist-section" aria-labelledby="gist-connection-title">
                <h4 id="gist-connection-title">{t.gistConnectionTitle}</h4>
                <div className="gist-form-grid">
                  <label className="gist-field">
                    <span>GitHub Token</span>
                    <input
                      type="password"
                      aria-label="GitHub Token"
                      autoComplete="new-password"
                      aria-describedby="gist-token-help"
                      value={gistToken}
                      placeholder={syncConfig.hasToken ? t.gistTokenSaved : t.gistTokenPlaceholder}
                      onChange={(event) => setGistToken(event.target.value)}
                    />
                    <span className="gist-hint" id="gist-token-help">
                      {t.gistTokenHint}
                    </span>
                  </label>
                  <label className="gist-field">
                    <span>Gist ID</span>
                    <input
                      aria-label="Gist ID"
                      value={syncConfig.gistId}
                      placeholder={t.gistIdPlaceholder}
                      aria-describedby="gist-id-help"
                      onChange={(event) => setSyncConfig({ ...syncConfig, gistId: event.target.value })}
                    />
                    <span className="gist-hint" id="gist-id-help">
                      {t.gistIdHint}
                    </span>
                  </label>
                </div>
                <div className="gist-actions">
                  <Button type="button" variant="primary" onClick={() => run('save')}>
                    <StableButtonContent busy={syncOperation === 'save'} label={t.save} />
                  </Button>
                  <Button type="button" variant="secondary" onClick={() => run('test')}>
                    <StableButtonContent busy={syncOperation === 'test'} label={t.webdavTestConnection} />
                  </Button>
                  <Button
                    type="button"
                    variant="secondary"
                    disabled={!syncConfig.hasToken}
                    onClick={() =>
                      void runSyncOperation('save', async () => {
                        if (!desktopApi) return
                        setSyncConfig(await desktopApi.saveGistSyncConfig({ gistId: syncConfig.gistId, token: '' }))
                        setGistToken('')
                        setSyncFeedback({ kind: 'success', message: t.gistTokenRemoved })
                      })
                    }
                  >
                    {t.gistForgetToken}
                  </Button>
                </div>
              </section>
              <section className="gist-section" aria-labelledby="gist-manual-title">
                <h4 id="gist-manual-title">{t.manualSyncTitle}</h4>
                <p className="gist-hint">{t.gistSyncScope}</p>
                <div className="gist-operation-row">
                  <div className="gist-operation-copy">
                    <h5>{t.gistUpload}</h5>
                    <p className="gist-hint">{t.gistUploadHint}</p>
                  </div>
                  <Button
                    type="button"
                    variant="primary"
                    disabled={!syncConfig.hasToken}
                    onClick={() => (syncConfig.gistId.trim() ? setConfirm('upload') : run('upload'))}
                  >
                    <StableButtonContent busy={syncOperation === 'upload'} label={t.gistUpload} />
                  </Button>
                </div>
                <div className="gist-operation-row">
                  <div className="gist-operation-copy">
                    <h5>{t.gistDownload}</h5>
                    <p className="gist-hint">{t.gistDownloadHint}</p>
                  </div>
                  <div className="gist-download-actions">
                    <DropdownSelect
                      ariaLabel={t.gistDownloadMode}
                      disabled={busy}
                      value={backupDownloadMode}
                      options={[
                        { value: 'merge-local', label: t.gistMerge },
                        { value: 'overwrite-local', label: t.gistOverwrite }
                      ]}
                      onChange={(value) => setBackupDownloadMode(value as BackupDownloadMode)}
                    />
                    <Button
                      type="button"
                      variant="secondary"
                      disabled={!syncConfig.gistId.trim() || !syncConfig.hasToken}
                      onClick={() => setConfirm('download')}
                    >
                      <StableButtonContent busy={syncOperation === 'download'} label={t.gistDownload} />
                    </Button>
                  </div>
                </div>
              </section>
            </fieldset>
            {syncConfig.lastSyncedAt ? (
              <p className="gist-hint">
                {t.lastSync.replace('{time}', new Date(syncConfig.lastSyncedAt).toLocaleString())}
              </p>
            ) : null}
          </>
        )}
      </section>
      {confirm ? (
        <ConfirmActionDialog
          title={confirm === 'upload' ? t.gistUpload : t.gistDownload}
          description={confirm === 'upload' ? t.gistUploadConfirm : t.gistDownloadConfirm}
          confirmLabel={t.confirm}
          onClose={() => setConfirm(null)}
          onConfirm={() => {
            const operation = confirm
            setConfirm(null)
            run(operation)
          }}
        />
      ) : null}
    </div>
  )
}
