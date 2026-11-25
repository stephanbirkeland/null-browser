// The browser's own UI: status bar, which-key panel, palette and find box.
import type { PaletteItem, PaletteMode, UiBridge, UiState } from '../shared/types'
import { displayUrl } from '../shared/url'

declare global {
  interface Window {
    nb: UiBridge
  }
}

const nb = window.nb
const SEP = ' › ' // ›

function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  cls: string,
  parent?: HTMLElement,
  text = '',
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag)
  node.className = cls
  if (text) node.textContent = text
  parent?.append(node)
  return node
}

function setText(node: HTMLElement, text: string): void {
  if (node.textContent !== text) node.textContent = text
  node.hidden = !text
}

/** True when `value` differs from what was last seen under `key`; skips needless DOM rebuilds. */
const seen = new Map<string, string>()
function changed(key: string, value: unknown): boolean {
  const json = JSON.stringify(value)
  if (seen.get(key) === json) return false
  seen.set(key, json)
  return true
}

// ---- static skeleton -------------------------------------------------------

const root = document.getElementById('root')!

const bar = el('div', 'bar', root)
const spacesEl = el('div', 'spaces', bar)
const tabsEl = el('div', 'tabs', bar)
const noticeEl = el('span', 'notice', bar) // outside .info so it survives the find box
const info = el('div', 'info', bar)
const insecureEl = el('span', 'insecure', info)
const urlEl = el('span', 'url', info)
const urlHost = el('span', 'url-host', urlEl)
const urlRest = el('span', 'url-rest', urlEl)
const flagsEl = el('span', 'flags', info)
const findEl = el('div', 'find', bar)
el('span', 'find-label', findEl, 'find')
const findInput = el('input', 'find-input', findEl)
const findCount = el('span', 'find-count', findEl)
const keysEl = el('span', 'keys', bar)

const which = el('div', 'which', root)
const whichHead = el('div', 'which-head', which)
const whichGrid = el('div', 'which-grid', which)
el('div', 'which-foot', which, 'esc close · backspace up')

const palette = el('div', 'palette', root)
const paletteLine = el('div', 'palette-line', palette)
el('span', 'palette-prompt', paletteLine, '>')
const palInput = el('input', 'palette-input', paletteLine)
const palList = el('div', 'palette-list', palette)

for (const input of [findInput, palInput]) {
  input.type = 'text'
  input.spellcheck = false
  input.autocomplete = 'off'
}
bar.hidden = which.hidden = palette.hidden = findEl.hidden = true

let state: UiState | null = null

// ---- height reporting ------------------------------------------------------

let lastHeight = -1
function reportHeight(): void {
  const h = Math.ceil(root.getBoundingClientRect().height)
  if (h === lastHeight) return
  lastHeight = h
  nb.height(h)
}
new ResizeObserver(reportHeight).observe(root)

// ---- bar -------------------------------------------------------------------

function renderBar(s: UiState): void {
  if (changed('spaces', s.spaces)) {
    spacesEl.replaceChildren(
      ...s.spaces.map((sp) => {
        const chip = el('span', sp.active ? 'space active' : 'space')
        chip.textContent = sp.name ? `${sp.n}:${sp.name}` : String(sp.n)
        chip.title = `${sp.tabs} tab${sp.tabs === 1 ? '' : 's'}`
        chip.dataset.n = String(sp.n)
        return chip
      }),
    )
  }

  if (changed('tabs', [s.tabs, s.activeTab])) {
    tabsEl.replaceChildren(
      ...s.tabs.map((t) => {
        const tab = el('span', 'tab')
        tab.classList.toggle('active', t.id === s.activeTab)
        tab.classList.toggle('loading', t.loading)
        tab.dataset.id = String(t.id)
        tab.title = t.title || t.url
        const marks =
          (t.pinned ? '▪' : '') + (t.muted ? '×' : t.audible ? '♪' : '') + (t.loading ? '…' : '')
        if (marks) el('span', 'tab-mark', tab, marks)
        el('span', 'tab-title', tab, t.title || displayUrl(t.url) || 'new tab')
        return tab
      }),
    )
  }

  tabsEl.querySelector('.tab.active')?.scrollIntoView({ inline: 'nearest', block: 'nearest' })

  setText(noticeEl, s.notice)
  noticeEl.title = s.notice
  setText(insecureEl, s.url.startsWith('http://') ? 'not secure' : '')
  // Host and path are separate so the path gives way first and the host is never cut at its end.
  const shown = displayUrl(s.url)
  const cut = /^https?:\/\//i.test(s.url) ? shown.search(/[/?#]/) : 0
  setText(urlHost, cut < 0 ? shown : shown.slice(0, cut))
  setText(urlRest, cut < 0 ? '' : shown.slice(cut))
  urlEl.hidden = !shown
  urlEl.title = s.url
  const flags = [s.bookmarked ? '★' : '', s.incognito ? 'incognito' : '', s.zoom !== 100 ? `${s.zoom}%` : '']
  setText(flagsEl, flags.filter(Boolean).join(' '))

  let keys = ''
  if (s.mode === 'leader') keys = [s.leaderLabel, ...s.pending].join(SEP) + SEP.trimEnd()
  else if (s.mode === 'hint') keys = 'link labels · esc'
  else if (s.labels) keys = `${s.leaderLabel} · keys`
  setText(keysEl, keys)
  keysEl.classList.toggle('live', s.mode !== 'normal')
}

