import type { UiPreferences } from '@kimiterminal/core'

export const SHORTCUTS = [
  { id: 'broadcast', zh: '广播输入', en: 'Broadcast input', windows: 'Alt+T+K', mac: 'Alt+T+K' },
  ...Array.from({ length: 9 }, (_, index) => ({
    id: `tab${index + 1}`,
    zh: index === 8 ? '切换到最后一个标签页' : `切换到第 ${index + 1} 个标签页`,
    en: index === 8 ? 'Last tab' : `Tab ${index + 1}`,
    windows: `Alt+${index + 1}`,
    mac: `Meta+${index + 1}`
  })),
  { id: 'nextTab', zh: '下一个标签页', en: 'Next tab', windows: 'Ctrl+Tab', mac: 'Ctrl+Tab' },
  { id: 'previousTab', zh: '上一个标签页', en: 'Previous tab', windows: 'Ctrl+Shift+Tab', mac: 'Ctrl+Shift+Tab' },
  { id: 'newTab', zh: '新建标签页', en: 'New tab', windows: 'Ctrl+Shift+T', mac: 'Meta+T' },
  { id: 'closeTab', zh: '关闭当前分屏 / 标签页', en: 'Close pane / tab', windows: 'Ctrl+Shift+W', mac: 'Meta+W' },
  {
    id: 'workspaceFocus',
    zh: '放大 / 还原工作区',
    en: 'Expand / restore workspace',
    windows: 'Ctrl+Shift+Enter',
    mac: 'Meta+Shift+Enter'
  },
  { id: 'settings', zh: '打开设置', en: 'Open settings', windows: 'Ctrl+,', mac: 'Meta+,' },
  { id: 'find', zh: '查找终端文本', en: 'Find in terminal', windows: 'Ctrl+Shift+F', mac: 'Ctrl+Shift+F' },
  { id: 'splitVertical', zh: '左右分屏', en: 'Split left / right', windows: 'Alt+Shift+=', mac: 'Meta+D' },
  { id: 'splitHorizontal', zh: '上下分屏', en: 'Split top / bottom', windows: 'Alt+Shift+-', mac: 'Meta+Shift+D' }
] as const

export const FIXED_SHORTCUTS = [
  { zh: '关闭窗口', en: 'Close window', windows: 'Alt+F4', mac: 'Meta+W' },
  { zh: '切换应用', en: 'Switch applications', windows: 'Alt+Tab', mac: 'Meta+Tab' },
  { zh: '复制终端选区', en: 'Copy terminal selection', windows: 'Ctrl+Shift+C', mac: 'Meta+C' },
  { zh: '粘贴到终端', en: 'Paste into terminal', windows: 'Ctrl+Shift+V', mac: 'Meta+V' },
  { zh: '终端字号增大', en: 'Increase terminal font', windows: 'Ctrl+Shift+=', mac: 'Meta+=' },
  { zh: '终端字号减小', en: 'Decrease terminal font', windows: 'Ctrl+Shift+-', mac: 'Meta+-' },
  { zh: '终端字号还原', en: 'Reset terminal font', windows: 'Ctrl+Shift+0', mac: 'Meta+0' },
  { zh: '下一个标签页（备用）', en: 'Next tab (alternate)', windows: 'Ctrl+PageDown', mac: 'Meta+Alt+ArrowRight' },
  { zh: '上一个标签页（备用）', en: 'Previous tab (alternate)', windows: 'Ctrl+PageUp', mac: 'Meta+Alt+ArrowLeft' },
  {
    zh: '文件：复制 / 剪切 / 粘贴',
    en: 'Files: copy / cut / paste',
    windows: 'Ctrl+C / Ctrl+X / Ctrl+V',
    mac: 'Meta+C / Meta+X / Meta+V'
  },
  { zh: '文件：取消剪切状态', en: 'Files: cancel cut', windows: 'Escape', mac: 'Escape' },
  { zh: '文件编辑器：保存', en: 'File editor: save', windows: 'Ctrl+S', mac: 'Meta+S' },
  {
    zh: '终端：中断 / 退出 / 清屏',
    en: 'Terminal: interrupt / EOF / clear',
    windows: 'Ctrl+C / Ctrl+D / Ctrl+L',
    mac: 'Ctrl+C / Ctrl+D / Ctrl+L'
  }
] as const

let savedBindings: Record<string, string> = {}
export function applyKeyboardPreferences(preferences?: Pick<UiPreferences, 'keyboardShortcuts'>) {
  // Validate imported bindings too; invalid/conflicting values fall back to defaults.
  const next = { ...preferences?.keyboardShortcuts }
  for (let pass = 0; pass < SHORTCUTS.length; pass++) {
    let changed = false
    for (const item of SHORTCUTS) {
      const value = next[item.id]
      if (value && shortcutConflict(item.id, value, next)) {
        delete next[item.id]
        changed = true
      }
    }
    if (!changed) break
  }
  savedBindings = next
}

