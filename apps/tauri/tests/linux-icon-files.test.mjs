import assert from 'node:assert/strict'
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import test from 'node:test'

const root = fileURLToPath(new URL('../', import.meta.url))
const script = join(root, 'scripts/verify-linux-icon-files.py')
const python = process.platform === 'win32' ? 'python' : 'python3'

test('Linux package verification checks installed launchers and portable AppImage entries', () => {
  const fixture = mkdtempSync(join(tmpdir(), 'kimiterminal-package-icons-'))
  const put = (path, contents) => {
    const target = join(fixture, path)
    mkdirSync(dirname(target), { recursive: true })
    writeFileSync(target, contents)
  }
  const run = (...args) => {
    const result = spawnSync(python, [script, fixture, ...args], { encoding: 'utf8' })
    assert.ifError(result.error)
    return result
  }
  try {
    for (const [destination, source] of [
      ['usr/share/pixmaps/kimiterminal.png', 'app/shared/classic-1024.png'],
      ['usr/share/pixmaps/com.kimiterminal.desktop.png', 'app/shared/classic-1024.png'],
      ['usr/share/icons/hicolor/32x32/apps/kimiterminal.png', 'app/linux/32x32.png'],
      ['usr/share/icons/hicolor/128x128/apps/kimiterminal.png', 'app/linux/128x128.png'],
      ['usr/share/icons/hicolor/256x256@2/apps/kimiterminal.png', 'app/linux/128x128@2x.png'],
      ['usr/share/icons/hicolor/1024x1024/apps/kimiterminal.png', 'app/shared/classic-1024.png']
    ]) {
      put(destination, readFileSync(join(root, 'src-tauri/icons', source)))
    }
    for (const name of ['KimiTerminal.desktop', 'com.kimiterminal.desktop.desktop']) {
      put(`usr/share/applications/${name}`, readFileSync(join(root, 'src-tauri/linux', name)))
    }
    const initialVerification = run()
    assert.equal(initialVerification.status, 0, initialVerification.stderr)
    const icon = 'usr/share/pixmaps/kimiterminal.png'
    const expected = readFileSync(join(fixture, icon))
    put(icon, Buffer.from('stale icon'))
    assert.match(run().stderr, /Stale or modified package icon/)
    put(icon, expected)
    const companion = 'usr/share/applications/com.kimiterminal.desktop.desktop'
    const desktop = readFileSync(join(fixture, companion), 'utf8')
    put(
      companion,
      desktop.replace('Exec=/usr/bin/kimiterminal %U', 'Exec=/usr/lib/kimiterminal/runtime/kimiterminal %U')
    )
    assert.match(run().stderr, /Incorrect Exec/)
    put(companion, desktop.replace('NoDisplay=true', 'NoDisplay=false'))
    assert.match(run().stderr, /Incorrect launcher visibility/)
    put(companion, desktop.replaceAll('\n', '\r\n'))
    assert.match(run().stderr, /must use LF line endings/)
    rmSync(join(fixture, companion))
    assert.notEqual(run().status, 0)

    put(companion, desktop)
    assert.match(run('--appimage').stderr, /Incorrect Exec/)
    for (const name of ['KimiTerminal.desktop', 'com.kimiterminal.desktop.desktop']) {
      const source = join('linux', 'appimage', name)
      put(`usr/share/applications/${name}`, readFileSync(join(root, 'src-tauri', source)))
    }
    const appimageDesktop = readFileSync(join(fixture, 'usr/share/applications/KimiTerminal.desktop'))
    put('KimiTerminal.desktop', appimageDesktop)
    const rootIcon = readFileSync(join(root, 'src-tauri/icons/app/shared/classic-1024.png'))
    put('kimiterminal.png', rootIcon)
    put('.DirIcon', rootIcon)
    for (const executable of ['AppRun', 'AppRun.wrapped', 'usr/bin/kimiterminal']) put(executable, 'fixture executable')
    assert.equal(run('--appimage').status, 0)

    put('com.kimiterminal.desktop.desktop', desktop)
    assert.match(run('--appimage').stderr, /exactly one root desktop entry/)
    rmSync(join(fixture, 'com.kimiterminal.desktop.desktop'))
    put('KimiTerminal.desktop', Buffer.concat([appimageDesktop, Buffer.from('# stale root entry\n')]))
    assert.match(run('--appimage').stderr, /root desktop entry differs/)
    put('KimiTerminal.desktop', appimageDesktop)
    const lowResolutionIcon = readFileSync(join(root, 'src-tauri/icons/app/linux/128x128.png'))
    put('kimiterminal.png', lowResolutionIcon)
    const appimageWithCompatibilityIcon = run('--appimage')
    assert.equal(appimageWithCompatibilityIcon.status, 0, appimageWithCompatibilityIcon.stderr)
    put('.DirIcon', lowResolutionIcon)
    assert.match(run('--appimage').stderr, /AppDir icon must be 1024x1024px: \.DirIcon is 128x128/)
    put('.DirIcon', rootIcon)
    rmSync(join(fixture, 'usr/bin/kimiterminal'))
    assert.match(run('--appimage').stderr, /AppDir executable is missing/)
  } finally {
    rmSync(fixture, { recursive: true, force: true })
  }
})
