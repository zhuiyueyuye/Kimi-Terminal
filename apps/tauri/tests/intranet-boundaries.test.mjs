// 本项目由 fileterm 二开而来
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const source = (path) => readFileSync(new URL(path, import.meta.url), 'utf8')

test('intranet runtime has no AI modules, MCP listener or automatic updater task', () => {
  const modules = source('../src-tauri/src/services/mod.rs')
  assert.doesNotMatch(modules, /^pub mod (ai|ai_guardrails|mcp);/m)
  const runtime = source('../src-tauri/src/lib/runtime.rs')
  assert.doesNotMatch(runtime, /services::mcp::|commands::app_\w*(?:ai_|mcp_|monitoring)/)
  assert.doesNotMatch(runtime, /services::updates::check/)
  assert.match(runtime, /commands::app_check_for_updates/)
  assert.match(runtime, /commands::app_upload_file/)
  assert.match(runtime, /commands::app_download_file/)
})

test('desktop bridge no longer exposes model calls or Agent launch discovery', () => {
  const bridge = source('../src/bridge/tauri-api.ts')
  assert.doesNotMatch(bridge, /app_\w*ai_|app_get_mcp_agent_setup|app_resolve_mcp_approval/)
  const manifest = JSON.parse(source('../package.json'))
  assert.equal(manifest.dependencies['react-markdown'], undefined)
  assert.equal(manifest.dependencies['remark-gfm'], undefined)
})
