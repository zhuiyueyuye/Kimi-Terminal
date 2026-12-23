import type { TerminalRenderer } from '@kimiterminal/core'

let terminalRenderer: TerminalRenderer = 'webgl'

export function supportsTerminalRenderer(platform: string | undefined) {
  return platform === 'win32' || platform === 'darwin' || platform === 'linux'
}

export function getTerminalRendererPreference() {
  return terminalRenderer
}

export function setTerminalRendererPreference(value: TerminalRenderer) {
  terminalRenderer = value
}
