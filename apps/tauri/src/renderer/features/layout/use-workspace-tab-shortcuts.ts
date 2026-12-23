// 本项目由 fileterm 二开而来
import { matchesShortcut } from '../../app/keyboard-shortcuts'
import { useEffect } from 'react'
import type { OrderedTabEntry } from './tab-bar'

function targetTabIndex(event: KeyboardEvent, isMac: boolean, activeIndex: number, count: number): number | null {
  const { key, ctrlKey, metaKey, altKey, shiftKey } = event
  let direction = matchesShortcut(event, 'nextTab', isMac) ? 1 : matchesShortcut(event, 'previousTab', isMac) ? -1 : 0
  if (ctrlKey && !metaKey && !altKey) {
    if (!isMac && !shiftKey && key === 'PageDown') direction = 1
    else if (!isMac && !shiftKey && key === 'PageUp') direction = -1
  }
  if (isMac && metaKey && altKey && !ctrlKey && !shiftKey) {
    if (key === 'ArrowRight') direction = 1
    else if (key === 'ArrowLeft') direction = -1
  }
  if (direction) {
    return activeIndex < 0 ? (direction > 0 ? 0 : count - 1) : (activeIndex + direction + count) % count
  }

  for (let number = 1; number <= 9; number++) {
    if (matchesShortcut(event, `tab${number}`, isMac)) return number === 9 ? count - 1 : number - 1
  }
  return null
}

export function useWorkspaceTabShortcuts({
  tabs,
  activeKey,
  onActivateHome,
  onActivateSession,
  onNewTab,
  onCloseTab,
  onSettings,
  onToggleWorkspaceFocus
}: {
  tabs: readonly OrderedTabEntry[]
  activeKey: string | null
  onActivateHome(id: string): void
  onActivateSession(id: string): void
  onNewTab?(): void
  onCloseTab?(): void
  onSettings?(): void
  onToggleWorkspaceFocus?(): void
}) {
  useEffect(() => {
    if (!tabs.length) return
    const isMac = window.fileterm?.platform === 'darwin'
    let activeIndex = tabs.findIndex((entry) => entry.key === activeKey)
    const onKeyDown = (event: KeyboardEvent) => {
      if (
        (event.target instanceof Element && event.target.closest('[data-shortcut-recorder]')) ||
        event.defaultPrevented ||
        event.isComposing ||
        document.querySelector('[aria-modal="true"]')
      )
        return
      for (const [id, action] of [
        ['newTab', onNewTab],
        ['closeTab', onCloseTab],
        ['settings', onSettings],
        ['workspaceFocus', onToggleWorkspaceFocus]
      ] as const) {
        if (action && matchesShortcut(event, id, isMac)) {
          event.preventDefault()
          event.stopImmediatePropagation()
          if (id === 'workspaceFocus' && event.repeat) return
          action()
          return
        }
      }
      const index = targetTabIndex(event, isMac, activeIndex, tabs.length)
      if (index === null) return

      // Capture before xterm so tab navigation never reaches the remote shell.
      event.preventDefault()
      event.stopPropagation()
      const entry = tabs[index]
      if (!entry || index === activeIndex) return
      activeIndex = index
      if (entry.kind === 'local') onActivateHome(entry.id)
      else onActivateSession(entry.tab.id)
    }
    window.addEventListener('keydown', onKeyDown, true)
    return () => window.removeEventListener('keydown', onKeyDown, true)
  }, [tabs, activeKey, onActivateHome, onActivateSession, onNewTab, onCloseTab, onSettings, onToggleWorkspaceFocus])
}
