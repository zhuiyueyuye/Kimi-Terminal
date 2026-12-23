import { createContext, use, useCallback, useEffect, useMemo, useRef, useState, type PropsWithChildren } from 'react'
import type { KimiTerminalDesktopApi } from '@kimiterminal/core'
import { broadcastShortcutHandler } from '../../app/keyboard-shortcuts'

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
}: PropsWithChildren<{ desktopApi?: KimiTerminalDesktopApi; targets: string[] }>) {
  const [enabled, setEnabled] = useState(false)
  const [sessionOverrides, setSessionOverrides] = useState<Record<string, boolean>>({})
  const writeQueuesRef = useRef(new Map<string, Promise<void>>())
  const toggleEnabled = useCallback(() => {
    setSessionOverrides({})
    setEnabled((current) => !current)
  }, [])
  useEffect(() => {
    const { keydown: handler, reset } = broadcastShortcutHandler(toggleEnabled)
    const release = (event: KeyboardEvent) => {
      if (event.key === 'Alt') reset()
    }
    window.addEventListener('keydown', handler, true)
    window.addEventListener('keyup', release, true)
    window.addEventListener('blur', reset)
    return () => {
      window.removeEventListener('keydown', handler, true)
      window.removeEventListener('keyup', release, true)
      window.removeEventListener('blur', reset)
    }
  }, [toggleEnabled])
  const isSessionEnabled = useCallback((tabId: string) => sessionOverrides[tabId] !== false, [sessionOverrides])
  const toggleSession = useCallback(
    (tabId: string) => setSessionOverrides((current) => ({ ...current, [tabId]: current[tabId] === false })),
    []
  )
  const broadcast = useCallback(
    (sourceTabId: string, data: string) => {
      if (!enabled || !data || !desktopApi || !isSessionEnabled(sourceTabId)) return
      targets
        .filter((target) => target !== sourceTabId && isSessionEnabled(target))
        .forEach((target) => {
          const previous = writeQueuesRef.current.get(target) ?? Promise.resolve()
          const next = previous
            .catch(() => undefined)
            .then(() => desktopApi.writeTerminal(target, data))
            .then(() => undefined)
            .catch(() => undefined)
            .finally(() => {
              if (writeQueuesRef.current.get(target) === next) {
                writeQueuesRef.current.delete(target)
              }
            })
          writeQueuesRef.current.set(target, next)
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
