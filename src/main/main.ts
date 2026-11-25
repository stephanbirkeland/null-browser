// Entry point of the main process.
import { Menu, app } from 'electron'
import { existsSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { Browser } from './browser'
import { runSmoke } from './smoke'
import { Store } from './store'

const smoke = process.env.NULL_SMOKE === '1'
const args = process.argv.slice(app.isPackaged ? 1 : 2)
const incognito = args.includes('--incognito') || args.includes('-i')
/** URLs and files named on a command line; switches and the app's own path are dropped. */
const urls = (argv: string[], cwd = process.cwd()) =>
  argv
    .filter((a) => !a.startsWith('-') && resolve(cwd, a) !== app.getAppPath())
    .map((a) => {
      if (/^[a-z][a-z0-9+.-]+:\/\//i.test(a)) return a
      const file = resolve(cwd, a)
      return existsSync(file) ? pathToFileURL(file).href : a
    })

// productName is "null"; keep the data directory unambiguous.
app.setPath('userData', process.env.NULL_BROWSER_DATA || join(app.getPath('appData'), 'null-browser'))

let browser: Browser | undefined

// Incognito and smoke runs are separate instances; otherwise reuse the running one.
const primary = incognito || smoke || app.requestSingleInstanceLock()
if (!primary) {
  app.quit()
} else {
  app.on('second-instance', (_e, argv, cwd) => {
    const extra = urls(argv.slice(1), cwd)
    for (const url of extra) browser?.openUrl(url)
    if (browser && !browser.win.isDestroyed()) {
      if (browser.win.isMinimized()) browser.win.restore()
      browser.win.focus()
    }
  })

  // Pages must never embed <webview> or get Node access.
  app.on('web-contents-created', (_e, contents) => {
    contents.on('will-attach-webview', (e) => e.preventDefault())
  })

  app.on('window-all-closed', () => app.quit())
  app.on('before-quit', () => browser?.flush())

  void app.whenReady().then(() => {
    // macOS needs an Edit menu for copy and paste to work; elsewhere no menu at all.
    Menu.setApplicationMenu(
      process.platform === 'darwin' ? Menu.buildFromTemplate([{ role: 'appMenu' }, { role: 'editMenu' }]) : null,
    )
    const store = new Store(app.getPath('userData'), !incognito)
    browser = new Browser(store, incognito, urls(args))
    if (smoke) void runSmoke(browser)
  })
}
