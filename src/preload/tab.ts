// Preload for web page tabs: keyboard link hints. Exposes nothing to the page.
import { ipcRenderer } from 'electron'
import { IPC, type HintClick, type HintStart } from '../shared/types'

const ALPHABET = 'sadfjklewcmpgh'
const MAX_HINTS = 500
const SEMANTIC =
  'a[href], area[href], button, input:not([type=hidden]), textarea, select, summary, ' +
  '[role=button], [role=link], [role=tab], [role=menuitem], [role=menuitemcheckbox], [role=menuitemradio], ' +
  '[role=checkbox], [role=radio], [role=switch], [role=option], [role=combobox], ' +
  '[contenteditable=""], [contenteditable=true], [contenteditable=plaintext-only]'
/** Wrappers that are only presumably clickable; they yield to a labelled descendant. */
const GENERIC = '[onclick], [tabindex]:not([tabindex="-1"])'
/** Input types that are activated by a click rather than by focusing them. */
const CLICK_INPUTS = new Set(['checkbox', 'radio', 'button', 'submit', 'reset', 'file', 'image', 'color'])

interface Box {
  left: number
  top: number
  right: number
  bottom: number
}
interface Candidate {
  box: Box
  /** Viewport point verified to hit the element. */
  point: HintClick
  generic: boolean
}
interface Hint {
  el: Element
  point: HintClick
  label: string
  node: HTMLElement
  chars: HTMLElement[]
}

const near = (a: number, b: number, tolerance: number): boolean => Math.abs(a - b) < tolerance

/** The image an <area> belongs to; areas have no boxes of their own. */
function areaImage(area: HTMLAreaElement): HTMLImageElement | null {
  const name = area.closest('map')?.name
  return name ? document.querySelector<HTMLImageElement>(`img[usemap="#${CSS.escape(name)}"]`) : null
}

function areaRects(area: HTMLAreaElement): DOMRect[] {
  const img = areaImage(area)
  if (!img) return []
  const r = img.getBoundingClientRect()
  const c = area.coords.split(',').map(Number)
  if (area.shape.toLowerCase() === 'default' || c.length < 3 || c.some(Number.isNaN)) return [r]
  // Bounding box: circle is x,y,radius; rect and poly are x,y pairs.
  const circle = c.length === 3
  const xs = circle ? [c[0] - c[2], c[0] + c[2]] : c.filter((_, i) => i % 2 === 0)
  const ys = circle ? [c[1] - c[2], c[1] + c[2]] : c.filter((_, i) => i % 2 === 1)
  const x = Math.min(...xs)
  const y = Math.min(...ys)
  return [new DOMRect(r.left + x, r.top + y, Math.max(...xs) - x, Math.max(...ys) - y)]
}

function rectsOf(el: Element): DOMRect[] {
  if (el instanceof HTMLAreaElement) return areaRects(el)
  const sized = (r: DOMRect): boolean => r.width >= 1 && r.height >= 1
  const own = [...el.getClientRects()].filter(sized)
  // An inline anchor around a block or floated child has no box of its own.
  if (own.length === 0 && el instanceof HTMLAnchorElement && el.firstElementChild) {
    return [...el.firstElementChild.getClientRects()].filter(sized)
  }
  return own
}

/** First rect that is inside the viewport, clipped to it. */
function visibleBox(el: Element, vw: number, vh: number): Box | null {
  for (const r of rectsOf(el)) {
    if (r.bottom <= 0 || r.right <= 0 || r.top >= vh || r.left >= vw) continue
    return { left: Math.max(r.left, 0), top: Math.max(r.top, 0), right: Math.min(r.right, vw), bottom: Math.min(r.bottom, vh) }
  }
  return null
}

function isShown(el: Element): boolean {
  const target = el instanceof HTMLAreaElement ? areaImage(el) ?? el : el
  if (typeof target.checkVisibility === 'function') {
    // Unlike computed style, this also sees opacity:0 / visibility:hidden on ancestors.
    return target.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true })
  }
  const cs = getComputedStyle(target)
  return cs.visibility === 'visible' && cs.display !== 'none' && Number(cs.opacity) !== 0
}

/** Would a real click at this point reach el? */
function hits(el: Element, p: HintClick): boolean {
  const hit = document.elementFromPoint(p.x, p.y)
  if (!hit) return false
  if (hit === el || el.contains(hit)) return true
  if (el instanceof HTMLAreaElement) return hit === areaImage(el)
  // A control's own label forwards the click to it.
  const label = hit.closest('label')
  return label instanceof HTMLLabelElement && label.control === el
}

