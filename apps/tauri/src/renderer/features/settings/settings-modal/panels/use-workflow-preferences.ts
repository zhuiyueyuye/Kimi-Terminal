// 本项目由 fileterm 二开而来
import { useEffect, useState } from 'react'
import type { UiPreferences, UiPreferencesInput } from '@fileterm/core'
import { applyKeyboardPreferences } from '../../../../app/keyboard-shortcuts'

export function useWorkflowPreferences() {
  const api = window.fileterm
  const [preferences, setPreferences] = useState<UiPreferences | null>(null)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  useEffect(() => {
    let canceled = false
    const apply = (next: UiPreferences) => {
      if (!canceled) setPreferences(next)
    }
    const off = api?.onUiPreferencesChanged(apply)
    void api
      ?.getUiPreferences()
      .then(apply)
      .catch((err: unknown) => {
        if (!canceled) setError(String(err))
      })
    return () => {
      canceled = true
      off?.()
    }
  }, [api])
  const save = async (input: UiPreferencesInput) => {
    if (!api || busy) return
    setBusy(true)
    setError('')
    try {
      const next = await api.setUiPreferences(input)
      setPreferences(next)
      applyKeyboardPreferences(next)
    } catch (err) {
      setError(String(err))
    } finally {
      setBusy(false)
    }
  }
  return { preferences, error, busy, save }
}
