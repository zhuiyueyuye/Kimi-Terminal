import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import vm from 'node:vm'
import ts from 'typescript'

function load(file, dependencies = {}, globals = {}) {
  const exports = {}
  vm.runInNewContext(
    ts.transpileModule(readFileSync(new URL('../src/renderer/' + file, import.meta.url), 'utf8'), {
      compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 }
    }).outputText,
    { exports, require: (name) => dependencies[name] ?? {}, ...globals }
  )
  return exports
}

function modals(api) {
  const state = []
  let index = 0
  const react = {
    useState(initial) {
      const slot = index++
      state[slot] = typeof initial === 'function' ? initial() : initial
      return [
        state[slot],
        (value) => {
          state[slot] = value
        }
      ]
    },
    useEffect: () => {},
    useRef: (value) => ({ current: value }),
    useMemo: (fn) => fn(),
    useCallback: (fn) => fn
  }
  const { useWorkspaceModals } = load('hooks/use-workspace-modals.ts', {
    react,
    '../i18n': { t: {} },
    '../app/app-data': { defaultForm: {} }
  })
  return { state, hook: useWorkspaceModals({ desktopApi: api, folders: [], profiles: [], connectionDefaults: {} }) }
}

test('window choice is read per request; tray default never hides an explicit quit', async () => {
  const calls = []
  let behavior = 'hide'
  const { hook, state } = modals({
    platform: 'win32',
    getUiPreferences: async () => ({ closeBehavior: behavior }),
    confirmCloseWindow: async (action) => calls.push(action)
  })
  await hook.requestWindowCloseConfirmation(false, true)
  assert.deepEqual(calls, ['hide'])
  await hook.requestWindowCloseConfirmation(true, true)
  assert.equal(calls.length, 1)
  assert.ok(state.some((value) => value?.isQuit === true))
  behavior = 'ask'
  await hook.requestWindowCloseConfirmation(false, true)
  assert.equal(calls.length, 1)
  behavior = 'quit'
  await hook.requestWindowCloseConfirmation(false, true)
  assert.deepEqual(calls, ['hide', 'quit'])
})

test('remember saves the chosen action before closing; cancel and failed saves never change behavior', async () => {
  const calls = []
  const { hook } = modals({
    setUiPreferences: async (input) => calls.push(['save', input.closeBehavior]),
    confirmCloseWindow: async (action) => calls.push(['close', action])
  })
  await hook.resolveWindowCloseConfirmation('hide', true)
  await hook.resolveWindowCloseConfirmation('cancel', true)
  await hook.resolveWindowCloseConfirmation('quit', false)
  assert.deepEqual(calls, [
    ['save', 'hide'],
    ['close', 'hide'],
    ['close', 'cancel'],
    ['close', 'quit']
  ])
  const failing = modals({
    setUiPreferences: async () => {
      throw new Error('disk full')
    },
    confirmCloseWindow: async () => assert.fail('must not close after failed preference save')
  })
  await assert.rejects(failing.hook.resolveWindowCloseConfirmation('quit', true), /disk full/)
})

test('connected and connecting tabs close immediately by mouse and shortcut', async () => {
  for (const status of ['connected', 'connecting']) {
    const closed = []
    const tab = { id: 'session', status }
    const { createWorkspaceTabsContextActions } = load('hooks/workspace-tabs-context-actions.ts')
    const actions = createWorkspaceTabsContextActions({
      desktopApi: {},
      workspace: {},
      visibleWorkspaceTabs: [tab],
      visibleActiveSessionTabId: tab.id,
      localTabs: [],
      activeLocalTabId: null,
      closeSessionTabById: async (id) => closed.push(id),
      setShortcutCloseConfirm: () => assert.fail('tab close must not prompt'),
      onError: (_label, error) => {
        throw error
      }
    })
    await actions.closeSessionTab({ stopPropagation() {} }, tab.id)
    await actions.closeActiveWorkspaceItem()
    assert.deepEqual(closed, ['session', 'session'])
  }
})

test('custom shortcuts replace defaults and reject reserved, duplicate and imported invalid chords', () => {
  const keyboard = load('app/keyboard-shortcuts.ts', {}, { window: { kimiterminal: { platform: 'win32' } } })
  const key = (key, options = {}) => ({
    key,
    code: 'Key' + key.toUpperCase(),
    ctrlKey: false,
    shiftKey: false,
    altKey: true,
    metaKey: false,
    ...options
  })
  assert.equal(keyboard.matchesShortcut(key('q'), 'tab1'), false)
  keyboard.applyKeyboardPreferences({ keyboardShortcuts: { tab1: 'Alt+Q', find: 'Alt+F' } })
  assert.equal(keyboard.matchesShortcut(key('q'), 'tab1'), true)
  assert.equal(keyboard.matchesShortcut(key('1', { code: 'Digit1' }), 'tab1'), false)
  assert.equal(keyboard.matchesShortcut(key('f'), 'find'), true)
  assert.equal(keyboard.shortcutConflict('tab1', 'Alt+2', {}), 'duplicate')
  for (const chord of ['Alt+F4', 'Ctrl+W', 'Ctrl+C', 'Ctrl+Shift+C', 'Meta+Q', 'Ctrl+Alt+Q', 'A']) {
    assert.equal(keyboard.shortcutConflict('tab1', chord, {}), 'reserved')
  }
  keyboard.applyKeyboardPreferences({ keyboardShortcuts: { tab1: 'Ctrl+W', tab2: 'Alt+1' } })
  assert.equal(keyboard.shortcutBinding('tab1', false), 'Alt+1')
  assert.equal(keyboard.shortcutBinding('tab2', false), 'Alt+2')
  keyboard.applyKeyboardPreferences({ keyboardShortcuts: { tab1: 'Alt+2', tab2: 'Alt+1' } })
  assert.equal(keyboard.shortcutBinding('tab1', false), 'Alt+2')
  assert.equal(keyboard.shortcutBinding('tab2', false), 'Alt+1')
})

