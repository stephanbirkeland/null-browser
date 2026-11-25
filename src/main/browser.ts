// The browser window: spaces, tabs, key handling and every command.
import {
  BaseWindow,
  Menu,
  WebContentsView,
  app,
  clipboard,
  dialog,
  ipcMain,
  session,
  shell,
  type ContextMenuParams,
  type Input,
  type IpcMainEvent,
  type IpcMainInvokeEvent,
  type MenuItemConstructorOptions,
  type Session,
  type WebContents,
} from 'electron'
import { join } from 'node:path'
import { KeyEngine } from '../shared/engine'
import {
  COMMANDS,
  HIDDEN_COMMANDS,
  buildChords,
  buildTree,
  isCommand,
  shortcutIndex,
  whichItems,
  type Bound,
  type CommandId,
  type LeaderNode,
} from '../shared/keymap'
import { displayChord } from '../shared/keys'
import {
  IPC,
  type FindQuery,
  type HintClick,
  type HintStart,
  type Overlay,
  type PaletteItem,
  type PaletteMode,
  type PaletteSubmit,
  type UiState,
} from '../shared/types'
import { displayUrl, isNavigable, isWebUrl, resolveInput } from '../shared/url'
import type { SavedSession, Store } from './store'

// Not __dirname: the bundler replaces that with the source directory.
const DIST = join(app.getAppPath(), 'dist')
const BAR_HEIGHT = 30
const SPACE_COUNT = 9
const BLANK = 'about:blank'
const BACKGROUND = '#16161a'
const ZOOM_STEPS = [0.5, 0.67, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3]
const CLOSED_LIMIT = 50
const PALETTE_MODES: readonly string[] = ['open', 'tabs', 'commands', 'rename']

/** Permissions granted without asking. */
const ALLOWED_PERMISSIONS = new Set(['fullscreen', 'pointerLock', 'clipboard-sanitized-write', 'keyboardLock'])
/** Permissions the user is asked about, once per site and run. */
const ASKED_PERMISSIONS: Record<string, string> = {
  media: 'your camera or microphone',
  geolocation: 'your location',
  'clipboard-read': 'the clipboard',
}

interface Tab {
  id: number
  url: string
  title: string
  pinned: boolean
  muted: boolean
  audible: boolean
  loading: boolean
  /** Created lazily, the first time the tab is shown or loaded. */
  view?: WebContentsView
  /** Set while the tab shows the error page for this URL. */
  errorUrl?: string
  /** Error pages shown in this tab: data URL -> the URL that failed. */
  errorPages?: Map<string, string>
}

interface Space {
  name: string
  tabs: Tab[]
  active: number
}

