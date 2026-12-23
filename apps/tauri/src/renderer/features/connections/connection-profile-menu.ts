// 本项目由 fileterm 二开而来
import type { ConnectionProfile } from '@fileterm/core'
import type { ContextMenuEntry } from '../common/context-menu'
import { t } from '../../i18n'

export function connectionProfileMenuItems(
  profile: ConnectionProfile,
  actions: {
    onOpen(id: string): void
    onCopy(id: string): unknown
    onEdit(profile: ConnectionProfile): unknown
    onDelete(profile: ConnectionProfile): void
  }
): ContextMenuEntry[] {
  return [
    { label: t.connect, action: () => actions.onOpen(profile.id) },
    { label: t.copy, action: () => void actions.onCopy(profile.id) },
    { label: t.edit, action: () => void actions.onEdit(profile) },
    { separator: true },
    { label: t.delete, danger: true, action: () => actions.onDelete(profile) }
  ]
}