bar.addEventListener('click', (e) => {
  const target = e.target as HTMLElement
  const tab = target.closest<HTMLElement>('[data-id]')
  const space = target.closest<HTMLElement>('[data-n]')
  if (tab) nb.selectTab(Number(tab.dataset.id))
  else if (space) nb.selectSpace(Number(space.dataset.n))
  else if (!target.closest('.find')) nb.close() // hand keyboard focus back to the page
})
tabsEl.addEventListener('auxclick', (e) => {
  const tab = (e.target as HTMLElement).closest<HTMLElement>('[data-id]')
  if (tab && e.button === 1) nb.closeTab(Number(tab.dataset.id))
})

// ---- find ------------------------------------------------------------------

const FIND_SETTLE = 250 // ms before an empty result is believed
let findSeq = -1 // -1 while the find box is closed
let findSentAt = 0
let findTimer = 0

function sendFind(forward: boolean, next: boolean): void {
  nb.find({ text: findInput.value, forward, next })
  findSentAt = performance.now()
  clearTimeout(findTimer)
  findTimer = window.setTimeout(renderFindCount, FIND_SETTLE + 10)
  renderFindCount()
}

function renderFindCount(): void {
  const f = state?.find
  let text = ''
  if (f && findInput.value) {
    if (f.matches > 0) text = `${f.active}/${f.matches}`
    else if (performance.now() - findSentAt >= FIND_SETTLE) text = 'no matches'
  }
  findCount.textContent = text
}

function renderFind(s: UiState): void {
  const open = s.overlay.kind === 'find'
  findEl.hidden = !open
  info.hidden = open
  if (s.overlay.kind !== 'find') {
    findSeq = -1
    return
  }
  if (s.overlay.seq !== findSeq) {
    findSeq = s.overlay.seq
    findInput.focus()
    findInput.select()
    // Reopened with the previous text still in the box: search for it again.
    if (findInput.value) sendFind(true, false)
  }
  renderFindCount()
}

findInput.addEventListener('input', () => sendFind(true, false))
findInput.addEventListener('keydown', (e) => {
  if (e.isComposing) return
  if (e.key === 'Enter') {
    if (findInput.value) sendFind(!e.shiftKey, true)
  } else if (e.key !== 'Tab') return // Tab is swallowed so focus cannot leave the box
  e.preventDefault()
})

// ---- which-key -------------------------------------------------------------

function renderWhich(s: UiState): void {
  which.hidden = !s.which
  if (!s.which || !changed('which', [s.which, s.leaderLabel, s.pending])) return
  whichHead.textContent = [s.leaderLabel, ...s.pending].join(SEP)
  whichGrid.replaceChildren(
    ...s.which.map((w) => {
      const item = el('div', w.group ? 'which-item group' : 'which-item')
      el('kbd', '', item, w.key)
      el('span', 'which-label', item, (w.group ? '+' : '') + w.label)
      if (w.sticky) el('span', 'which-sticky', item, '↻').title = 'menu stays open'
      return item
    }),
  )
}

which.addEventListener('click', () => nb.close())

// ---- palette ---------------------------------------------------------------

const PLACEHOLDER: Record<PaletteMode, string> = {
  open: 'search or enter address',
  tabs: 'switch tab',
  commands: 'run command',
  rename: 'space name',
}

