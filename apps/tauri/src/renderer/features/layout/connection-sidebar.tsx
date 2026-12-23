// 本项目由 fileterm 二开而来
import { useRef, useState, type CSSProperties } from 'react'
import type { ConnectionProfile } from '@fileterm/core'
import { MaterialIcon } from '../../components/common/material-icon/material-icon'
import { VerticalScrollbar } from '../common/vertical-scrollbar'
import { ContextMenu } from '../common/context-menu'
import { ConfirmActionDialog } from '../common/confirm-action-dialog'
import { connectionProfileMenuItems } from '../connections/connection-profile-menu'
import { t } from '../../i18n'
import './connection-sidebar.css'

export function ConnectionSidebar({
  profiles,
  activeProfileId,
  hasFiles,
  onOpen,
  onCopy,
  onEdit,
  onDelete,
  onOpenManager,
  onFileHost
}: {
  profiles: ConnectionProfile[]
  activeProfileId?: string
  hasFiles: boolean
  onOpen(id: string): void
  onCopy(id: string): Promise<unknown> | boolean | void
  onEdit(profile: ConnectionProfile): Promise<unknown> | void
  onDelete(id: string): Promise<unknown> | boolean | void
  onOpenManager(): void
  onFileHost(element: HTMLDivElement | null): void
}) {
  const [searchVisible, setSearchVisible] = useState(false)
  const [query, setQuery] = useState('')
  const [ratio, setRatio] = useState(36)
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const [menu, setMenu] = useState<{ id: string; x: number; y: number } | null>(null)
  const [pendingDelete, setPendingDelete] = useState<ConnectionProfile | null>(null)
  const [busy, setBusy] = useState(false)
  const [actionError, setActionError] = useState<string | null>(null)
  const actionInFlight = useRef(false)
  const menuProfile = menu ? profiles.find((profile) => profile.id === menu.id) : undefined
  const runAction = async (action: () => unknown | Promise<unknown>) => {
    if (actionInFlight.current) return
    actionInFlight.current = true
    setBusy(true)
    setActionError(null)
    try {
      const result = await action()
      if (result !== false) setPendingDelete(null)
    } catch (error) {
      setActionError(error instanceof Error ? error.message : String(error))
    } finally {
      actionInFlight.current = false
      setBusy(false)
    }
  }
  const sidebarRef = useRef<HTMLElement>(null)
  const scrollRef = useRef<HTMLDivElement>(null)
  const searchRef = useRef<HTMLInputElement>(null)
  const filtered = profiles.filter((profile) => profile.name.toLocaleLowerCase().includes(query.toLocaleLowerCase()))
  const resize = (clientY: number) => {
    const rect = sidebarRef.current?.getBoundingClientRect()
    if (rect) setRatio(Math.max(20, Math.min(70, ((clientY - rect.top) / rect.height) * 100)))
  }
  return (
    <aside
      className={`connection-sidebar ${hasFiles ? 'has-files' : ''}`}
      ref={sidebarRef}
      style={{ '--connections-height': `${ratio}%` } as CSSProperties}
    >
      <section className="connection-sidebar-list">
        <header className="connection-sidebar-header">
          <strong>
            <MaterialIcon name="terminal" />
            {t.connectionManager}
          </strong>
          <div>
            <button
              type="button"
              aria-label={t.filterConnections}
              title={t.filterConnections}
              aria-expanded={searchVisible}
              onClick={() => {
                setSearchVisible((visible) => !visible)
                setQuery('')
                requestAnimationFrame(() => searchRef.current?.focus())
              }}
            >
              <MaterialIcon name="search" />
            </button>
            <button type="button" aria-label={t.connectionManager} title={t.connectionManager} onClick={onOpenManager}>
              <MaterialIcon name="settings_ethernet" />
            </button>
          </div>
        </header>
        {searchVisible ? (
          <div className="connection-sidebar-search">
            <input
              ref={searchRef}
              aria-label={t.filterConnections}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              onKeyDown={(event) => {
                if (event.key === 'Escape') {
                  setQuery('')
                  setSearchVisible(false)
                }
              }}
            />
          </div>
        ) : null}
        <div className="connection-sidebar-scroll">
          <div ref={scrollRef} className="connection-sidebar-scroll-content">
            {filtered.map((profile) => (
              <button
                key={profile.id}
                type="button"
                title={profile.name}
                aria-current={profile.id === activeProfileId ? 'true' : undefined}
                aria-pressed={profile.id === (selectedId ?? activeProfileId)}
                className={`connection-sidebar-item ${profile.id === (selectedId ?? activeProfileId) ? 'is-selected' : ''}`}
                onClick={() => setSelectedId(profile.id)}
                onDoubleClick={() => onOpen(profile.id)}
                onContextMenu={(event) => {
                  event.preventDefault()
                  setSelectedId(profile.id)
                  setMenu({ id: profile.id, x: event.clientX, y: event.clientY })
                }}
                onKeyDown={(event) => {
                  if (event.key === 'Enter') {
                    event.preventDefault()
                    if (!event.repeat) onOpen(profile.id)
                  } else if (event.key === 'ContextMenu' || (event.shiftKey && event.key === 'F10')) {
                    event.preventDefault()
                    const rect = event.currentTarget.getBoundingClientRect()
                    setSelectedId(profile.id)
                    setMenu({ id: profile.id, x: rect.left + 12, y: rect.bottom })
                  }
                }}
              >
                <MaterialIcon name={profile.type === 'ftp' ? 'folder' : 'terminal'} />
                <span>{profile.name}</span>
              </button>
            ))}
          </div>
          <VerticalScrollbar scrollRef={scrollRef} />
        </div>
      </section>
      {actionError && !pendingDelete ? (
        <div role="alert" className="connection-sidebar-error">
          {actionError}
        </div>
      ) : null}
      {menu && menuProfile ? (
        <ContextMenu
          autoFocus={false}
          position={menu}
          onClose={() => setMenu(null)}
          items={connectionProfileMenuItems(menuProfile, {
            onOpen,
            onCopy: (id) => runAction(() => onCopy(id)),
            onEdit: (profile) => runAction(() => onEdit(profile)),
            onDelete: (profile) => {
              setActionError(null)
              setPendingDelete(profile)
            }
          }).map((item) => ({ ...item, disabled: busy }))}
        />
      ) : null}
      {pendingDelete ? (
        <ConfirmActionDialog
          title={t.delete}
          confirmLabel={t.delete}
          description={`${t.deleteConfirmPrefix}${pendingDelete.name}${t.deleteConfirmSuffix}`}
          errorMessage={actionError}
          isSubmitting={busy}
          onClose={() => {
            if (!actionInFlight.current) {
              setPendingDelete(null)
              setActionError(null)
            }
          }}
          onConfirm={() => void runAction(() => onDelete(pendingDelete.id))}
        />
      ) : null}
      {hasFiles ? (
        <div
          className="connection-sidebar-row-resizer"
          role="separator"
          tabIndex={0}
          aria-label={t.resizeFilePanel}
          aria-orientation="horizontal"
          aria-valuemin={20}
          aria-valuemax={70}
          aria-valuenow={Math.round(ratio)}
          onPointerDown={(event) => {
            if (event.button !== 0) return
            event.preventDefault()
            event.currentTarget.focus()
            event.currentTarget.setPointerCapture(event.pointerId)
          }}
          onPointerMove={(event) => {
            if (event.currentTarget.hasPointerCapture(event.pointerId)) resize(event.clientY)
          }}
          onPointerUp={(event) => {
            if (event.currentTarget.hasPointerCapture(event.pointerId))
              event.currentTarget.releasePointerCapture(event.pointerId)
          }}
          onKeyDown={(event) => {
            const values: Record<string, number> = { ArrowUp: ratio - 5, ArrowDown: ratio + 5, Home: 20, End: 70 }
            if (event.key in values) {
              event.preventDefault()
              setRatio(Math.max(20, Math.min(70, values[event.key])))
            }
          }}
        />
      ) : null}
      <div className="connection-sidebar-files" ref={onFileHost} hidden={!hasFiles} />
    </aside>
  )
}
