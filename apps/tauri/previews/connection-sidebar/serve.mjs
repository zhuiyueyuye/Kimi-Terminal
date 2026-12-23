// 本项目由 fileterm 二开而来
import { fileURLToPath } from 'node:url'
import { createServer } from 'vite'
import react from '@vitejs/plugin-react'

const directory = fileURLToPath(new URL('.', import.meta.url))
const repository = fileURLToPath(new URL('../../../../', import.meta.url))
const server = await createServer({
  configFile: false,
  root: directory,
  plugins: [react()],
  css: { transformer: 'lightningcss' },
  server: { host: '127.0.0.1', port: 5201, strictPort: true, fs: { allow: [repository] } }
})
await server.listen()
console.log('FileTerm connection sidebar preview: http://127.0.0.1:5201')
console.log(`Preview source: ${directory}`)
for (const signal of ['SIGINT', 'SIGTERM']) {
  process.on(signal, async () => {
    await server.close()
    process.exit(0)
  })
}
