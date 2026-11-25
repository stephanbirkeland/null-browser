// Scripted end-to-end check, run with `bun run smoke`. Drives the real window
// with synthetic key events against a local test page and exits non-zero on failure.
import { app } from 'electron'
import { writeFileSync } from 'node:fs'
import { createServer } from 'node:http'
import { join } from 'node:path'
import type { Browser } from './browser'

const PAGE = `<!doctype html><title>smoke page</title><body style="font:16px sans-serif;background:#fff">
<h1>smoke</h1><p><a id="a" href="/two">first link</a> · <a href="/three">second link</a></p>
<p><input id="box" placeholder="type here"> <button onclick="document.title='clicked'">button</button></p>
<p>needle one, needle two, needle three</p></body>`

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

export async function runSmoke(browser: Browser): Promise<void> {
  const failures: string[] = []
  const check = (name: string, ok: boolean, detail?: unknown) => {
    console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}${ok || detail === undefined ? '' : ' -> ' + JSON.stringify(detail)}`)
    if (!ok) failures.push(name)
  }
  const out = process.env.NULL_SMOKE_OUT
  const shot = async (name: string, which: 'ui' | 'page') => {
    if (!out) return
    const wc = which === 'ui' ? browser.ui.webContents : browser.activeContents()
    if (wc) writeFileSync(join(out, name + '.png'), (await wc.capturePage()).toPNG())
  }
  const until = async (pred: () => boolean, ms = 4000) => {
    const end = Date.now() + ms
    while (Date.now() < end) {
      if (pred()) return true
      await sleep(40)
    }
    return pred()
  }
  /** Send a key press to the focused page exactly as the OS would. */
  const key = async (keyCode: string, modifiers: ('shift' | 'control' | 'alt' | 'meta')[] = [], up = true) => {
    const wc = browser.ui.webContents.isFocused() ? browser.ui.webContents : browser.activeContents()!
    wc.sendInputEvent({ type: 'keyDown', keyCode, modifiers })
    if (keyCode.length === 1) wc.sendInputEvent({ type: 'char', keyCode, modifiers })
    if (up) wc.sendInputEvent({ type: 'keyUp', keyCode, modifiers })
    await sleep(60)
  }
  const tapLeader = async () => {
    const wc = browser.ui.webContents.isFocused() ? browser.ui.webContents : browser.activeContents()!
    wc.sendInputEvent({ type: 'keyDown', keyCode: 'Alt', modifiers: ['alt', 'left'] })
    wc.sendInputEvent({ type: 'keyUp', keyCode: 'Alt', modifiers: ['left'] })
    await sleep(120)
  }
  const mod: 'meta' | 'control' = process.platform === 'darwin' ? 'meta' : 'control'
  const spaceMod: 'control' | 'alt' = process.platform === 'darwin' ? 'control' : 'alt'

  const server = createServer((req, res) => {
    res.writeHead(200, { 'content-type': 'text/html' })
    res.end(PAGE.replace('smoke page', 'smoke ' + (req.url ?? '/')))
  })
  await new Promise<void>((r) => server.listen(0, '127.0.0.1', r))
  const address = server.address()
  const base = `http://127.0.0.1:${typeof address === 'object' && address ? address.port : 0}`

  try {
    await sleep(800)
    browser.openUrl(base + '/')
    check('page loads', await until(() => browser.snapshot().tabs.some((t) => t.title === 'smoke /')), browser.snapshot().tabs)
    browser.win.focus()
    browser.activeContents()?.focus()
    await sleep(300)
    await shot('1-bar', 'ui')

    // Leader by tapping Alt, then walking the tree.
    await tapLeader()
    let s = browser.snapshot()
    check('alt tap opens leader menu', s.mode === 'leader' && !!s.which && s.which.length > 5, { mode: s.mode })
    await sleep(250)
    await shot('2-which', 'ui')
    await key('T', ['shift'])
    s = browser.snapshot()
    check('group key descends', s.pending.join() === 'T' && !!s.which?.some((i) => i.label.includes('pin')), s.pending)
    await sleep(200)
    await shot('3-which-tab', 'ui')
    await key('p')
    s = browser.snapshot()
    check('command runs and menu closes', s.mode === 'normal' && s.tabs.find((t) => t.id === s.activeTab)?.pinned === true)
    await tapLeader()
    await key('Escape')
    check('escape closes leader menu', browser.snapshot().mode === 'normal')

    // Typing in a page text field is never intercepted.
    await browser.activeContents()!.executeJavaScript(`document.getElementById('box').focus()`)
    for (const ch of ['t', 'x', 'j']) await key(ch)
    const typed = await browser.activeContents()!.executeJavaScript(`document.getElementById('box').value`)
    check('plain keys reach the page', typed === 'txj', typed)
    check('typing opened no tabs', browser.snapshot().tabs.length === 1, browser.snapshot().tabs.length)
    // ...but the leader still works from inside the text field.
    await tapLeader()
    check('leader works inside a text field', browser.snapshot().mode === 'leader')
    await key('t')
    s = browser.snapshot()
    check('leader t opens a new tab with the palette', s.tabs.length === 2 && s.overlay.kind === 'palette', s.overlay)
    await sleep(300)
    await shot('4-palette', 'ui')
    await key('Escape')
    check('escape closes palette', await until(() => browser.snapshot().overlay.kind === 'none'))

    // Direct chords.
    await key('w', [mod])
    check('mod+w closes the tab', await until(() => browser.snapshot().tabs.length === 1), browser.snapshot().tabs.length)
    await key('p', [mod, 'shift'])
    check('mod+shift+p opens command palette', await until(() => browser.snapshot().overlay.kind === 'palette'))
    await sleep(300)
    await shot('5-commands', 'ui')
    await key('Escape')
    await until(() => browser.snapshot().overlay.kind === 'none')

    // Find in page.
    await key('f', [mod])
    check('mod+f opens find', await until(() => browser.snapshot().overlay.kind === 'find'))
    await sleep(200)
    for (const ch of 'needle') await key(ch)
    check('find counts matches', await until(() => browser.snapshot().find.matches === 3), browser.snapshot().find)
    await shot('6-find', 'ui')
    await key('Escape')
    await until(() => browser.snapshot().overlay.kind === 'none')

    // Link hints.
    await sleep(200)
    browser.run('hint.open')
    await sleep(400)
    check('hint mode entered', browser.snapshot().mode === 'hint')
    await shot('7-hints', 'page')
    await key('s') // only a handful of targets, so labels are one letter; "s" is the first
    check('hint follows the first link', await until(() => browser.snapshot().url.endsWith('/two')), browser.snapshot().url)
    check('hint mode left', await until(() => browser.snapshot().mode === 'normal'))

    // Hint click still lands at a non-default zoom.
    browser.run('view.zoomIn')
    browser.run('view.zoomIn')
    await sleep(300)
    browser.run('hint.open')
    await sleep(400)
    await key('f') // fourth target: the button
    check('hint clicks the button when zoomed', await until(() => browser.snapshot().tabs[0]!.title === 'clicked'), browser.snapshot().tabs[0])
    browser.run('view.zoomReset')

    // Error page: shows the failed URL, and back leaves it.
    const good = browser.snapshot().url
    browser.openUrl('http://127.0.0.1:1/dead')
    check('new tab opened for the dead URL', await until(() => browser.snapshot().tabs.length === 2))
    check(
      'error page keeps the failed URL',
      await until(() => {
        const t = browser.snapshot()
        return t.url === 'http://127.0.0.1:1/dead' && t.tabs.some((x) => x.title === 'cannot open page')
      }),
      browser.snapshot().url,
    )
    await sleep(300)
    await key('l', [mod])
    check('palette shows the failed URL, not a data URL', await until(() => {
      const o = browser.snapshot().overlay
      return o.kind === 'palette' && o.initial === 'http://127.0.0.1:1/dead'
    }), browser.snapshot().overlay)
    await key('Escape')
    await until(() => browser.snapshot().overlay.kind === 'none')
    await key('w', [mod])
    check('error tab closes', await until(() => browser.snapshot().tabs.length === 1 && browser.snapshot().url === good), browser.snapshot().url)

    // Spaces.
    await key('2', [spaceMod])
    s = browser.snapshot()
    check('space chord switches space', s.spaces.find((x) => x.active)?.n === 2, s.spaces)
    await key('Escape')
    await key('1', [spaceMod])
    s = browser.snapshot()
    check('empty space is cleaned up', s.spaces.length === 1 && s.spaces[0]!.n === 1, s.spaces)

    // Labels setting.
    browser.run('settings.labels')
    await tapLeader()
    s = browser.snapshot()
    check('labels off: menu works without a panel', s.mode === 'leader' && s.which === null && s.labels === false)
    await key('Escape')
    browser.run('settings.labels')
    browser.run('view.bar')
    await sleep(300)
    await tapLeader()
    await sleep(300)
    await shot('8-bottom', 'ui')
    await key('Escape')
  } catch (err) {
    check('smoke run completed', false, String(err))
  }
  server.close()
  console.log(failures.length ? `SMOKE FAILED: ${failures.length}` : 'SMOKE PASSED')
  app.exit(failures.length ? 1 : 0)
}
