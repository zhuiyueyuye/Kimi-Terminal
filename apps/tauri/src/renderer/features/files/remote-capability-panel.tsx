// 本项目由 fileterm 二开而来
import { useEffect, useId, useLayoutEffect, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import type { RemoteFileCapabilities } from '@fileterm/core'
import { t } from '../../i18n'
import { AppIcon } from '../common/app-icon'
import { VerticalScrollbar } from '../common/vertical-scrollbar'
import './remote-capability-panel.css'

function formatBytes(bytes: number) {
  if (!Number.isFinite(bytes) || bytes < 0) {
    return t.remoteCapabilityUnavailable
  }
  const units = ['B', 'KB', 'MB', 'GB', 'TB']
  let value = bytes
  let unit = 0
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000
    unit += 1
  }
  return `${value.toFixed(unit === 0 ? 0 : 1)} ${units[unit]}`
}

function capabilityLabel(value: boolean) {
  return value ? t.remoteCapabilityAvailable : t.remoteCapabilityUnavailable
}

export function RemoteCapabilityPanel({ capabilities }: { capabilities?: RemoteFileCapabilities }) {
  return capabilities ? <RemoteCapabilityDetails capabilities={capabilities} /> : null
}

function RemoteCapabilityDetails({ capabilities }: { capabilities: RemoteFileCapabilities }) {
  const [open, setOpen] = useState(false)
  const id = useId()
  const triggerRef = useRef<HTMLButtonElement>(null)
  const panelRef = useRef<HTMLDivElement>(null)
  const scrollRef = useRef<HTMLDListElement>(null)

  useLayoutEffect(() => {
    if (!open) return
    const trigger = triggerRef.current
    const panel = panelRef.current
    if (!trigger || !panel) return
    const reposition = () => {
      if (trigger.closest('[inert]')) {
        setOpen(false)
        return
      }
      const rect = trigger.getBoundingClientRect()
      const width = document.documentElement.clientWidth
      const height = document.documentElement.clientHeight
      panel.style.width = `${Math.max(0, Math.min(420, width - 16))}px`
      panel.style.maxHeight = `${Math.max(0, height - 16)}px`
      const bounds = panel.getBoundingClientRect()
      const below = rect.bottom + 4
      const above = rect.top - bounds.height - 4
      const top = below + bounds.height <= height - 8 ? below : Math.max(8, above)
      panel.style.left = `${Math.max(8, Math.min(rect.right - bounds.width, width - bounds.width - 8))}px`
      panel.style.top = `${Math.max(8, Math.min(top, height - bounds.height - 8))}px`
    }
    reposition()
    const observer = new ResizeObserver(reposition)
    observer.observe(trigger)
    observer.observe(panel)
    const sidebar = trigger.closest('.session-bottom-panel')
    if (sidebar) observer.observe(sidebar)
    window.addEventListener('resize', reposition)
    window.addEventListener('scroll', reposition, true)
    return () => {
      observer.disconnect()
      window.removeEventListener('resize', reposition)
      window.removeEventListener('scroll', reposition, true)
    }
  }, [open])

  useEffect(() => {
    if (!open) return
    const dismissOutside = (event: PointerEvent) => {
      const target = event.target as Node
      if (!triggerRef.current?.contains(target) && !panelRef.current?.contains(target)) setOpen(false)
    }
    const dismissEscape = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return
      event.preventDefault()
      event.stopPropagation()
      setOpen(false)
      triggerRef.current?.focus()
    }
    document.addEventListener('pointerdown', dismissOutside)
    window.addEventListener('keydown', dismissEscape, true)
    return () => {
      document.removeEventListener('pointerdown', dismissOutside)
      window.removeEventListener('keydown', dismissEscape, true)
    }
  }, [open])

  const protocol = `${capabilities.protocol.toUpperCase()}${capabilities.protocolVersion ? ` ${capabilities.protocolVersion}` : ''}`
  const diskSpace = capabilities.diskSpace
    ? `${formatBytes(capabilities.diskSpace.availableBytes)} / ${formatBytes(capabilities.diskSpace.totalBytes)}`
    : t.remoteCapabilityUnavailable
  const checksums = capabilities.checksumAlgorithms.length
    ? capabilities.checksumAlgorithms.join(', ')
    : t.remoteCapabilityNone
  const extensions = capabilities.extensions.length ? capabilities.extensions.join(', ') : t.remoteCapabilityNone

  return (
    <div className="remote-capability-panel">
      <button
        ref={triggerRef}
        className="remote-capability-panel__trigger"
        type="button"
        aria-label={t.remoteCapabilities}
        title={t.remoteCapabilities}
        aria-expanded={open}
        aria-controls={open ? id : undefined}
        onClick={() => setOpen((value) => !value)}
      >
        <AppIcon name="server" size={13} />
        <span>{protocol}</span>
        <AppIcon className="remote-capability-panel__chevron" name="chevron-down" size={11} />
      </button>
      {open &&
        createPortal(
          <div
            ref={panelRef}
            id={id}
            className="remote-capability-popover"
            role="region"
            aria-label={t.remoteCapabilities}
          >
            <dl ref={scrollRef} className="remote-capability-panel__body" tabIndex={0}>
              <div>
                <dt>{t.remoteCapabilityProtocol}</dt>
                <dd>{protocol}</dd>
              </div>
              <div>
                <dt>{t.remoteCapabilityDiskSpace}</dt>
                <dd>{diskSpace}</dd>
              </div>
              <div>
                <dt>{t.remoteCapabilityChecksums}</dt>
                <dd>{checksums}</dd>
              </div>
              <div className="remote-capability-panel__extensions">
                <dt>{t.remoteCapabilityExtensions}</dt>
                <dd>{extensions}</dd>
              </div>
              <div>
                <dt>{t.remoteCapabilityServerCopy}</dt>
                <dd>{capabilityLabel(capabilities.serverCopy)}</dd>
              </div>
              <div>
                <dt>{t.remoteCapabilitySymlink}</dt>
                <dd>{capabilityLabel(capabilities.symlink)}</dd>
              </div>
              <div>
                <dt>{t.remoteCapabilityHardlink}</dt>
                <dd>{capabilityLabel(capabilities.hardlink)}</dd>
              </div>
            </dl>
            <VerticalScrollbar scrollRef={scrollRef} />
          </div>,
          document.body
        )}
    </div>
  )
}
