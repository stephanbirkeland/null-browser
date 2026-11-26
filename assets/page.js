// null: injected into the main frame of every web view before any page script (see PROTOCOL.md).
// The host wraps this file as `(() => { const CFG = <json>; ... })();`.
//
// This runs in the page's own JavaScript world, so the page may later patch any built-in.
// Rules kept throughout: no globals; everything the key path needs is captured right here;
// CFG.out only ever appears in plain string concatenation handed to the captured `post`.
// Main frame only: a page can prepare a subframe's globals before this script runs there,
// so the secret must never be used in one.
if (window.top === window && window.ipc && typeof window.ipc.postMessage === 'function') {
  const OUT = CFG.out
  const IN = CFG.in
  const TOP = window.top === window
  /** Link hints, URL reporting and find: real pages, main frame only. */
  const MAIN = TOP && !CFG.ui

  // ---- pristine references ------------------------------------------------------------
  const call = Function.prototype.call
  /** method -> plain function taking `this` first; immune to later patching of .call. */
  const uncurry = (f) => call.bind(f)
  const gopd = Object.getOwnPropertyDescriptor
  const protoOf = Object.getPrototypeOf
  const create = Object.create
  const apply = Reflect.apply
  const parse = JSON.parse
  /** A captured prototype getter, so a page cannot lie about e.g. KeyboardEvent#key. */
  const getter = (ctor, name) => {
    for (let p = ctor && ctor.prototype; p; p = protoOf(p)) {
      const d = gopd(p, name)
      if (d) return d.get ? uncurry(d.get) : (o) => o[name]
    }
    return (o) => o[name]
  }
  const KE = window.KeyboardEvent
  const keyOf = getter(KE, 'key')
  const codeOf = getter(KE, 'code')
  const repeatOf = getter(KE, 'repeat')
  const shiftOf = getter(KE, 'shiftKey')
  const ctrlOf = getter(KE, 'ctrlKey')
  const altOf = getter(KE, 'altKey')
  const metaOf = getter(KE, 'metaKey')
  const composingOf = getter(KE, 'isComposing')
  const keyCodeOf = getter(KE, 'keyCode')
  const timeOf = getter(window.Event, 'timeStamp')
  const targetOf = getter(window.Event, 'target')
  const detailOf = getter(window.CustomEvent, 'detail')
  const EP = window.Event && window.Event.prototype
  const preventDefault = uncurry(EP && EP.preventDefault)
  const stopNow = uncurry(EP && EP.stopImmediatePropagation)
  const upper = uncurry(String.prototype.toUpperCase)
  const lower = uncurry(String.prototype.toLowerCase)
  const slice = uncurry(String.prototype.slice)
  const on = window.addEventListener.bind(window)
  const off = window.removeEventListener.bind(window)
  const Observer = window.MutationObserver

  // wry's window.ipc.postMessage looks up window.webkit / window.chrome on every call, which
  // a page could replace to read our messages. Bind the native handler itself instead.
  let post
  try {
    const wk = window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.ipc
    const wv = window.chrome && window.chrome.webview
    if (wk && typeof wk.postMessage === 'function') post = wk.postMessage.bind(wk)
    else if (wv && typeof wv.postMessage === 'function') post = wv.postMessage.bind(wv)
  } catch (_) {}
  if (!post) post = window.ipc.postMessage.bind(window.ipc)
  const send = (message) => {
    try {
      post(message)
    } catch (_) {}
  }
  const swallow = (e) => {
    preventDefault(e)
    stopNow(e)
  }
  /** Null-prototype lookup table: "constructor" must not hit Object.prototype. */
  const table = (entries) => Object.assign(create(null), entries)

  // ---- key capture (all frames) -------------------------------------------------------
  // Mirrors chordCandidates / isModifierKey in src/shared/keys.ts. Keep them in sync.
  const MODIFIER_KEYS = table({ Shift: 1, Control: 1, Alt: 1, Meta: 1, AltGraph: 1, CapsLock: 1, Fn: 1, Dead: 1 })
  const KEY_NAMES = table({
    ' ': 'Space', '+': 'Plus', ArrowLeft: 'Left', ArrowRight: 'Right', ArrowUp: 'Up', ArrowDown: 'Down',
    Esc: 'Escape', Return: 'Enter',
  })
  const CODE_NAMES = table({ BracketLeft: '[', BracketRight: ']' })
  const TAP_MS = 350

  let chords = create(null)
  let tapCode = ''
  let leaderChord = ''
  let capture = false
  let tapAt = -1 // timeStamp of a clean leader key-down, or -1
  let lastCode = '' // code of the last consumed key-down, until its key-up
  let held = create(null) // consumed codes whose key-up is still due
  let pressDue = false // swallow the keypress of the consumed key-down

  const configure = (cfg) => {
    const next = create(null)
    const list = cfg && cfg.chords
    if (list) for (let i = 0; i < list.length; i++) if (typeof list[i] === 'string') next[list[i]] = true
    const leader = cfg && cfg.leader
    chords = next
    tapCode = leader && typeof leader.tap === 'string' ? leader.tap : ''
    leaderChord = leader && typeof leader.chord === 'string' ? leader.chord : ''
    tapAt = -1
  }
  configure(CFG)

  /** Up to two canonical chords for a key-down: the produced key, then the physical key. */
  const candidates = (k, code, shift, ctrl, alt, meta) => {
    const bare = (ctrl ? 'Ctrl+' : '') + (alt ? 'Alt+' : '')
    const tail = meta ? 'Meta+' : ''
    const pre = bare + (shift ? 'Shift+' : '') + tail
    let a = ''
    if (k.length === 1) {
      if (lower(k) !== upper(k)) a = pre + upper(k)
      else if (k === ' ') a = pre + 'Space'
      // Shift is already part of a symbol such as "?" or "+".
      else a = bare + tail + (KEY_NAMES[k] || k)
    } else if (k && !MODIFIER_KEYS[k]) {
      a = pre + (KEY_NAMES[k] || k)
    }
    // Physical fallback, only when the produced character says nothing useful.
    const ascii = k.length === 1 && k >= '!' && k <= '~'
    const alnum = k.length === 1 && ((k >= 'a' && k <= 'z') || (k >= 'A' && k <= 'Z') || (k >= '0' && k <= '9'))
    const end = code.length ? code[code.length - 1] : ''
    const letter = code.length === 4 && 'Key' + end === code && end >= 'A' && end <= 'Z'
    const digit = code.length === 6 && 'Digit' + end === code && end >= '0' && end <= '9'
    const physical = letter ? (ascii ? '' : end) : alnum ? '' : digit ? end : CODE_NAMES[code] || ''
    const b = physical && pre + physical !== a ? pre + physical : ''
    return { a, b }
  }

  /** True when no modifier other than the tapped one itself is down. */
  const tapIsClean = (shift, ctrl, alt, meta) => {
    const c = tapCode
    return (
      (!shift || c === 'ShiftLeft' || c === 'ShiftRight') &&
      (!ctrl || c === 'ControlLeft' || c === 'ControlRight') &&
      (!alt || c === 'AltLeft' || c === 'AltRight') &&
      (!meta || c === 'MetaLeft' || c === 'MetaRight' || c === 'OSLeft' || c === 'OSRight')
    )
  }

  const onLeader = () => {
    send(OUT + '|leader')
    // Capture at once, so fast typing after the leader cannot leak into the page.
    if (!CFG.ui) capture = true
  }

  const consume = (e, code) => {
    swallow(e)
    lastCode = code
    held[code] = true
    pressDue = true
  }

  // Registered first, in the capture phase on window: nothing in the page runs before these.
  on('keydown', (e) => {
    if (!e.isTrusted) return
    const code = '' + codeOf(e)
    const key = '' + keyOf(e)
    const repeat = !!repeatOf(e)
    const shift = !!shiftOf(e)
    const ctrl = !!ctrlOf(e)
    const alt = !!altOf(e)
    const meta = !!metaOf(e)
    if (tapCode && code === tapCode) {
      // The leader modifier itself is never consumed; a tap completes on its key-up.
      if (!repeat) tapAt = tapIsClean(shift, ctrl, alt, meta) ? timeOf(e) : -1
      return
    }
    tapAt = -1
    if (composingOf(e) || keyCodeOf(e) === 229) return // IME composition
    const c = candidates(key, code, shift, ctrl, alt, meta)
    if (leaderChord && !repeat && (c.a === leaderChord || c.b === leaderChord)) {
      consume(e, code)
      return onLeader()
    }
    const bound = (c.a !== '' && chords[c.a] === true) || (c.b !== '' && chords[c.b] === true)
    // A dead key can still be a bound chord through its physical reading (Option+E on macOS).
    if (!bound && MODIFIER_KEYS[key]) return
    if (bound || capture) {
      consume(e, code)
      send(
        OUT + '|k|' + (shift ? '1' : '0') + (ctrl ? '1' : '0') + (alt ? '1' : '0') + (meta ? '1' : '0') +
          (repeat ? '1' : '0') + '|' + code + '|' + key,
      )
    } else if (repeat && code === lastCode) {
      swallow(e) // the tail of a consumed key that is still held down
    } else {
      // A fresh key for the page. Also drops state left by a key-up that never came
      // (macOS sends none for keys released while Cmd is down).
      lastCode = ''
      pressDue = false
      delete held[code]
    }
  }, true)

  on('keyup', (e) => {
    if (!e.isTrusted) return
    const code = '' + codeOf(e)
    if (tapCode && code === tapCode) {
      const tapped = tapAt >= 0 && timeOf(e) - tapAt <= TAP_MS
      tapAt = -1
      if (tapped) onLeader()
      return
    }
    if (code === lastCode) lastCode = ''
    if (held[code]) {
      // The page never saw the key go down, so it does not see it come up either.
      delete held[code]
      pressDue = false
      swallow(e)
    }
  }, true)

  on('keypress', (e) => {
    if (e.isTrusted && pressDue) swallow(e)
  }, true)

  // Modifier + click is not a tap.
  const cancelTap = (e) => {
    if (e.isTrusted) tapAt = -1
  }
  on('mousedown', cancelTap, true)
  on('pointerdown', cancelTap, true)

  on('blur', (e) => {
    // Capture-phase blur also sees element blurs; only the window losing focus counts.
    if (!e.isTrusted || targetOf(e) !== window) return
    capture = false
    tapAt = -1
    lastCode = ''
    pressDue = false
    held = create(null)
  }, true)

  // ---- host messages ------------------------------------------------------------------
  let pageCommand = () => {}

  const fromHost = (d) => {
    if (d === 'capture:1') capture = true
    else if (d === 'capture:0') capture = false
    else if (slice(d, 0, 4) === 'cfg:') {
      try {
        configure(parse(slice(d, 4)))
      } catch (_) {}
    } else {
      try {
        pageCommand(d)
      } catch (_) {}
    }
  }

  on(IN, (e) => {
    const d = detailOf(e)
    if (typeof d === 'string') fromHost(d)
  })

  if (MAIN) {
    // ---- URL reporting ----------------------------------------------------------------
    let href = '' + location.href
    const reportUrl = () => {
      try {
        const now = '' + location.href
        if (now === href) return
        href = now
        send(OUT + '|url|' + now)
      } catch (_) {}
    }
    const wrapHistory = (name) => {
      const proto = window.History && window.History.prototype
      const original = proto && proto[name]
      if (typeof original !== 'function') return
      proto[name] = function () {
        const result = apply(original, this, arguments)
        reportUrl()
        return result
      }
    }
    try {
      wrapHistory('pushState')
      wrapHistory('replaceState')
    } catch (_) {}
    const onUrlEvent = (e) => {
      if (e.isTrusted) reportUrl()
    }
    on('popstate', onUrlEvent, true)
    on('hashchange', onUrlEvent, true)

    // ---- find -------------------------------------------------------------------------
    const FIND_LIMIT = 2000000
    const FIND_NODES = 40000
    const squash = (text) => lower(text).replace(/\s+/g, ' ')
    /** Never part of a search text: stands where innerText breaks the line. */
    const BREAK = '\u0000'
    /** Whether the text directly inside `el` is drawn (innerText leaves hidden text out). */
    const drawn = (el) => {
      if (typeof el.checkVisibility === 'function') return el.checkVisibility({ visibilityProperty: true })
      if (/^(SCRIPT|STYLE|NOSCRIPT|TEMPLATE)$/.test(el.tagName) || el.getClientRects().length === 0) return false
      return window.getComputedStyle(el).visibility !== 'hidden'
    }
    /** The nearest ancestor-or-self that is not laid out inline: text in two of them is on two lines. */
    const blockOf = (el) => {
      for (; el && el !== document.body; el = el.parentElement) {
        const display = window.getComputedStyle(el).display
        if (display.indexOf('inline') !== 0 && display !== 'contents') return el
      }
      return document.body
    }
    /** The node after `node` and everything inside it, in document order. */
    const after = (node) => {
      for (; node; node = node.parentNode) if (node.nextSibling) return node.nextSibling
      return null
    }
    /**
     * Which match the selection is on, counting from 1: the matches in the drawn text before
     * it, plus one. 0 when that cannot be told (nothing selected, or a very large page).
     */
    const findIndex = (text) => {
      const sel = window.getSelection()
      if (!sel || sel.rangeCount === 0 || sel.isCollapsed || !document.body) return 0
      const needle = squash(text)
      if (!needle || squash('' + sel) !== needle) return 0
      const hit = sel.getRangeAt(0)
      // Where to stop reading: inside a text node, or in front of an element or text node.
      let stop = hit.startContainer
      const inText = stop.nodeType === 3
      if (!inText) {
        stop = stop.childNodes[hit.startOffset] || after(stop)
        while (stop && stop.nodeType !== 1 && stop.nodeType !== 3) stop = after(stop)
      }
      const walker = document.createTreeWalker(document.body, 5) // elements and text nodes
      let seen = ''
      let parent = null
      let shown = false
      let block = null
      for (let node = walker.nextNode(), n = 0; node; node = walker.nextNode()) {
        if (++n > FIND_NODES) return 0
        if (node === stop && !inText) break
        if (node.nodeType === 1) {
          if (node.tagName === 'BR') seen += BREAK
          continue
        }
        const el = node.parentElement
        if (el && el !== parent) {
          parent = el
          shown = drawn(el)
          if (shown) {
            const now = blockOf(el)
            if (now !== block) seen += BREAK
            block = now
          }
        }
        if (shown) seen += node === stop ? slice(node.data, 0, hit.startOffset) : node.data
        if (node === stop) break
      }
      seen = squash(seen)
      let index = 1
      for (let i = seen.indexOf(needle); i !== -1; i = seen.indexOf(needle, i + needle.length)) index++
      return index
    }
    /** how: 'f' next match, 'b' previous match, 's' search again from where the match starts. */
    const find = (how, text) => {
      let count = 0
      let index = 0
      try {
        if (text === '') {
          window.getSelection().removeAllRanges()
          // Give a field that was focused before the search its caret back.
          const field = document.activeElement
          if (field && field !== document.body && typeof field.blur === 'function') {
            field.blur()
            field.focus({ preventScroll: true })
          }
        } else {
          let found = false
          if (typeof window.find === 'function') {
            if (how === 's') {
              // Typing another letter must not jump to the next match.
              const sel = window.getSelection()
              if (sel && sel.rangeCount > 0 && !sel.isCollapsed) sel.collapseToStart()
            }
            // find(text, caseSensitive, backwards, wrapAround)
            found = window.find(text, false, how === 'b', true)
          }
          const all = document.body ? '' + document.body.innerText : ''
          if (all.length > FIND_LIMIT) {
            count = -1
          } else {
            const hay = all.toLowerCase()
            const needle = text.toLowerCase()
            for (let i = hay.indexOf(needle); i !== -1; i = hay.indexOf(needle, i + needle.length)) count++
            if (found && count > 0) index = findIndex(text)
            // The two counts read the page differently; never show "5 of 3".
            if (index > count) index = 0
          }
        }
      } catch (_) {}
      send(OUT + '|find|' + count + '|' + index)
    }

    // ---- link hints -------------------------------------------------------------------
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
    const CLICK_INPUTS = table({ checkbox: 1, radio: 1, button: 1, submit: 1, reset: 1, file: 1, image: 1, color: 1 })

    const near = (a, b, tolerance) => Math.abs(a - b) < tolerance

    /** The image an <area> belongs to; areas have no boxes of their own. */
    const areaImage = (area) => {
      const map = area.closest('map')
      return map && map.name ? document.querySelector('img[usemap="#' + CSS.escape(map.name) + '"]') : null
    }

    const areaRects = (area) => {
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

    const rectsOf = (el) => {
      if (el instanceof HTMLAreaElement) return areaRects(el)
      const sized = (r) => r.width >= 1 && r.height >= 1
      const own = [...el.getClientRects()].filter(sized)
      // An inline anchor around a block or floated child has no box of its own.
      if (own.length === 0 && el instanceof HTMLAnchorElement && el.firstElementChild) {
        return [...el.firstElementChild.getClientRects()].filter(sized)
      }
      return own
    }

    /** First rect that is inside the viewport, clipped to it. */
    const visibleBox = (el, vw, vh) => {
      for (const r of rectsOf(el)) {
        if (r.bottom <= 0 || r.right <= 0 || r.top >= vh || r.left >= vw) continue
        return { left: Math.max(r.left, 0), top: Math.max(r.top, 0), right: Math.min(r.right, vw), bottom: Math.min(r.bottom, vh) }
      }
      return null
    }

    const isShown = (el) => {
      const target = (el instanceof HTMLAreaElement && areaImage(el)) || el
      if (typeof target.checkVisibility === 'function') {
        // Unlike computed style, this also sees opacity:0 / visibility:hidden on ancestors.
        return target.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true })
      }
      const cs = getComputedStyle(target)
      return cs.visibility === 'visible' && cs.display !== 'none' && Number(cs.opacity) !== 0
    }

    /** Would a click at this viewport point reach el? */
    const hits = (el, x, y) => {
      const hit = document.elementFromPoint(x, y)
      if (!hit) return false
      if (hit === el || el.contains(hit)) return true
      if (el instanceof HTMLAreaElement) return hit === areaImage(el)
      // A control's own label forwards the click to it.
      const label = hit.closest('label')
      return label instanceof HTMLLabelElement && label.control === el
    }

    /** Not covered: the centre of the box, or a point near its top-left, hits el. */
    const reachable = (el, b) =>
      hits(el, (b.left + b.right) / 2, (b.top + b.bottom) / 2) ||
      hits(el, Math.min(b.left + 3, b.right - 0.5), Math.min(b.top + 3, b.bottom - 0.5))

    const collect = () => {
      const vw = window.innerWidth
      const vh = window.innerHeight
      const kept = new Map() // element -> { box, generic }
      const consider = (el) => {
        if (kept.size >= MAX_HINTS || kept.has(el)) return
        if (el.matches(':disabled') || el.getAttribute('aria-disabled') === 'true') return
        const box = visibleBox(el, vw, vh)
        if (!box || !isShown(el) || !reachable(el, box)) return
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
        kept.set(el, { box, generic: !el.matches(SEMANTIC) })
      }
      document.querySelectorAll(SEMANTIC + ', ' + GENERIC).forEach(consider)
      // Styled checkboxes and toggles: the real input is hidden, its label is the target.
      for (const label of document.querySelectorAll('label')) {
        if (label.control && !kept.has(label.control) && !label.control.matches(':disabled')) consider(label)
      }
      return [...kept]
        .map(([el, c]) => ({ el, box: c.box }))
        .sort((a, b) => a.box.top - b.box.top || a.box.left - b.box.left)
    }

    let hinting = false
    let newTab = false
    let typed = ''
    let hints = [] // { el, label, node, chars }
    let host = null
    let watcher = null

    const render = (items) => {
      let len = 1
      for (let cap = ALPHABET.length; cap < items.length; cap *= ALPHABET.length) len++
      // Styles go through CSSOM only: page CSPs block <style> elements and style attributes.
      const el = document.createElement('div')
      const css = {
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
      for (const prop of Object.keys(css)) el.style.setProperty(prop, css[prop], 'important')
      const root = el.attachShadow({ mode: 'closed' })
      const maxLeft = window.innerWidth - (len * 7 + 9)
      const maxTop = window.innerHeight - 16
      hints = items.map(({ el: target, box }, i) => {
        let label = ''
        for (let j = 0, n = i; j < len; j++, n = Math.floor(n / ALPHABET.length)) {
          label = ALPHABET[n % ALPHABET.length] + label
        }
        const node = document.createElement('div')
        Object.assign(node.style, {
          position: 'absolute',
          left: Math.max(0, Math.min(box.left, maxLeft)) + 'px',
          top: Math.max(0, Math.min(box.top, maxTop)) + 'px',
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
        const chars = [...label].map((ch) => {
          const span = document.createElement('span')
          span.textContent = ch
          return node.appendChild(span)
        })
        root.appendChild(node)
        return { el: target, label, node, chars }
      })
      host = el
      document.documentElement.appendChild(el)
      try {
        // Top layer, so labels are above modal dialogs, popovers and fullscreen elements.
        if (typeof el.showPopover === 'function') {
          el.popover = 'manual'
          el.showPopover()
        }
      } catch (_) {
        // Still rendered, just not in the top layer.
      }
    }

    const updateHints = () => {
      for (const h of hints) {
        h.node.style.display = h.label.startsWith(typed) ? 'block' : 'none'
        h.chars.forEach((c, i) => (c.style.opacity = i < typed.length ? '0.4' : '1'))
      }
    }

    // Only trusted events end hint mode, so a page cannot dismiss hints by dispatching them.
    const onEnd = (e) => {
      if (e.isTrusted) finishHints()
    }
    const onScroll = (e) => {
      if (!e.isTrusted) return
      const t = targetOf(e)
      // The viewport, or a scroller that moves a labelled element; not an unrelated carousel.
      if (!(t instanceof Element) || hints.some((h) => t.contains(h.el))) finishHints()
    }
    const onVisibility = (e) => {
      if (e.isTrusted && document.visibilityState === 'hidden') finishHints()
    }

    /** Remove labels and listeners without telling the host. */
    const stopHints = () => {
      hinting = false
      typed = ''
      hints = []
      const el = host
      host = null
      try {
        if (watcher) watcher.disconnect()
      } catch (_) {}
      watcher = null
      off('scroll', onScroll, true)
      off('resize', onEnd, true)
      off('pagehide', onEnd, true)
      off('visibilitychange', onVisibility, true)
      try {
        if (el && el.isConnected && el.matches(':popover-open')) el.hidePopover()
      } catch (_) {
        // No popover support; removing it below is enough.
      }
      try {
        if (el) el.remove()
      } catch (_) {}
    }

    /** End hint mode from this side; reports to the host exactly once. */
    function finishHints() {
      if (!hinting) return
      stopHints()
      send(OUT + '|hint|done')
    }

    const startHints = (openInNewTab) => {
      stopHints()
      hinting = true
      newTab = openInNewTab
      try {
        const items = document.documentElement ? collect() : []
        if (items.length === 0) return finishHints()
        render(items)
        on('scroll', onScroll, { capture: true, passive: true })
        on('resize', onEnd, true)
        on('pagehide', onEnd, true)
        on('visibilitychange', onVisibility, true) // fired at document, bubbles to window
        // If the page removes the host, the labels are gone: do not stay in hint mode.
        watcher = new Observer(() => {
          if (host && !host.isConnected) finishHints()
        })
        watcher.observe(document.documentElement, { childList: true })
      } catch (_) {
        finishHints()
      }
    }

    /** Runs after the labels are removed. */
    const activate = (el) => {
      const textLike =
        el instanceof HTMLTextAreaElement ||
        el instanceof HTMLSelectElement ||
        (el instanceof HTMLInputElement && !CLICK_INPUTS[el.type]) ||
        (el instanceof HTMLElement && el.isContentEditable)
      if (textLike) {
        // Find can move the selection out of a field that stays focused; focusing it again
        // would then do nothing and leave no caret to type at.
        if (document.activeElement === el) el.blur()
        return el.focus()
      }
      if (newTab) {
        // getAttribute + URL also covers SVG anchors, whose .href is not a string.
        const anchor = el.closest('a[href], area[href]')
        const raw = anchor && anchor.getAttribute('href')
        const url = raw ? '' + new URL(raw, document.baseURI).href : ''
        if (slice(url, 0, 7) === 'http://' || slice(url, 0, 8) === 'https://') return send(OUT + '|hint|open|' + url)
      }
      // This host has no trusted-click channel: a synthetic click is the best there is.
      if (el instanceof HTMLElement) {
        el.focus({ preventScroll: true })
        el.click()
      } else {
        el.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true, view: window }))
      }
    }

    const hintKey = (key) => {
      if (!hinting) return
      if (key === 'Backspace') {
        typed = typed.slice(0, -1)
        return updateHints()
      }
      if (key.length !== 1) return
      const next = typed + key.toLowerCase()
      const matches = hints.filter((h) => h.label.startsWith(next))
      if (matches.length === 0) return finishHints()
      typed = next
      if (matches[0].label !== typed) return updateHints()
      // Labels are fixed length, so a full match is unique. Clean up before acting.
      const target = matches[0].el
      stopHints()
      try {
        activate(target)
      } catch (_) {
        // Never throw into the page.
      }
      send(OUT + '|hint|done')
    }

    pageCommand = (d) => {
      try {
        if (d === 'hint:start:0' || d === 'hint:start:1') startHints(d === 'hint:start:1')
        else if (d === 'hint:stop') stopHints()
        else if (slice(d, 0, 9) === 'hint:key:') hintKey(slice(d, 9))
        else if (slice(d, 0, 7) === 'find:f:') find('f', slice(d, 7))
        else if (slice(d, 0, 7) === 'find:b:') find('b', slice(d, 7))
        else if (slice(d, 0, 7) === 'find:s:') find('s', slice(d, 7))
      } catch (_) {
        finishHints()
      }
    }
  }
}