test('broadcast chord consumes both letters, tolerates repeats and resets after Alt release', () => {
  class Element {
    closest() {
      return false
    }
  }
  const keyboard = load(
    'app/keyboard-shortcuts.ts',
    {},
    {
      window: { kimiterminal: { platform: 'win32' } },
      Element,
      document: { querySelector: () => null }
    }
  )
  let toggles = 0
  const { keydown, reset } = keyboard.broadcastShortcutHandler(() => toggles++)
  const press = (key, extras = {}) => {
    const e = {
      key,
      code: 'Key' + key,
      altKey: true,
      target: new Element(),
      preventDefault() {
        this.blocked = true
      },
      stopImmediatePropagation() {
        this.stopped = true
      },
      ...extras
    }
    keydown(e)
    return !!(e.blocked && e.stopped)
  }
  assert.equal(press('K'), false)
  assert.equal(press('T'), true)
  assert.equal(press('K'), true)
  assert.equal(press('K', { repeat: true }), true)
  assert.equal(toggles, 1)
  press('T')
  reset()
  assert.equal(press('K'), false)
  assert.equal(press('T', { isComposing: true }), false)
  assert.equal(press('T', { getModifierState: () => true }), false)
  assert.equal(keyboard.shortcutConflict('find', 'Alt+T', {}), 'duplicate')
  keyboard.applyKeyboardPreferences({ keyboardShortcuts: { broadcast: 'Ctrl+Shift+B' } })
  assert.equal(press('T'), false)
  assert.equal(press('B', { altKey: false, ctrlKey: true, shiftKey: true }), true)
  assert.equal(toggles, 2)
})

test('selection copies, right click pastes once and middle click opens the menu', () => {
  const listeners = {}
  const calls = []
  const noop = () => {}
  let timer, select
  class Node {
    contains(n) {
      return n === this
    }
    addEventListener(type, fn) {
      listeners[type] = fn
    }
    removeEventListener(type) {
      delete listeners[type]
    }
  }
  const host = new Node()
  const window = Object.assign(new Node(), {
    setTimeout: (fn) => {
      timer = fn
      return 1
    },
    clearTimeout: () => {
      timer = null
    }
  })
  const { registerTerminalInteractionHandlers } = load(
    'components/terminal-lifecycle-interactions.ts',
    {
      '../lib/app-events': { APP_EVENT: {}, onAppEvent: () => noop },
      '../xterm-adapters/terminal-vim-selection': { getVimVisualSelection: () => null },
      './terminal-view-utils': { logTerminalClipboard: noop }
    },
    { Node, window, document: new Node() }
  )
  const handlers = registerTerminalInteractionHandlers(
    {
      terminal: {
        attachCustomWheelEventHandler: noop,
        onSelectionChange(fn) {
          select = fn
          return { dispose: noop }
        },
        getSelection: () => 'hello',
        hasSelection: () => true,
        focus: noop
      },
      hostRef: { current: host },
      isActiveRef: { current: true },
      isLastFocusedTerminal: () => true,
      markTerminalFocused: noop,
      runCopy: () => calls.push('copy'),
      runPaste: () => calls.push('paste'),
      setHasSelection: noop,
      setContextMenu: (pos) => {
        if (pos) calls.push('menu')
      },
      clearGlobalTerminalState: noop
    },
    {},
    {}
  )
  const event = (button) => ({ target: host, button, preventDefault: noop, stopImmediatePropagation: noop })
  select()
  timer()
  listeners.mousedown(event(2))
  listeners.contextmenu(event(2))
  listeners.mousedown(event(1))
  assert.deepEqual(calls, ['copy', 'paste', 'menu'])
  handlers.dispose()
  assert.equal(listeners.contextmenu, undefined)
})

test('broadcast reopening clears disabled targets and preserves source isolation', async () => {
  const state = []
  let index = 0
  const react = {
    createContext: () => ({}),
    useMemo: (fn) => fn(),
    useEffect: () => {},
    useCallback: (fn) => fn,
    useRef: (current) => ({ current }),
    useState(initial) {
      const i = index++
      state[i] ??= initial
      return [
        state[i],
        (v) => {
          state[i] = typeof v === 'function' ? v(state[i]) : v
        }
      ]
    }
  }
  const exports = {}
  vm.runInNewContext(
    ts.transpileModule(
      readFileSync(new URL('../src/renderer/features/common/broadcast-input-context.tsx', import.meta.url), 'utf8'),
      {
        compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022, jsx: ts.JsxEmit.ReactJSX }
      }
    ).outputText,
    {
      exports,
      require: (name) =>
        name === 'react' ? react : name === 'react/jsx-runtime' ? { jsx: (_, props) => props.value } : {}
    }
  )
  const writes = []
  const render = () => {
    index = 0
    return exports.BroadcastInputProvider({
      targets: ['a', 'b', 'c'],
      desktopApi: { writeTerminal: (id, data) => writes.push(id + data) }
    })
  }
  render().toggleEnabled()
  render().toggleSession('b')
  render().broadcast('a', '1')
  await new Promise(setImmediate)
  assert.deepEqual(writes, ['c1'])
  render().toggleEnabled()
  render().broadcast('a', '2')
  render().toggleEnabled()
  assert.equal(render().isSessionEnabled('b'), true)
  render().broadcast('a', '3')
  await new Promise(setImmediate)
  assert.deepEqual(writes, ['c1', 'b3', 'c3'])
})
