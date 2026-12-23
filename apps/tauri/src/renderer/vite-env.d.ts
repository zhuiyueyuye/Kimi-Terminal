/// <reference types="vite/client" />
import type { KimiTerminalDesktopApi } from '@kimiterminal/core'

declare global {
  interface Window {
    kimiterminal?: KimiTerminalDesktopApi
  }
}

export {}
