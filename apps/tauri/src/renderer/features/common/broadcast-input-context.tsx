// 本项目由 fileterm 二开而来。
import { createContext, use, useCallback, useMemo, useRef, useState, type PropsWithChildren } from 'react'
import type { FileTermDesktopApi } from '@fileterm/core'
import type { SessionSendTarget } from './session-send-targets'

type BroadcastInputContextValue = {
  enabled: boolean
  toggleEnabled(): void
  isSessionEnabled(tabId: string): boolean
  toggleSession(tabId: string): void
  broadcast(tabId: string, data: string): void
}

const BroadcastInputContext = createContext<BroadcastInputContextValue>({
  enabled: false,
  toggleEnabled: () => undefined,
  isSessionEnabled: () => true,
  toggleSession: () => undefined,
  broadcast: () => undefined
})

export function BroadcastInputProvider({
  desktopApi,
  targets,
  children
}: PropsWithChildren<{ desktopApi?: FileTermDesktopApi; targets: SessionSendTarget[] }>) {
  const [enabled, setEnabled] = useState(false)
  const [sessionOverrides, setSessionOverrides] = useState<Record<string, boolean>>({})
  const writeQueuesRef = useRef(new Map<string, Promise<void>>())
  const toggleEnabled = useCallback(() => setEnabled((current) => !current), [])
  const isSessionEnabled = useCallback((tabId: string) => sessionOverrides[tabId] !== false, [sessionOverrides])
  const toggleSession = useCallback(
    (tabId: string) => setSessionOverrides((current) => ({ ...current, [tabId]: current[tabId] === false })),
    []
  )
  const broadcast = useCallback(
    (sourceTabId: string, data: string) => {
      if (!enabled || !data || !desktopApi || !isSessionEnabled(sourceTabId)) return
      targets
        .filter((target) => target.tabId !== sourceTabId && isSessionEnabled(target.tabId))
        .forEach((target) => {
          const previous = writeQueuesRef.current.get(target.tabId) ?? Promise.resolve()
          const next = previous
            .catch(() => undefined)
            .then(() => desktopApi.writeTerminal(target.tabId, data))
            .then(() => undefined)
            .catch(() => undefined)
            .finally(() => {
              if (writeQueuesRef.current.get(target.tabId) === next) {
                writeQueuesRef.current.delete(target.tabId)
              }
            })
          writeQueuesRef.current.set(target.tabId, next)
        })
    },
    [desktopApi, enabled, isSessionEnabled, targets]
  )
  const value = useMemo(
    () => ({ enabled, toggleEnabled, isSessionEnabled, toggleSession, broadcast }),
    [broadcast, enabled, isSessionEnabled, toggleEnabled, toggleSession]
  )
  return <BroadcastInputContext value={value}>{children}</BroadcastInputContext>
}

export function useBroadcastInput() {
  return use(BroadcastInputContext)
}