/** The open palette; replaced with a new object every time one is (re)opened. */
let pal: { mode: PaletteMode; seq: number } | null = null
let items: PaletteItem[] = []
let sel = -1
let request = 0
/** Settles when the latest suggest call has been rendered, so Enter never submits a stale row. */
let settled: Promise<void> = Promise.resolve()

function markSelection(): void {
  Array.from(palList.children).forEach((row, i) => {
    row.classList.toggle('selected', i === sel)
    if (i === sel) row.scrollIntoView({ block: 'nearest' })
  })
}

function showItems(list: PaletteItem[], mode: PaletteMode): void {
  items = list
  sel = mode === 'open' || list.length === 0 ? -1 : 0
  palList.hidden = list.length === 0
  palList.replaceChildren(
    ...list.map((it, i) => {
      const row = el('div', 'palette-row')
      row.dataset.i = String(i)
      el('span', 'palette-kind', row, it.kind)
      el('span', 'palette-title', row, it.title)
      el('span', 'palette-detail', row, it.detail)
      return row
    }),
  )
  markSelection()
}

function query(): void {
  if (!pal) return
  const id = ++request
  const mode = pal.mode
  if (mode === 'rename') return showItems([], mode)
  settled = nb.suggest(mode, palInput.value).then(
    (list) => {
      if (id === request) showItems(list, mode)
    },
    () => {},
  )
}

function submit(item: PaletteItem | null): void {
  if (pal) nb.submit({ mode: pal.mode, text: palInput.value, item })
}

function move(delta: number): void {
  if (!pal || items.length === 0) return
  // In 'open' mode -1 (the typed text) is part of the cycle.
  const low = pal.mode === 'open' ? -1 : 0
  const span = items.length - low
  sel = low + ((((sel - low + delta) % span) + span) % span)
  markSelection()
}

function renderPalette(s: UiState): void {
  const o = s.overlay
  if (o.kind !== 'palette') {
    if (pal) {
      pal = null
      request++ // drop any response still in flight
      showItems([], 'rename')
      palInput.value = ''
    }
    palette.hidden = true
    return
  }
  palette.hidden = false
  if (pal && pal.seq === o.seq) return
  pal = { mode: o.mode, seq: o.seq }
  palInput.placeholder = PLACEHOLDER[o.mode]
  palInput.value = o.initial
  showItems([], o.mode)
  palInput.focus()
  palInput.select()
  query()
}

palInput.addEventListener('input', query)
palInput.addEventListener('keydown', (e) => {
  if (e.isComposing) return
  const ctrl = e.ctrlKey && !e.altKey && !e.metaKey
  if (e.key === 'Enter') {
    const opened = pal
    void settled.then(() => {
      if (pal === opened) submit(items[sel] ?? null)
    })
  } else if (e.key === 'ArrowDown' || (e.key === 'Tab' && !e.shiftKey) || (ctrl && e.key === 'n')) move(1)
  else if (e.key === 'ArrowUp' || e.key === 'Tab' || (ctrl && e.key === 'p')) move(-1)
  else return
  e.preventDefault()
})

palList.addEventListener('click', (e) => {
  const row = (e.target as HTMLElement).closest<HTMLElement>('[data-i]')
  const item = row ? items[Number(row.dataset.i)] : undefined
  if (item) submit(item)
})

// ---- main ------------------------------------------------------------------

// Clicking anything but an input must not take focus away from the open input.
document.addEventListener('mousedown', (e) => {
  if (!(e.target instanceof HTMLInputElement)) e.preventDefault()
})
document.addEventListener('keydown', (e) => {
  if (e.isComposing || e.key !== 'Escape' || !state) return
  if (state.overlay.kind === 'none' && !state.which) return
  e.preventDefault()
  nb.close()
})

function render(s: UiState): void {
  state = s
  root.style.setProperty('--win-h', `${s.windowHeight}px`)
  root.classList.toggle('bottom', s.bar === 'bottom')
  // A hidden bar still appears while finding, to host the find box.
  bar.hidden = s.bar === 'hidden' && s.overlay.kind !== 'find'
  renderBar(s)
  renderFind(s)
  renderWhich(s)
  renderPalette(s)
  reportHeight() // ResizeObserver does not fire for an initial height of 0
}

nb.onState(render)
nb.ready()
