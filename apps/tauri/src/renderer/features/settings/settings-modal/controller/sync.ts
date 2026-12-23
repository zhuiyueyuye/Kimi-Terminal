// 本项目由 fileterm 二开而来。
import { useEffect } from 'react'
import { waitForMinimumBusyDuration } from '../../../common/operation-timing'
import type { SettingsModalState } from './state'

type SyncOperation = Exclude<SettingsModalState['syncOperation'], 'load' | null>
export function useSyncSettingsController({ state }: { state: SettingsModalState }) {
  const {
    activeTab,
    desktopApi,
    syncConfig,
    setSyncConfig,
    gistToken,
    setGistToken,
    syncFeedback,
    setSyncFeedback,
    syncOperation,
    setSyncOperation,
    syncOperationRef,
    backupDownloadMode,
    setBackupDownloadMode
  } = state
  useEffect(() => {
    if (activeTab !== 'sync' || !desktopApi || syncOperationRef.current) return
    syncOperationRef.current = 'load'
    setSyncOperation('load')
    setSyncFeedback(null)
    void desktopApi
      .getGistSyncConfig()
      .then((config) => {
        setSyncConfig(config)
      })
      .catch((error: unknown) => {
        setSyncFeedback({ kind: 'error', message: String(error) })
      })
      .finally(() => {
        syncOperationRef.current = null
        setSyncOperation(null)
      })
  }, [activeTab, desktopApi])
  const runSyncOperation = async (operation: SyncOperation, action: () => Promise<void>) => {
    if (syncOperationRef.current) return
    const started = performance.now()
    syncOperationRef.current = operation
    setSyncOperation(operation)
    setSyncFeedback(null)
    try {
      await action()
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error)
      setSyncFeedback({ kind: 'error', message })
    } finally {
      await waitForMinimumBusyDuration(started)
      syncOperationRef.current = null
      setSyncOperation(null)
    }
  }
  return {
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
  }
}
