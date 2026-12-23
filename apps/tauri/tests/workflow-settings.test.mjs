// 本项目由 fileterm 二开而来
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
  const keyboard = load('app/keyboard-shortcuts.ts', {}, { window: { fileterm: { platform: 'win32' } } })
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
