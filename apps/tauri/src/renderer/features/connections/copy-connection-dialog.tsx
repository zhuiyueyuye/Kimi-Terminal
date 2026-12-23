// 本项目由 fileterm 二开而来。
import { useState, type FormEvent } from 'react'
import type { ConnectionProfile } from '@fileterm/core'
import { Button } from '../../components/common/button/button'
import { Dialog } from '../../components/common/dialog/dialog'
import { Input } from '../../components/common/input/input'
import { t } from '../../i18n'
import './copy-connection-dialog.css'

export function CopyConnectionDialog({
  profile,
  busy,
  error,
  onClose,
  onConfirm
}: {
  profile: ConnectionProfile
  busy: boolean
  error: string | null
  onClose(): void
  onConfirm(name: string): void
}) {
  const [name, setName] = useState(`${profile.name} (2)`)
  const submit = (event: FormEvent) => {
    event.preventDefault()
    const nextName = name.trim()
    if (nextName) onConfirm(nextName)
  }

  return (
    <Dialog
      isOpen
      onClose={busy ? () => undefined : onClose}
      title={t.copy}
      size="sm"
      closeOnBackdropClick={!busy}
      closeOnEscape={!busy}
      footer={
        <>
          <Button type="button" variant="secondary" disabled={busy} onClick={onClose}>
            {t.cancel}
          </Button>
          <Button type="submit" form="copy-connection-form" variant="primary" loading={busy}>
            {t.confirm}
          </Button>
        </>
      }
    >
      <form id="copy-connection-form" className="copy-connection-form" onSubmit={submit}>
        <label htmlFor="copy-connection-name">{t.profileName}</label>
        <Input
          id="copy-connection-name"
          autoFocus
          required
          maxLength={160}
          value={name}
          disabled={busy}
          onChange={(event) => setName(event.target.value)}
        />
        {error ? (
          <p className="copy-connection-error" role="alert">
            {error}
          </p>
        ) : null}
      </form>
    </Dialog>
  )
}