function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`)
}

function words(query: string): string[] {
  return query.toLowerCase().split(/\s+/).filter(Boolean)
}

export class Browser {
  readonly win: BaseWindow
  readonly ui: WebContentsView
  private readonly ses: Session
  private readonly mac = process.platform === 'darwin'
  private spaces: Space[] = Array.from({ length: SPACE_COUNT }, () => ({ name: '', tabs: [], active: 0 }))
  private si = 0
  private nextId = 1
  private closed: { url: string; space: number }[] = []
  private shown: WebContentsView | undefined

  private engine!: KeyEngine
  private tree!: LeaderNode
  private chords!: Map<string, Bound>
  private shortcuts = new Map<string, string[]>()
  private leaderLabel = ''

  private overlay: Overlay = { kind: 'none' }
  private seq = 0
  private uiHeight = BAR_HEIGHT
  private whichVisible = false
  private whichTimer: ReturnType<typeof setTimeout> | undefined
  private find = { matches: 0, active: 0 }
  private notice = ''
  private noticeTimer: ReturnType<typeof setTimeout> | undefined
  private htmlFullscreen = false
  private updateQueued = false
  private saveTimer: ReturnType<typeof setTimeout> | undefined
  private granted = new Map<string, boolean>()
  private closing = false
  private lastBounds: SavedSession['bounds']
  /** Whether the window was fullscreen before a page asked for fullscreen. */
  private wasFullscreen = false

  constructor(
    private readonly store: Store,
    private readonly incognito: boolean,
    urls: string[],
  ) {
    // A partition without the "persist:" prefix lives in memory only.
    this.ses = session.fromPartition(incognito ? `incognito-${Date.now()}` : 'persist:web')
    this.setupSession()
    this.rebuildKeys()

    const saved = store.settings.restore ? store.loadSession() : null
    this.win = new BaseWindow({
      width: 1280,
      height: 800,
      ...(saved?.bounds ?? {}),
      minWidth: 420,
      minHeight: 300,
      backgroundColor: BACKGROUND,
      title: 'null',
    })

    this.ui = new WebContentsView({
      webPreferences: {
        preload: join(DIST, 'preload-ui.js'),
        sandbox: true,
        contextIsolation: true,
        nodeIntegration: false,
      },
    })
    this.ui.setBackgroundColor(BACKGROUND)
    this.win.contentView.addChildView(this.ui)
    const uiwc = this.ui.webContents
    uiwc.on('before-input-event', (e, input) => this.onKey(e, input, true))
    uiwc.on('will-navigate', (e) => e.preventDefault())
    uiwc.setWindowOpenHandler(() => ({ action: 'deny' }))
    uiwc.on('blur', () => {
      // Clicking the page while a palette or find box is open dismisses it.
      setTimeout(() => {
        if (!this.closing && this.overlay.kind !== 'none' && this.win.isFocused() && !uiwc.isFocused()) {
          this.closeOverlay()
        }
      }, 0)
    })
    void uiwc.loadFile(join(DIST, 'ui', 'index.html'))

    this.registerIpc()

    this.win.on('resize', () => this.layout())
    this.win.on('enter-full-screen', () => this.layout())
    this.win.on('leave-full-screen', () => this.layout())
    this.win.on('focus', () => this.focusCurrent())
    this.win.on('blur', () => this.cancelModes())
    this.win.on('close', () => {
      this.closing = true
      this.flush()
    })

    if (saved) this.restore(saved)
    for (const url of urls) this.openUrl(url)
    if (this.space.tabs.length === 0) this.addTab(BLANK)
    this.show()
  }

  // ---------------------------------------------------------------- state

  private get space(): Space {
    return this.spaces[this.si]!
  }

  /** The active tab. Every visible space holds at least one tab. */
  private get tab(): Tab {
    const s = this.space
    if (s.tabs.length === 0) this.addTab(BLANK)
    s.active = Math.max(0, Math.min(s.active, s.tabs.length - 1))
    return s.tabs[s.active]!
  }

  /** Live web contents of the active tab, if it has been created. */
  private get wc(): WebContents | undefined {
    const wc = this.tab.view?.webContents
    return wc && !wc.isDestroyed() ? wc : undefined
  }

  private locate(tab: Tab): { space: Space; si: number; index: number } | null {
    for (let si = 0; si < this.spaces.length; si++) {
      const index = this.spaces[si]!.tabs.indexOf(tab)
      if (index >= 0) return { space: this.spaces[si]!, si, index }
    }
    return null
  }

  private findTab(pred: (tab: Tab) => boolean): Tab | undefined {
    for (const s of this.spaces) {
      const t = s.tabs.find(pred)
      if (t) return t
    }
    return undefined
  }

  private rebuildKeys(): void {
    const settings = this.store.settings
    this.chords = buildChords(settings, this.mac)
    this.tree = buildTree(settings)
    this.engine = new KeyEngine(this.chords, this.tree, settings.leader, this.mac)
    const leader = settings.leader.trim().toLowerCase()
    this.leaderLabel = this.mac && leader === 'alt' ? 'opt' : this.mac && leader === 'meta' ? 'cmd' : leader
    const shown = new Map<string, Bound>()
    for (const [chord, bound] of this.chords) shown.set(displayChord(chord, this.mac), bound)
    this.shortcuts = shortcutIndex(shown, this.tree, this.leaderLabel)
  }

  // -------------------------------------------------------------- session

  private setupSession(): void {
    const ses = this.ses
    // Sites sniff for "Electron" and refuse to work; present as plain Chrome.
    ses.setUserAgent(ses.getUserAgent().replace(/\s(Electron|null-browser|null)\/\S+/gi, ''))

    ses.setPermissionCheckHandler((_wc, permission, requestingOrigin) => {
      if (ALLOWED_PERMISSIONS.has(permission)) return true
      try {
        // Electron passes a URL here ("https://a.com/"); grants are keyed by origin.
        return this.granted.get(`${new URL(requestingOrigin).origin}|${permission}`) === true
      } catch {
        return false
      }
    })
    ses.setPermissionRequestHandler((_wc, permission, callback, details) => {
      if (ALLOWED_PERMISSIONS.has(permission)) return callback(true)
      const what = ASKED_PERMISSIONS[permission]
      if (!what) return callback(false) // notifications and the rest: silently denied
      let origin: string
      try {
        origin = new URL(details.requestingUrl).origin
      } catch {
        return callback(false)
      }
      const key = `${origin}|${permission}`
      const known = this.granted.get(key)
      if (known !== undefined) return callback(known)
      void dialog
        .showMessageBox(this.win, {
          type: 'question',
          buttons: ['Deny', 'Allow'],
          defaultId: 0,
          cancelId: 0,
          message: `${origin} wants to use ${what}.`,
        })
        .then(({ response }) => {
          const ok = response === 1
          this.granted.set(key, ok)
          callback(ok)
        })
        .catch(() => callback(false))
    })

    // Electron shows a save dialog by default; just report progress in the bar.
    ses.on('will-download', (_e, item) => {
      const name = item.getFilename()
      item.once('done', (_e2, state) => {
        this.flash(state === 'completed' ? `saved ${name}` : state === 'cancelled' ? '' : `download failed: ${name}`)
      })
    })
  }

  private restore(saved: SavedSession): void {
    saved.spaces.slice(0, SPACE_COUNT).forEach((s, i) => {
      const space = this.spaces[i]!
      space.name = s.name.slice(0, 24)
      for (const t of s.tabs) {
        if (!isNavigable(t.url) || t.url === BLANK) continue
        space.tabs.push({ id: this.nextId++, url: t.url, title: t.title, pinned: t.pinned, muted: t.muted, audible: false, loading: false })
      }
      space.active = Math.max(0, Math.min(s.active, space.tabs.length - 1))
    })
    if (saved.active >= 0 && saved.active < SPACE_COUNT) this.si = saved.active
  }

  /** Write session and history to disk now. */
  flush(): void {
    clearTimeout(this.saveTimer)
    this.saveTimer = undefined
    if (this.incognito) return
    if (!this.win.isDestroyed()) this.lastBounds = this.win.getNormalBounds()
    const bounds = this.lastBounds
    this.store.saveSession({
      active: this.si,
      bounds,
      spaces: this.spaces.map((s) => {
        const kept = s.tabs.filter((t) => (t.errorUrl ?? t.url) !== BLANK)
        const activeTab = s.tabs[s.active]
        return {
          name: s.name,
          active: Math.max(0, activeTab ? kept.indexOf(activeTab) : 0),
          tabs: kept.map((t) => ({ url: t.errorUrl ?? t.url, title: t.title, pinned: t.pinned, muted: t.muted })),
        }
      }),
    })
    this.store.flushHistory()
  }

  // ----------------------------------------------------------------- tabs

  private addTab(url: string, opts: { si?: number; index?: number; activate?: boolean } = {}): Tab {
    const si = opts.si ?? this.si
    const space = this.spaces[si]!
    const tab: Tab = { id: this.nextId++, url, title: '', pinned: false, muted: false, audible: false, loading: false }
    const index = Math.min(opts.index ?? space.tabs.length, space.tabs.length)
    space.tabs.splice(index, 0, tab)
    if (opts.activate) space.active = index
    else if (space.tabs.length > 1 && index <= space.active) space.active++
    return tab
  }

  /** Open a URL in a new tab next to the active one. */
  private openTab(url: string, opts: { background?: boolean; si?: number } = {}): Tab {
    const si = opts.si ?? this.si
    const space = this.spaces[si]!
    const index = space.tabs.length === 0 ? 0 : space.active + 1
    const tab = this.addTab(url, { si, index, activate: !opts.background })
    if (opts.background) this.ensureView(tab)
    else if (si === this.si) this.show()
    this.update()
    return tab
  }

  /** Open a URL given on the command line or by a second launch. */
  openUrl(input: string): void {
    const url = resolveInput(input, this.store.settings.search)
    if (!isNavigable(url)) return
    const current = this.space.tabs[this.space.active]
    if (current && current.url === BLANK && !current.loading && !current.errorUrl) {
      // Reuse the empty tab instead of leaving it behind.
      current.url = url
      if (current.view) void current.view.webContents.loadURL(url).catch(() => {})
    } else {
      this.addTab(url, { activate: true })
    }
    if (this.shown) {
      this.show()
      if (this.win.isMinimized()) this.win.restore()
      this.win.focus()
    }
  }

  private ensureView(tab: Tab): WebContentsView {
    if (tab.view && !tab.view.webContents.isDestroyed()) return tab.view
    const view = new WebContentsView({
      webPreferences: {
        preload: join(DIST, 'preload-tab.js'),
        sandbox: true,
        contextIsolation: true,
        nodeIntegration: false,
        session: this.ses,
      },
    })
    view.setBackgroundColor(BACKGROUND)
    tab.view = view
    const wc = view.webContents
    wc.setAudioMuted(tab.muted)

    wc.on('before-input-event', (e, input) => this.onKey(e, input, false))
    wc.on('page-title-updated', (_e, title) => {
      if (tab.errorUrl) return
      tab.title = title
      this.store.setTitle(tab.url, title)
      this.update()
    })
    wc.on('did-start-loading', () => {
      tab.loading = true
      this.update()
    })
    wc.on('did-stop-loading', () => {
      tab.loading = false
      this.update()
    })
    wc.on('did-start-navigation', (details) => {
      if (details.isMainFrame && !details.isSameDocument && tab === this.tab && this.engine.mode === 'hint') {
        this.stopHints()
      }
    })
    wc.on('did-navigate', (_e, url) => {
      const failed = tab.errorPages?.get(url)
      if (failed) {
        // Our own error page, either just shown or revisited through history.
        tab.errorUrl = failed
        tab.url = failed
        tab.title = 'cannot open page'
        this.update()
        return
      }
      tab.errorUrl = undefined
      tab.url = url
      tab.title = ''
      this.store.addVisit(url, '')
      if (tab === this.tab) this.find = { matches: 0, active: 0 }
      this.update()
    })
    wc.on('did-navigate-in-page', (_e, url, isMainFrame) => {
      if (!isMainFrame) return
      tab.url = url
      this.update()
    })
    wc.on('did-fail-load', (_e, code, description, url, isMainFrame) => {
      // -3 is ERR_ABORTED: the user stopped or replaced the navigation.
      if (!isMainFrame || code === -3 || url.startsWith('data:')) return
      this.showError(tab, url, description)
    })
    wc.on('audio-state-changed', (e) => {
      tab.audible = e.audible
      this.update()
    })
    wc.on('found-in-page', (_e, result) => {
      if (tab !== this.tab) return
      this.find = { matches: result.matches, active: result.activeMatchOrdinal }
      this.update()
    })
    wc.on('context-menu', (_e, params) => this.contextMenu(tab, params))
    wc.on('enter-html-full-screen', () => this.setHtmlFullscreen(tab, true))
    wc.on('leave-html-full-screen', () => this.setHtmlFullscreen(tab, false))
    wc.on('zoom-changed', (_e, direction) => {
      if (tab === this.tab) this.zoom(direction === 'in' ? 1 : -1)
    })
    wc.on('render-process-gone', () => {
      tab.loading = false
      if (tab === this.tab) this.cancelModes()
      this.flash('page crashed, reload to recover')
    })
    wc.setWindowOpenHandler(({ url, disposition }) => {
      // Web content may only open web pages, never file:, data: or view-source:.
      if (isWebUrl(url)) {
        const where = this.locate(tab)
        // A tab the user is not looking at must not steal the view.
        const background = disposition === 'background-tab' || tab !== this.tab
        this.openTab(url, { background, si: where?.si })
      }
      return { action: 'deny' }
    })

    if (tab.url !== BLANK) void wc.loadURL(tab.url).catch(() => {})
    return view
  }

  private goBack(tab: Tab): void {
    const history = tab.view?.webContents.navigationHistory
    if (!history) return
    if (tab.errorUrl) {
      // The error page sits on top of the failed entry; plain "back" would only fail again.
      if (history.canGoToOffset(-2)) history.goToOffset(-2)
    } else if (history.canGoBack()) {
      history.goBack()
    }
  }

  private showError(tab: Tab, url: string, description: string): void {
    const wc = tab.view?.webContents
    if (!wc || wc.isDestroyed()) return
    tab.errorUrl = url
    tab.url = url
    tab.title = 'cannot open page'
    const html =
      `<!doctype html><meta charset="utf-8"><title>cannot open page</title>` +
      `<body style="background:${BACKGROUND};color:#9a9aa5;font:13px ui-monospace,Menlo,Consolas,monospace;padding:12vh 8vw">` +
      `<p style="color:#e6e6eb;font-size:15px">cannot open page</p>` +
      `<p style="word-break:break-all">${escapeHtml(url)}</p><p>${escapeHtml(description)}</p>` +
      `<p style="color:#6b6b76">reload to try again</p></body>`
    const page = 'data:text/html;charset=utf-8,' + encodeURIComponent(html)
    ;(tab.errorPages ??= new Map()).set(page, url)
    void wc.loadURL(page).catch(() => {})
    this.update()
  }

  private destroyView(tab: Tab): void {
    const view = tab.view
    if (!view) return
    tab.view = undefined
    if (this.shown === view) {
      if (!this.win.isDestroyed()) this.win.contentView.removeChildView(view)
      this.shown = undefined
    }
    if (!view.webContents.isDestroyed()) view.webContents.close()
  }

  /** Make the active tab the visible page. */
  private show(): void {
    if (this.win.isDestroyed()) return
    const view = this.ensureView(this.tab)
    if (this.shown !== view) {
      if (this.htmlFullscreen) {
        // The page that asked for fullscreen is no longer the one on screen.
        this.htmlFullscreen = false
        if (this.win.isFullScreen() !== this.wasFullscreen) this.win.setFullScreen(this.wasFullscreen)
      }
      if (this.shown) {
        if (this.overlay.kind === 'find') this.shown.webContents.stopFindInPage('clearSelection')
        this.win.contentView.removeChildView(this.shown)
      }
      // Index 0 keeps the page below the UI view.
      this.win.contentView.addChildView(view, 0)
      this.shown = view
      this.find = { matches: 0, active: 0 }
      if (this.overlay.kind === 'find') this.overlay = { kind: 'none' }
    }
    this.layout()
    this.focusCurrent()
    this.update()
  }

  private focusCurrent(): void {
    if (this.win.isDestroyed() || !this.win.isFocused()) return
    if (this.overlay.kind !== 'none') this.ui.webContents.focus()
    else this.wc?.focus()
  }

  private activate(tab: Tab): void {
    const where = this.locate(tab)
    if (!where) return
    this.cancelModes()
    where.space.active = where.index
    if (where.si !== this.si) this.goSpace(where.si)
    else this.show()
  }

  private closeTab(tab: Tab, force = false): void {
    const where = this.locate(tab)
    if (!where) return
    if (tab.pinned && !force) {
      this.flash('tab is pinned')
      return
    }
    if (tab === this.tab) this.cancelModes()
    const url = tab.errorUrl ?? tab.url
    if (url !== BLANK && !this.incognito) {
      this.closed.push({ url, space: where.si })
      if (this.closed.length > CLOSED_LIMIT) this.closed.shift()
    }
    this.destroyView(tab)
    const { space, index } = where
    space.tabs.splice(index, 1)
    if (index < space.active) space.active--
    space.active = Math.max(0, Math.min(space.active, space.tabs.length - 1))
    if (where.si === this.si) this.show() // the tab getter refills an empty space
    this.update()
  }

  private navigate(url: string): void {
    if (!isNavigable(url)) return
    const tab = this.tab
    tab.errorUrl = undefined
    tab.url = url
    const view = this.ensureView(tab)
    void view.webContents.loadURL(url).catch(() => {})
    this.update()
  }

  // --------------------------------------------------------------- spaces

  /** @param quiet do not open the palette when the space is empty. */
  private goSpace(si: number, quiet = false): void {
    if (si < 0 || si >= SPACE_COUNT) return
    if (si === this.si) {
      this.show()
      return
    }
    // The leader menu stays open so that next/previous space can be repeated.
    if (this.engine.mode === 'hint') this.stopHints()
    if (this.overlay.kind === 'find') this.wc?.stopFindInPage('keepSelection')
    if (this.overlay.kind !== 'none') this.overlay = { kind: 'none' }
    // Do not leave a lone blank tab behind in the space being left.
    const old = this.space
    if (old.tabs.length === 1 && old.tabs[0]!.url === BLANK && !old.tabs[0]!.loading) {
      this.destroyView(old.tabs[0]!)
      old.tabs = []
      old.active = 0
    }
    this.si = si
    const fresh = this.space.tabs.length === 0
    this.show()
    if (fresh && !quiet) this.openPalette('open', '')
  }

  private stepSpace(delta: number): void {
    for (let i = 1; i < SPACE_COUNT; i++) {
      const si = (this.si + delta * i + SPACE_COUNT * i) % SPACE_COUNT
      if (this.spaces[si]!.tabs.length > 0) return this.goSpace(si)
    }
    this.goSpace((this.si + delta + SPACE_COUNT) % SPACE_COUNT)
  }

  private moveTabToSpace(si: number): void {
    if (si < 0 || si >= SPACE_COUNT || si === this.si) return
    const tab = this.tab
    const from = this.space
    from.tabs.splice(from.tabs.indexOf(tab), 1)
    from.active = Math.max(0, Math.min(from.active, from.tabs.length - 1))
    const to = this.spaces[si]!
    to.tabs.push(tab)
    to.active = to.tabs.length - 1
    this.flash(`moved to space ${si + 1}`)
    this.show()
  }

  // ----------------------------------------------------------------- keys

  private onKey(event: { preventDefault(): void }, input: Input, fromUi: boolean): void {
    if (input.type !== 'keyDown' && input.type !== 'keyUp') return
    const text = fromUi && this.overlay.kind !== 'none'
    if (text && input.control && !input.meta && !input.alt && (input.code === 'KeyN' || input.code === 'KeyP')) return
    const out = this.engine.handle(
      {
        type: input.type,
        key: input.key,
        code: input.code,
        shift: input.shift,
        control: input.control,
        alt: input.alt,
        meta: input.meta,
        repeat: input.isAutoRepeat,
      },
      Date.now(),
      text,
    )
    if (out.consume) event.preventDefault()
    if (out.hintKey) this.wc?.send(IPC.hintKey, out.hintKey)
    if (out.changed) this.modeChanged()
    if (out.run) this.run(out.run.command, out.run.arg)
  }

  /** The leader menu opened, moved or closed: show or hide the labels. */
  private modeChanged(): void {
    if (this.engine.mode !== 'leader') {
      clearTimeout(this.whichTimer)
      this.whichTimer = undefined
      this.whichVisible = false
    } else if (!this.whichVisible && !this.whichTimer && this.store.settings.labels) {
      const delay = this.store.settings.labelDelay
      if (delay <= 0) {
        this.whichVisible = true
      } else {
        this.whichTimer = setTimeout(() => {
          this.whichTimer = undefined
          this.whichVisible = this.engine.mode === 'leader'
          this.layout()
          this.update()
        }, delay)
      }
    }
    this.layout()
    this.update()
  }

  /** Leave leader and hint mode. */
  private cancelModes(): void {
    const wasHint = this.engine.mode === 'hint'
    if (!this.engine.reset()) return
    if (wasHint) this.wc?.send(IPC.hintStop)
    this.modeChanged()
  }

  private startHints(newTab: boolean): void {
    const wc = this.wc
    if (!wc || this.tab.url === BLANK) return
    this.engine.enterHint()
    wc.focus()
    const payload: HintStart = { newTab }
    wc.send(IPC.hintStart, payload)
    this.modeChanged()
  }

  private stopHints(): void {
    if (this.engine.mode === 'hint') this.engine.reset()
    this.wc?.send(IPC.hintStop)
    this.modeChanged()
  }

  // ------------------------------------------------------------- overlays

  private openPalette(mode: PaletteMode, initial: string): void {
    this.cancelModes()
    if (this.overlay.kind === 'find') this.wc?.stopFindInPage('clearSelection')
    this.overlay = { kind: 'palette', mode, initial, seq: ++this.seq }
    this.layout()
    this.focusCurrent()
    this.update()
  }

  private openFind(): void {
    if (!this.wc) return
    this.cancelModes()
    this.overlay = { kind: 'find', seq: ++this.seq }
    this.find = { matches: 0, active: 0 }
    this.layout()
    this.focusCurrent()
    this.update()
  }

  private closeOverlay(): void {
    if (this.overlay.kind === 'find') {
      this.wc?.stopFindInPage('keepSelection')
      this.find = { matches: 0, active: 0 }
    }
    this.overlay = { kind: 'none' }
    this.cancelModes()
    this.layout()
    this.focusCurrent()
    this.update()
  }

  private suggest(mode: PaletteMode, query: string): PaletteItem[] {
    const q = words(query)
    const matches = (...fields: string[]) => {
      const hay = fields.join(' ').toLowerCase()
      return q.every((w) => hay.includes(w))
    }
    const tabItems = (limit: number): PaletteItem[] => {
      const out: PaletteItem[] = []
      this.spaces.forEach((s, si) => {
        for (const t of s.tabs) {
          if (out.length >= limit || t === this.tab || !matches(t.title, t.url)) continue
          out.push({
            kind: 'tab',
            title: t.title || displayUrl(t.url) || 'new tab',
            detail: `space ${si + 1}${s.name ? ':' + s.name : ''} · ${displayUrl(t.url)}`,
            value: String(t.id),
          })
        }
      })
      return out
    }
    if (mode === 'tabs') return tabItems(50)
    if (mode === 'commands') {
      const out: PaletteItem[] = []
      for (const [id, label] of Object.entries(COMMANDS)) {
        if (HIDDEN_COMMANDS.has(id) || !matches(label, id)) continue
        out.push({ kind: 'command', title: label, detail: (this.shortcuts.get(id) ?? []).join('  ·  '), value: id })
      }
      return out
    }
    if (mode === 'open' && q.length > 0) {
      const urls = this.store.search(query, 6).map(
        (r): PaletteItem => ({
          kind: 'url',
          title: r.title || displayUrl(r.url),
          detail: (r.bookmark ? 'bookmark · ' : '') + displayUrl(r.url),
          value: r.url,
        }),
      )
      return [...tabItems(3), ...urls].slice(0, 8)
    }
    return []
  }

  private submit(payload: PaletteSubmit): void {
    const { mode, text, item } = payload
    this.closeOverlay()
    if (item) {
      if (item.kind === 'tab') {
        const tab = this.findTab((t) => String(t.id) === item.value)
        if (tab) this.activate(tab)
      } else if (item.kind === 'url') {
        this.navigate(item.value)
      } else if (item.kind === 'command') {
        if (isCommand(item.value) && !HIDDEN_COMMANDS.has(item.value)) this.run(item.value)
      } else {
        this.navigate(resolveInput(item.value, this.store.settings.search))
      }
      return
    }
    if (mode === 'open' && text.trim()) {
      this.navigate(resolveInput(text, this.store.settings.search))
    } else if (mode === 'rename') {
      this.space.name = text.trim().slice(0, 24)
      this.update()
    }
  }

  private registerIpc(): void {
    const fromUi = (e: IpcMainEvent | IpcMainInvokeEvent) => e.sender === this.ui.webContents
    const on = (channel: string, fn: (...args: unknown[]) => void) => {
      ipcMain.on(channel, (e, ...args) => {
        if (fromUi(e)) fn(...args)
      })
    }
    on(IPC.ready, () => this.pushState())
    on(IPC.height, (px) => {
      if (typeof px !== 'number' || !Number.isFinite(px)) return
      const h = Math.max(0, Math.round(px))
      if (h === this.uiHeight) return
      this.uiHeight = h
      this.layout()
    })
    on(IPC.close, () => {
      if (this.overlay.kind !== 'none') this.closeOverlay()
      else {
        this.cancelModes()
        this.focusCurrent()
      }
    })
    on(IPC.submit, (raw) => {
      const p = raw as Partial<PaletteSubmit> | null
      if (!p || typeof p.text !== 'string' || typeof p.mode !== 'string' || !PALETTE_MODES.includes(p.mode)) return
      const it = p.item
      const item =
        it && typeof it.value === 'string' && typeof it.kind === 'string'
          ? { kind: it.kind, title: String(it.title ?? ''), detail: '', value: it.value }
          : null
      this.submit({ mode: p.mode, text: p.text, item })
    })
    on(IPC.find, (raw) => {
      const q = raw as Partial<FindQuery> | null
      const wc = this.wc
      if (!q || typeof q.text !== 'string' || !wc || this.overlay.kind !== 'find') return
      if (!q.text) {
        wc.stopFindInPage('clearSelection')
        this.find = { matches: 0, active: 0 }
        this.update()
        return
      }
      // Electron: findNext is true for a new search, false to step through matches.
      wc.findInPage(q.text, { forward: q.forward !== false, findNext: !q.next })
    })
    on(IPC.selectTab, (id) => {
      const tab = this.findTab((t) => t.id === id)
      if (tab) this.activate(tab)
    })
    on(IPC.closeTab, (id) => {
      const tab = this.findTab((t) => t.id === id)
      if (tab) this.closeTab(tab)
    })
    on(IPC.selectSpace, (n) => {
      if (typeof n === 'number' && Number.isInteger(n)) this.goSpace(n - 1)
    })
    ipcMain.handle(IPC.suggest, (e, mode: unknown, query: unknown) => {
      if (!fromUi(e) || typeof mode !== 'string' || typeof query !== 'string') return []
      if (!PALETTE_MODES.includes(mode)) return []
      return this.suggest(mode as PaletteMode, query.slice(0, 2000))
    })

    // From the page preload: only trusted for the active tab while hints are showing.
    ipcMain.on(IPC.hintDone, (e) => {
      if (e.sender !== this.wc || this.engine.mode !== 'hint') return
      this.engine.reset()
      this.modeChanged()
    })
    ipcMain.on(IPC.hintClick, (e, raw: unknown) => {
      const wc = this.wc
      if (!wc || e.sender !== wc || this.engine.mode !== 'hint') return
      const p = raw as Partial<HintClick> | null
      if (!p || typeof p.x !== 'number' || typeof p.y !== 'number') return
      // The page reports CSS pixels; input events are in view pixels.
      const zoom = wc.getZoomFactor()
      const x = Math.round(p.x * zoom)
      const y = Math.round(p.y * zoom)
      const size = this.shown?.getBounds()
      if (!size || !(x >= 0 && y >= 0 && x < size.width && y < size.height)) return
      // A real click: the page sees pointer events and user activation.
      wc.sendInputEvent({ type: 'mouseMove', x, y })
      wc.sendInputEvent({ type: 'mouseDown', x, y, button: 'left', clickCount: 1 })
      wc.sendInputEvent({ type: 'mouseUp', x, y, button: 'left', clickCount: 1 })
    })
    ipcMain.on(IPC.hintOpen, (e, url: unknown) => {
      if (e.sender !== this.wc || this.engine.mode !== 'hint') return
      if (typeof url === 'string' && /^https?:/i.test(url) && isNavigable(url)) {
        this.openTab(url, { background: true })
      }
    })
  }

  // ------------------------------------------------------------- commands

  run(command: CommandId, arg?: number): void {
    if (this.win.isDestroyed()) return
    const tab = this.tab
    const wc = this.wc
    const space = this.space
    switch (command) {
      case 'tab.new':
        this.openTab(BLANK)
        this.openPalette('open', '')
        break
      case 'tab.close':
        this.closeTab(tab)
        break
      case 'tab.reopen': {
        const last = this.closed.pop()
        if (!last) return this.flash('no closed tab')
        this.cancelModes()
        if (this.overlay.kind !== 'none') this.closeOverlay()
        if (last.space !== this.si) {
          // Add the tab first so the space is not empty when it is shown.
          const space = this.spaces[last.space]!
          this.addTab(last.url, { si: last.space, index: space.tabs.length, activate: true })
          this.goSpace(last.space, true)
        } else {
          this.openTab(last.url)
        }
        break
      }
      case 'tab.next':
      case 'tab.prev': {
        const n = space.tabs.length
        if (n < 2) return
        space.active = (space.active + (command === 'tab.next' ? 1 : n - 1)) % n
        this.show()
        break
      }
      case 'tab.go': {
        if (!arg) return
        // As in other browsers, 9 means the last tab.
        const index = arg >= 9 ? space.tabs.length - 1 : arg - 1
        if (index < 0 || index >= space.tabs.length) return
        this.cancelModes()
        space.active = index
        this.show()
        break
      }
      case 'tab.duplicate':
        if (tab.url !== BLANK) this.openTab(tab.errorUrl ?? tab.url)
        break
      case 'tab.pin':
        tab.pinned = !tab.pinned
        this.flash(tab.pinned ? 'pinned' : 'unpinned')
        break
      case 'tab.mute':
        tab.muted = !tab.muted
        wc?.setAudioMuted(tab.muted)
        this.flash(tab.muted ? 'muted' : 'unmuted')
        break
      case 'tab.closeOthers':
        for (const other of [...space.tabs]) {
          if (other !== tab && !other.pinned) this.closeTab(other)
        }
        break
      case 'tab.moveLeft':
      case 'tab.moveRight': {
        const i = space.active
        const j = i + (command === 'tab.moveRight' ? 1 : -1)
        if (j < 0 || j >= space.tabs.length) return
        ;[space.tabs[i], space.tabs[j]] = [space.tabs[j]!, space.tabs[i]!]
        space.active = j
        this.update()
        break
      }
      case 'tab.toSpace':
        if (arg) this.moveTabToSpace(arg - 1)
        break
      case 'nav.back':
        this.goBack(tab)
        break
      case 'nav.forward':
        if (wc?.navigationHistory.canGoForward()) wc.navigationHistory.goForward()
        break
      case 'nav.reload':
      case 'nav.hardReload':
        if (tab.errorUrl) this.navigate(tab.errorUrl)
        else if (command === 'nav.reload') wc?.reload()
        else wc?.reloadIgnoringCache()
        break
      case 'nav.stop':
        wc?.stop()
        break
      case 'nav.home':
        this.navigate(this.store.settings.home ? resolveInput(this.store.settings.home, this.store.settings.search) : BLANK)
        break
      case 'palette.open':
        this.openPalette('open', '')
        break
      case 'palette.edit':
        this.openPalette('open', tab.url === BLANK ? '' : (tab.errorUrl ?? tab.url))
        break
      case 'palette.tabs':
        this.openPalette('tabs', '')
        break
      case 'palette.commands':
        this.openPalette('commands', '')
        break
      case 'find.open':
        this.openFind()
        break
      case 'hint.open':
        this.startHints(false)
        break
      case 'hint.newtab':
        this.startHints(true)
        break
      case 'hint.stop':
        this.stopHints()
        break
      case 'overlay.close':
        this.closeOverlay()
        break
      case 'space.go':
        if (arg) this.goSpace(arg - 1)
        break
      case 'space.next':
        this.stepSpace(1)
        break
      case 'space.prev':
        this.stepSpace(-1)
        break
      case 'space.rename':
        this.openPalette('rename', space.name)
        break
      case 'view.zoomIn':
        this.zoom(1)
        break
      case 'view.zoomOut':
        this.zoom(-1)
        break
      case 'view.zoomReset':
        wc?.setZoomFactor(1)
        this.update()
        break
      case 'view.fullscreen':
        this.win.setFullScreen(!this.win.isFullScreen())
        break
      case 'view.bar': {
        const order = ['top', 'bottom', 'hidden'] as const
        const next = order[(order.indexOf(this.store.settings.bar) + 1) % order.length]!
        this.store.settings.bar = next
        this.store.saveSettings()
        this.layout()
        this.update()
        break
      }
      case 'view.devtools':
        if (wc?.isDevToolsOpened()) wc.closeDevTools()
        else wc?.openDevTools({ mode: 'detach' })
        break
      case 'view.source':
        if (/^https?:/.test(tab.url)) this.openTab('view-source:' + tab.url)
        break
      case 'page.print':
        wc?.print()
        break
      case 'url.copy':
        clipboard.writeText(tab.errorUrl ?? tab.url)
        this.flash('copied URL')
        break
      case 'url.paste':
        void Promise.resolve(clipboard.readText()).then((raw) => {
          const text = raw.trim()
          if (text && !this.win.isDestroyed()) this.navigate(resolveInput(text, this.store.settings.search))
        })
        break
      case 'bookmark.toggle':
        if (!/^https?:/.test(tab.url)) return
        if (this.incognito) return this.flash('no bookmarks in incognito')
        this.flash(this.store.toggleBookmark(tab.url, tab.title) ? 'bookmarked' : 'bookmark removed')
        break
      case 'settings.labels':
        this.store.settings.labels = !this.store.settings.labels
        this.store.saveSettings()
        this.flash(`key labels ${this.store.settings.labels ? 'on' : 'off'}`)
        break
      case 'settings.edit':
        void shell.openPath(this.store.settingsPath)
        break
      case 'settings.reload':
        this.reloadSettings()
        break
      case 'app.quit':
        app.quit()
        break
    }
  }

  private reloadSettings(): void {
    this.cancelModes()
    this.store.loadSettings()
    this.rebuildKeys()
    this.layout()
    this.flash('settings reloaded')
  }

  /** The search URL for a query, never interpreting it as an address. */
  private searchUrl(query: string): string {
    const search = this.store.settings.search
    const q = encodeURIComponent(query.toWellFormed())
    return search.includes('%s') ? search.replace('%s', () => q) : search + q
  }

  private zoom(direction: 1 | -1): void {
    const wc = this.wc
    if (!wc) return
    const current = wc.getZoomFactor()
    const next =
      direction > 0
        ? ZOOM_STEPS.find((z) => z > current + 0.01)
        : [...ZOOM_STEPS].reverse().find((z) => z < current - 0.01)
    if (next === undefined) return
    wc.setZoomFactor(next)
    this.update()
  }

  private setHtmlFullscreen(tab: Tab, on: boolean): void {
    if (tab !== this.tab || on === this.htmlFullscreen) return
    if (on) this.wasFullscreen = this.win.isFullScreen()
    this.htmlFullscreen = on
    const want = on || this.wasFullscreen
    if (this.win.isFullScreen() !== want) this.win.setFullScreen(want)
    this.layout()
  }

  private contextMenu(tab: Tab, p: ContextMenuParams): void {
    const wc = tab.view?.webContents
    if (!wc || wc.isDestroyed() || tab !== this.tab) return
    const items: MenuItemConstructorOptions[] = []
    const link = p.linkURL
    if (link && isWebUrl(link)) {
      items.push(
        { label: 'Open link in new tab', click: () => this.openTab(link, { background: true }) },
        { label: 'Copy link', click: () => clipboard.writeText(link) },
        { type: 'separator' },
      )
    }
    if (p.mediaType === 'image' && p.srcURL) {
      const src = p.srcURL
      if (isWebUrl(src)) items.push({ label: 'Open image in new tab', click: () => this.openTab(src, { background: true }) })
      items.push(
        { label: 'Copy image', click: () => wc.copyImageAt(p.x, p.y) },
        { label: 'Copy image address', click: () => clipboard.writeText(src) },
        { type: 'separator' },
      )
    }
    if (p.isEditable) {
      items.push({ role: 'cut' }, { role: 'copy' }, { role: 'paste' }, { role: 'selectAll' }, { type: 'separator' })
    } else if (p.selectionText.trim()) {
      const selection = p.selectionText.trim()
      const short = selection.length > 30 ? selection.slice(0, 30) + '…' : selection
      items.push(
        { role: 'copy' },
        {
          label: `Search for "${short}"`,
          click: () => this.openTab(this.searchUrl(selection.replace(/\s+/g, ' '))),
        },
        { type: 'separator' },
      )
    }
    items.push(
      { label: 'Back', enabled: wc.navigationHistory.canGoBack(), click: () => this.goBack(tab) },
      { label: 'Forward', enabled: wc.navigationHistory.canGoForward(), click: () => wc.navigationHistory.goForward() },
      { label: 'Reload', click: () => wc.reload() },
      { type: 'separator' },
      { label: 'Inspect', click: () => wc.inspectElement(p.x, p.y) },
    )
    Menu.buildFromTemplate(items).popup({ window: this.win })
  }

  // --------------------------------------------------------------- layout

  private layout(): void {
    if (this.win.isDestroyed()) return
    const { width, height } = this.win.getContentBounds()
    const bar = this.store.settings.bar
    const barHeight = bar === 'hidden' || this.htmlFullscreen ? 0 : BAR_HEIGHT
    const expanded =
      this.overlay.kind === 'palette' || this.whichVisible || (this.overlay.kind === 'find' && barHeight === 0)
    // The UI reports the height it needs; until it has, fall back to the bar.
    const uiHeight = expanded ? Math.min(height, Math.max(this.uiHeight, barHeight, 1)) : barHeight
    const bottom = bar === 'bottom'
    this.ui.setVisible(uiHeight > 0 || expanded)
    this.ui.setBounds({ x: 0, y: bottom ? height - uiHeight : 0, width, height: uiHeight })
    this.shown?.setBounds({
      x: 0,
      y: bottom ? 0 : barHeight,
      width,
      height: Math.max(0, height - barHeight),
    })
  }

  private flash(message: string): void {
    clearTimeout(this.noticeTimer)
    this.notice = message
    this.noticeTimer = message
      ? setTimeout(() => {
          this.notice = ''
          this.update()
        }, 2500)
      : undefined
    this.update()
  }

  /** Schedule a UI refresh and a session save. Cheap to call repeatedly. */
  private update(): void {
    if (this.updateQueued) return
    this.updateQueued = true
    setImmediate(() => {
      this.updateQueued = false
      if (this.closing || this.win.isDestroyed()) return
      this.pushState()
      this.saveTimer ??= setTimeout(() => this.flush(), 1000)
    })
  }

  private pushState(): void {
    const uiwc = this.ui.webContents
    if (uiwc.isDestroyed()) return
    const tab = this.tab
    uiwc.send(IPC.state, this.snapshot())
    this.win.setTitle(`${tab.title || displayUrl(tab.url) || 'new tab'} · null`)
  }

  /** Web contents of the active tab (used by the smoke test). */
  activeContents(): WebContents | undefined {
    return this.wc
  }

  /** Everything the UI needs to draw itself. */
  snapshot(): UiState {
    const tab = this.tab
    const wc = this.wc
    return {
      spaces: this.spaces
        .map((s, i) => ({ n: i + 1, name: s.name, tabs: s.tabs.length, active: i === this.si }))
        .filter((s) => s.tabs > 0 || s.active),
      tabs: this.space.tabs.map((t) => ({
        id: t.id,
        title: t.title,
        url: t.url,
        pinned: t.pinned,
        muted: t.muted,
        audible: t.audible,
        loading: t.loading,
      })),
      activeTab: tab.id,
      url: tab.url,
      loading: tab.loading,
      zoom: wc ? Math.round(wc.getZoomFactor() * 100) : 100,
      bookmarked: this.store.isBookmarked(tab.url),
      incognito: this.incognito,
      bar: this.store.settings.bar,
      labels: this.store.settings.labels,
      leaderLabel: this.leaderLabel,
      mode: this.engine.mode,
      pending: [...this.engine.path],
      which: this.whichVisible ? whichItems(this.engine.node()) : null,
      overlay: this.overlay,
      find: this.find,
      notice: this.notice,
      windowHeight: this.win.getContentBounds().height,
    }
  }
}