/** An integer viewport point inside the box that hits el, or null if el is covered. */
function clickPoint(el: Element, b: Box): HintClick | null {
  const points: HintClick[] = [
    { x: Math.floor((b.left + b.right) / 2), y: Math.floor((b.top + b.bottom) / 2) },
    { x: Math.floor(Math.min(b.left + 3, b.right - 0.5)), y: Math.floor(Math.min(b.top + 3, b.bottom - 0.5)) },
  ]
  return points.find((p) => hits(el, p)) ?? null
}

function collect(): (Candidate & { el: Element })[] {
  const vw = window.innerWidth
  const vh = window.innerHeight
  const kept = new Map<Element, Candidate>()
  const consider = (el: Element): void => {
    if (kept.size >= MAX_HINTS || kept.has(el)) return
    if (el.matches(':disabled') || el.getAttribute('aria-disabled') === 'true') return
    const box = visibleBox(el, vw, vh)
    if (!box || !isShown(el)) return
    const point = clickPoint(el, box)
    if (!point) return
    for (let p = el.parentElement; p; p = p.parentElement) {
      const c = kept.get(p)
      if (!c) continue
      const sameCorner = near(c.box.left, box.left, 8) && near(c.box.top, box.top, 8)
      if (c.generic) {
        // The wrapper's label would sit on top of this one; the descendant wins.
        if (sameCorner) kept.delete(p)
      } else if (
        // e.g. a span[tabindex] filling an anchor or button that already has a hint.
        p.matches('a, button, [role=button], [role=link]') && sameCorner &&
        near(c.box.right, box.right, 4) && near(c.box.bottom, box.bottom, 4)
      ) {
        return
      }
    }
    kept.set(el, { box, point, generic: !el.matches(SEMANTIC) })
  }
  document.querySelectorAll(`${SEMANTIC}, ${GENERIC}`).forEach(consider)
  // Styled checkboxes and toggles: the real input is hidden, its label is the target.
  for (const label of document.querySelectorAll('label')) {
    if (label.control && !kept.has(label.control) && !label.control.matches(':disabled')) consider(label)
  }
  return [...kept]
    .map(([el, c]) => ({ el, ...c }))
    .sort((a, b) => a.box.top - b.box.top || a.box.left - b.box.left)
}

