// 本项目由 fileterm 二开而来
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'

const STORAGE_PREFIX = 'fileterm.file-sidebar-width.'
export const DEFAULT_FILE_SIDEBAR_WIDTH = 400
export const MIN_FILE_SIDEBAR_WIDTH = 280

export function clampFileSidebarWidth(width: number, availableWidth: number) {
  const max = Math.max(MIN_FILE_SIDEBAR_WIDTH, Math.min(760, availableWidth - 280))
  return Math.min(max, Math.max(MIN_FILE_SIDEBAR_WIDTH, width))
}

function readWidth(profileId: string, remember: boolean) {
  if (!remember) return DEFAULT_FILE_SIDEBAR_WIDTH
  try {
    const value = Number(localStorage.getItem(STORAGE_PREFIX + profileId))
    return Number.isFinite(value) && value >= MIN_FILE_SIDEBAR_WIDTH ? value : DEFAULT_FILE_SIDEBAR_WIDTH
  } catch {
    return DEFAULT_FILE_SIDEBAR_WIDTH
  }
}

export function useFileSidebar(profileId: string, remember: boolean, isActive: boolean) {
  const workspaceRef = useRef<HTMLElement>(null)
  const [desiredWidth, setDesiredWidth] = useState(() => readWidth(profileId, remember))
  const [availableWidth, setAvailableWidth] = useState(1200)
  const [isDragging, setIsDragging] = useState(false)
  const dragCleanup = useRef<(() => void) | null>(null)
  const width = clampFileSidebarWidth(desiredWidth, availableWidth)

  useEffect(() => setDesiredWidth(readWidth(profileId, remember)), [profileId, remember])

  useEffect(() => {
    const element = workspaceRef.current
    if (!element || !isActive) return
    const sync = () => setAvailableWidth(element.getBoundingClientRect().width)
    sync()
    const observer = new ResizeObserver(sync)
    observer.observe(element)
    return () => observer.disconnect()
  }, [isActive])

  useEffect(() => {
    if (!isActive) dragCleanup.current?.()
    return () => dragCleanup.current?.()
  }, [isActive])

  const commitWidth = (next: number) => {
    const bounded = clampFileSidebarWidth(next, workspaceRef.current?.clientWidth ?? availableWidth)
    setDesiredWidth(bounded)
    if (remember) {
      try {
        localStorage.setItem(STORAGE_PREFIX + profileId, String(bounded))
      } catch {
        // Resizing still works when storage is unavailable.
      }
    }
  }

  const startResize = (event: PointerEvent<HTMLDivElement>) => {
    if (event.button !== 0 || !workspaceRef.current) return
    event.preventDefault()
    event.currentTarget.focus()
    dragCleanup.current?.()
    const left = workspaceRef.current.getBoundingClientRect().left
    const previousCursor = document.body.style.cursor
    const previousSelection = document.body.style.userSelect
    let nextWidth = width
    const move = (moveEvent: globalThis.PointerEvent) => {
      nextWidth = clampFileSidebarWidth(moveEvent.clientX - left, workspaceRef.current?.clientWidth ?? availableWidth)
      setDesiredWidth(nextWidth)
    }
    const finish = () => {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', finish)
      window.removeEventListener('pointercancel', finish)
      window.removeEventListener('blur', finish)
      document.body.style.cursor = previousCursor
      document.body.style.userSelect = previousSelection
      dragCleanup.current = null
      setIsDragging(false)
      commitWidth(nextWidth)
    }
    dragCleanup.current = finish
    document.body.style.cursor = 'col-resize'
    document.body.style.userSelect = 'none'
    setIsDragging(true)
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', finish)
    window.addEventListener('pointercancel', finish)
    window.addEventListener('blur', finish)
  }

  const resizeWithKeyboard = (event: KeyboardEvent<HTMLDivElement>) => {
    const next =
      event.key === 'ArrowLeft'
        ? width - 20
        : event.key === 'ArrowRight'
          ? width + 20
          : event.key === 'Home'
            ? MIN_FILE_SIDEBAR_WIDTH
            : event.key === 'End'
              ? availableWidth
              : null
    if (next === null) return
    event.preventDefault()
    commitWidth(next)
  }

  return {
    workspaceRef,
    width,
    isDragging,
    startResize,
    resizeWithKeyboard,
    maxWidth: clampFileSidebarWidth(availableWidth, availableWidth)
  }
}