export function shortcutBinding(
  id: string,
  isMac = window.kimiterminal?.platform === 'darwin',
  overrides = savedBindings
) {
  const entry = SHORTCUTS.find((item) => item.id === id)
  return entry ? (isMac ? entry.mac : (overrides[id] ?? entry.windows)) : ''
}

export function eventShortcut(
  event: Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'altKey' | 'metaKey' | 'shiftKey'>
) {
  if (['Control', 'Alt', 'Meta', 'Shift', 'Dead', 'Unidentified'].includes(event.key)) return ''
  let key = event.key
  if (/^Key[A-Z]$/.test(event.code)) key = event.code.slice(3)
  else if (/^Digit[0-9]$/.test(event.code)) key = event.code.slice(5)
  else if (event.code === 'Equal' || event.code === 'NumpadAdd') key = '='
  else if (event.code === 'Minus' || event.code === 'NumpadSubtract') key = '-'
  else if (key.length === 1) key = key.toUpperCase()
  return [event.ctrlKey && 'Ctrl', event.altKey && 'Alt', event.metaKey && 'Meta', event.shiftKey && 'Shift', key]
    .filter(Boolean)
    .join('+')
}

export function matchesShortcut(event: KeyboardEvent, id: string, isMac = window.kimiterminal?.platform === 'darwin') {
  if (event.isComposing || event.getModifierState?.('AltGraph')) return false
  if (event.altKey && event.code?.startsWith('Numpad') && id.startsWith('tab')) return false
  return eventShortcut(event) === shortcutBinding(id, isMac)
}

export function shortcutConflict(
  id: string,
  value: string,
  overrides: Record<string, string>
): 'reserved' | 'duplicate' | null {
  if (id === 'broadcast' && value === 'Alt+T+K') {
    return SHORTCUTS.some((item) => item.id !== id && shortcutBinding(item.id, false, overrides) === 'Alt+T')
      ? 'duplicate'
      : null
  }
  if (id !== 'broadcast' && value === 'Alt+T' && shortcutBinding('broadcast', false, overrides) === 'Alt+T+K')
    return 'duplicate'
  // Avoid single keystrokes, bare Ctrl terminal controls and Windows/AltGr combinations.
  if (
    !/^(Ctrl\+Shift\+|Alt\+(Shift\+)?)([A-Z0-9,=-]|Enter|F[1-9][0-2]?)$/.test(value) &&
    !['Ctrl+Tab', 'Ctrl+Shift+Tab', 'Ctrl+,'].includes(value)
  )
    return 'reserved'
  const fixed = FIXED_SHORTCUTS.flatMap((entry) => entry.windows.split(' / '))
  if (
    fixed.includes(value) ||
    ['Alt+Space', 'Alt+F4', 'Ctrl+Shift+Escape', 'Ctrl+Shift+I', 'Ctrl+Shift+J', 'Ctrl+Shift+P'].includes(value)
  )
    return 'reserved'
  if (SHORTCUTS.some((entry) => entry.id !== id && shortcutBinding(entry.id, false, overrides) === value))
    return 'duplicate'
  return null
}

// Consume the prefix before xterm or a native menu can receive it.
export function broadcastShortcutHandler(toggle: () => void) {
  let prefix = false
  let consumed = ''
  const reset = () => {
    prefix = false
    consumed = ''
  }
  const keydown = (event: KeyboardEvent) => {
    const target = event.target instanceof Element ? event.target : null
    if (
      event.defaultPrevented ||
      event.isComposing ||
      event.getModifierState?.('AltGraph') ||
      target?.closest(
        '[data-shortcut-recorder], [contenteditable=true], input, select, textarea:not(.xterm-helper-textarea)'
      ) ||
      document.querySelector('[aria-modal=true]')
    ) {
      reset()
      return
    }
    const chord = shortcutBinding('broadcast', false) === 'Alt+T+K'
    const key = eventShortcut(event)
    if (event.repeat && key === consumed) {
      event.preventDefault()
      event.stopImmediatePropagation()
      return
    }
    const first = chord && key === 'Alt+T'
    const fire = chord ? prefix && key === 'Alt+K' : matchesShortcut(event, 'broadcast', false)
    if (!event.repeat) prefix = first
    if (!first && !fire) return
    consumed = key
    event.preventDefault()
    event.stopImmediatePropagation()
    if (fire && !event.repeat) toggle()
  }
  return { keydown, reset }
}
