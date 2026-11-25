// Bundles the main process, the two preloads and the UI into dist/.
import { cp, mkdir, rm } from 'node:fs/promises'

await rm('dist', { recursive: true, force: true })
await mkdir('dist/ui', { recursive: true })

async function bundle(entry: string, name: string, target: 'node' | 'browser', outdir: string) {
  const result = await Bun.build({
    entrypoints: [entry],
    outdir,
    target,
    format: target === 'node' ? 'cjs' : 'esm',
    external: ['electron'],
    naming: name,
    minify: false,
  })
  if (!result.success) {
    for (const log of result.logs) console.error(log)
    process.exit(1)
  }
}

await bundle('src/main/main.ts', 'main.js', 'node', 'dist')
await bundle('src/preload/tab.ts', 'preload-tab.js', 'node', 'dist')
await bundle('src/preload/ui.ts', 'preload-ui.js', 'node', 'dist')
await bundle('src/ui/ui.ts', 'ui.js', 'browser', 'dist/ui')
await cp('src/ui/index.html', 'dist/ui/index.html')
await cp('src/ui/ui.css', 'dist/ui/ui.css')
console.log('built dist/')