function init(): void {
  let active = false
  let newTab = false
  let typed = ''
  let hints: Hint[] = []
  let host: HTMLElement | null = null
  let watcher: MutationObserver | null = null

  const send = (channel: string, ...args: unknown[]): void => {
    try {
      ipcRenderer.send(channel, ...args)
    } catch {
      // The frame is going away; nothing to tell.
    }
  }

  const render = (items: (Candidate & { el: Element })[]): void => {
    let len = 1
    for (let cap = ALPHABET.length; cap < items.length; cap *= ALPHABET.length) len++
    // Styles are set through CSSOM only: page CSPs block <style> and style attributes.
    const el = document.createElement('div')
    const css: Record<string, string> = {
      all: 'initial',
      display: 'block',
      position: 'fixed',
      inset: '0',
      width: 'auto',
      height: 'auto',
      'z-index': '2147483647',
      'pointer-events': 'none',
      // Neutralise the UA popover styles as well.
      margin: '0',
      border: 'none',
      padding: '0',
      background: 'transparent',
      overflow: 'visible',
    }
    for (const [prop, value] of Object.entries(css)) el.style.setProperty(prop, value, 'important')
    const root = el.attachShadow({ mode: 'closed' })
    const maxLeft = window.innerWidth - (len * 7 + 9)
    const maxTop = window.innerHeight - 16
    hints = items.map(({ el: target, box, point }, i) => {
      let label = ''
      for (let j = 0, n = i; j < len; j++, n = Math.floor(n / ALPHABET.length)) {
        label = ALPHABET[n % ALPHABET.length] + label
      }
      const node = document.createElement('div')
      Object.assign(node.style, {
        position: 'absolute',
        left: `${Math.max(0, Math.min(box.left, maxLeft))}px`,
        top: `${Math.max(0, Math.min(box.top, maxTop))}px`,
        font: 'bold 11px/14px ui-monospace, Menlo, Consolas, monospace',
        textTransform: 'uppercase',
        whiteSpace: 'nowrap',
        color: '#1b1b1b',
        background: '#ffd75f',
        border: '1px solid #b58900',
        borderRadius: '2px',
        padding: '0 3px',
        boxSizing: 'border-box',
      })
      const chars = [...label].map((c) => {
        const span = document.createElement('span')
        span.textContent = c
        return node.appendChild(span)
      })
      root.appendChild(node)
      return { el: target, point, label, node, chars }
    })
    host = el
    document.documentElement.appendChild(el)
    try {
      // Top layer, so labels are above modal dialogs, popovers and fullscreen elements.
      if (typeof el.showPopover === 'function') {
        el.popover = 'manual'
        el.showPopover()
      }
    } catch {
      // Still rendered, just not in the top layer.
    }
  }

  const update = (): void => {
    for (const h of hints) {
      h.node.style.display = h.label.startsWith(typed) ? 'block' : 'none'
      h.chars.forEach((c, i) => (c.style.opacity = i < typed.length ? '0.4' : '1'))
    }
  }

  // Only trusted events end hint mode, so a page cannot dismiss hints by dispatching them.
  const onEnd = (e: Event): void => {
    if (e.isTrusted) finish()
  }
  const onScroll = (e: Event): void => {
    if (!e.isTrusted) return
    const t = e.target
    // The viewport, or a scroller that moves a labelled element; not an unrelated carousel.
    if (!(t instanceof Element) || hints.some((h) => t.contains(h.el))) finish()
  }
  const onVisibility = (e: Event): void => {
    if (e.isTrusted && document.visibilityState === 'hidden') finish()
  }

  /** Remove labels and listeners without telling main. */
  const teardown = (): void => {
    active = false
    typed = ''
    hints = []
    const el = host
    host = null
    try {
      watcher?.disconnect()
      window.removeEventListener('scroll', onScroll, true)
      window.removeEventListener('resize', onEnd)
      window.removeEventListener('pagehide', onEnd)
      document.removeEventListener('visibilitychange', onVisibility)
    } catch {
      // Ignore: the document may be gone.
    }
    watcher = null
    try {
      if (el?.isConnected && el.matches(':popover-open')) el.hidePopover()
    } catch {
      // Removing it below takes it out of the top layer anyway.
    }
    try {
      el?.remove()
    } catch {
      // Ignore.
    }
  }

  /** End hint mode from this side; reports to main exactly once. */
  function finish(): void {
    if (!active) return
    teardown()
    send(IPC.hintDone)
  }

  const start = (payload: HintStart | undefined): void => {
    teardown()
    active = true
    newTab = !!payload?.newTab
    try {
      const items = document.documentElement ? collect() : []
      if (items.length === 0) return finish()
      render(items)
      window.addEventListener('scroll', onScroll, { capture: true, passive: true })
      window.addEventListener('resize', onEnd)
      window.addEventListener('pagehide', onEnd)
      document.addEventListener('visibilitychange', onVisibility)
      // If the page removes the host, the labels are gone: do not stay in hint mode.
      watcher = new MutationObserver(() => {
        if (host && !host.isConnected) finish()
      })
      watcher.observe(document.documentElement, { childList: true })
    } catch {
      finish()
    }
  }

  /** Runs after the labels are removed, so the overlay cannot be in the way. */
  const activate = (el: Element, point: HintClick): void => {
    const textLike =
      el instanceof HTMLTextAreaElement ||
      el instanceof HTMLSelectElement ||
      (el instanceof HTMLInputElement && !CLICK_INPUTS.has(el.type)) ||
      (el instanceof HTMLElement && el.isContentEditable)
    if (textLike) return (el as HTMLElement).focus()
    if (newTab) {
      // getAttribute + URL also covers SVG anchors, whose .href is not a string.
      const href = el.closest('a[href], area[href]')?.getAttribute('href')
      const url = href ? new URL(href, document.baseURI) : null
      if (url && (url.protocol === 'http:' || url.protocol === 'https:')) return send(IPC.hintOpen, url.href)
    }
    // Main turns this into a real mouse click: trusted, with pointer events and user activation.
    if (hits(el, point)) return send(IPC.hintClick, point)
    if (el instanceof HTMLElement) {
      el.focus({ preventScroll: true })
      el.click()
    } else {
      el.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window }))
    }
  }

  const onKey = (key: unknown): void => {
    if (!active || typeof key !== 'string') return
    if (key === 'Backspace') {
      typed = typed.slice(0, -1)
      return update()
    }
    if (key.length !== 1) return
    const next = typed + key.toLowerCase()
    const matches = hints.filter((h) => h.label.startsWith(next))
    if (matches.length === 0) return finish()
    typed = next
    if (matches[0].label !== typed) return update()
    // Labels are fixed length, so a full match is unique. Clean up before acting.
    const { el, point } = matches[0]
    teardown()
    try {
      activate(el, point)
    } catch {
      // Never throw into the page.
    }
    send(IPC.hintDone)
  }

  const safe = <A extends unknown[]>(fn: (...args: A) => void) => (_e: unknown, ...args: A): void => {
    try {
      fn(...args)
    } catch {
      finish()
    }
  }
  ipcRenderer.on(IPC.hintStart, safe(start))
  ipcRenderer.on(IPC.hintKey, safe(onKey))
  ipcRenderer.on(IPC.hintStop, safe(teardown))
}

// The preload may also be loaded in subframes; hints are main-frame only.
try {
  if (window.top === window) init()
} catch {
  // Never throw into the page.
}
