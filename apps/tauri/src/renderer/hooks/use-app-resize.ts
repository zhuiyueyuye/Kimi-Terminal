// 本项目由 fileterm 二开而来
import { useCallback, useEffect, useState, type Dispatch, type SetStateAction } from 'react'
import type { WorkspaceSnapshot } from '@fileterm/core'
import {
  DEFAULT_SIDEBAR_WIDTH,
  SIDEBAR_MIN_WIDTH,
  SIDEBAR_SNAP_THRESHOLD,
  STATUS_MESSAGE_TIMEOUT_MS,
  getSidebarMaxWidth
} from '../app/app-shell-utils'

export type AppResizeOptions = {
  isHomeWorkspaceVisible: boolean
  isResizingSidebar: boolean
  setIsResizingSidebar: Dispatch<SetStateAction<boolean>>
  setSidebarWidth: Dispatch<SetStateAction<number>>
  setActiveSidebarWidth(width: number): void
  activeSidebarWidth: number
  error: string | null
  setError: Dispatch<SetStateAction<string | null>>
  windowCloseRequest: { isQuit: boolean } | null
  workspace: WorkspaceSnapshot
  requestWindowCloseConfirmation(isQuit: boolean, hasActiveConnections: boolean): void
  clearWindowCloseRequest(): void
}

export function useAppResize({
  isHomeWorkspaceVisible,
  isResizingSidebar,
  setIsResizingSidebar,
  setSidebarWidth,
  setActiveSidebarWidth,
  activeSidebarWidth,
  error,
  setError,
  windowCloseRequest,
  workspace,
  requestWindowCloseConfirmation,
  clearWindowCloseRequest
}: AppResizeOptions) {
  const [isResizingHostRail, setIsResizingHostRail] = useState(false)
  const [viewportWidth, setViewportWidth] = useState(() => window.innerWidth)
  const startHostRailResize = useCallback(() => {
    window.getSelection()?.removeAllRanges()
    setIsResizingHostRail(true)
  }, [])
  const startSidebarResize = useCallback(() => {
    window.getSelection()?.removeAllRanges()
    document.body.classList.add('is-resizing-sidebar')
    setIsResizingSidebar(true)
  }, [])

  useEffect(() => {
    if (!isResizingSidebar && !isResizingHostRail) {
      return
    }
    const onMouseMove = (event: globalThis.MouseEvent) => {
      // Session workspaces dock the machine info sidebar on the right, so it grows leftwards.
      const rightDockedSidebar =
        isHomeWorkspaceVisible || isResizingHostRail
          ? null
          : document.querySelector<HTMLElement>('.fs-shell.has-host-rail > .fs-sidebar')
      const maxWidth = getSidebarMaxWidth(window.innerWidth, isHomeWorkspaceVisible && !isResizingHostRail)
      const rawWidth = rightDockedSidebar
        ? rightDockedSidebar.getBoundingClientRect().right - event.clientX
        : event.clientX
      const nextWidth = Math.min(maxWidth, Math.max(SIDEBAR_MIN_WIDTH, rawWidth))
      const setWidth = isResizingHostRail ? setSidebarWidth : setActiveSidebarWidth
      setWidth(
        Math.abs(nextWidth - DEFAULT_SIDEBAR_WIDTH) <= SIDEBAR_SNAP_THRESHOLD ? DEFAULT_SIDEBAR_WIDTH : nextWidth
      )
    }
    const onMouseUp = () => {
      window.getSelection()?.removeAllRanges()
      setIsResizingSidebar(false)
      setIsResizingHostRail(false)
    }
    window.addEventListener('mousemove', onMouseMove)
    window.addEventListener('mouseup', onMouseUp)
    window.addEventListener('blur', onMouseUp)
    document.body.classList.add('is-resizing-sidebar')
    document.body.style.cursor = 'col-resize'
    document.body.style.userSelect = 'none'
    return () => {
      window.removeEventListener('mousemove', onMouseMove)
      window.removeEventListener('mouseup', onMouseUp)
      window.removeEventListener('blur', onMouseUp)
      document.body.classList.remove('is-resizing-sidebar')
      document.body.style.cursor = ''
      document.body.style.userSelect = ''
    }
  }, [isHomeWorkspaceVisible, isResizingSidebar, isResizingHostRail, setActiveSidebarWidth])

  useEffect(() => {
    const updateViewportWidth = () => setViewportWidth(window.innerWidth)
    updateViewportWidth()
    window.addEventListener('resize', updateViewportWidth)
    return () => window.removeEventListener('resize', updateViewportWidth)
  }, [])

  useEffect(() => {
    if (!error) {
      return
    }
    const timeoutId = window.setTimeout(() => {
      setError((current) => (current === error ? null : current))
    }, STATUS_MESSAGE_TIMEOUT_MS)
    return () => window.clearTimeout(timeoutId)
  }, [error])

  useEffect(() => {
    if (!windowCloseRequest) {
      return
    }
    const hasActive = workspace.tabs.some((tab) =>
      Boolean(tab && (tab.status === 'connecting' || tab.status === 'connected'))
    )
    requestWindowCloseConfirmation(windowCloseRequest.isQuit, hasActive)
    clearWindowCloseRequest()
  }, [windowCloseRequest, workspace.tabs, requestWindowCloseConfirmation, clearWindowCloseRequest])

  // A hidden WebView's temporary viewport must not overwrite the preferred sidebar width.
  const expandedSidebarWidth = Math.min(activeSidebarWidth, getSidebarMaxWidth(viewportWidth, isHomeWorkspaceVisible))
  return { startSidebarResize, startHostRailResize, isResizingHostRail, expandedSidebarWidth }
}
