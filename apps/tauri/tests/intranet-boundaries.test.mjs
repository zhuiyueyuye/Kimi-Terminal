import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'

const source = (path) => readFileSync(new URL(path, import.meta.url), 'utf8')

test('intranet runtime has no AI modules, MCP listener or online updater', () => {
  const modules = source('../src-tauri/src/services/mod.rs')
  assert.doesNotMatch(modules, /^pub mod (ai|ai_guardrails|mcp|updates);/m)
  const runtime = source('../src-tauri/src/lib/runtime.rs')
  assert.doesNotMatch(
    runtime,
    /services::mcp::|services::updates::|commands::app_\w*(?:ai_|mcp_|monitoring|update_status|check_for_updates|download_update|install_update)/
  )
  assert.match(runtime, /commands::app_upload_file/)
  assert.match(runtime, /commands::app_download_file/)
})

test('desktop bridge no longer exposes model calls, Agent launch discovery or online updater', () => {
  const bridge = source('../src/bridge/tauri-api.ts')
  assert.doesNotMatch(
    bridge,
    /app_\w*ai_|app_get_mcp_agent_setup|app_resolve_mcp_approval|app_(?:get_update_status|check_for_updates|download_update|install_update)/
  )
  const manifest = JSON.parse(source('../package.json'))
  assert.equal(manifest.dependencies['react-markdown'], undefined)
  assert.equal(manifest.dependencies['remark-gfm'], undefined)
})
