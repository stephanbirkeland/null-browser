// Key event normalisation. Pure; no Electron or DOM dependencies.

export interface KeyEv {
  type: 'keyDown' | 'keyUp'
  key: string
  code: string
  shift: boolean
  control: boolean
  alt: boolean
  meta: boolean
  repeat?: boolean
}

const MODIFIER_KEYS = new Set(['Shift', 'Control', 'Alt', 'Meta', 'AltGraph', 'CapsLock', 'Fn', 'Dead'])

export function isModifierKey(key: string): boolean {
  return MODIFIER_KEYS.has(key)
}

// Maps, not object literals: a lookup of "constructor" must not hit Object.prototype.
const KEY_NAMES = new Map<string, string>([
  [' ', 'Space'],
  ['+', 'Plus'],
  ['ArrowLeft', 'Left'],
  ['ArrowRight', 'Right'],
  ['ArrowUp', 'Up'],
  ['ArrowDown', 'Down'],
  ['Esc', 'Escape'],
  ['Return', 'Enter'],
])

/** Key names as written in settings, lower-cased -> canonical name. */
const SETTING_NAMES = new Map<string, string>([
  ['space', 'Space'],
  ['spacebar', 'Space'],
  ['plus', 'Plus'],
  ['left', 'Left'],
  ['right', 'Right'],
  ['up', 'Up'],
  ['down', 'Down'],
  ['arrowleft', 'Left'],
  ['arrowright', 'Right'],
  ['arrowup', 'Up'],
  ['arrowdown', 'Down'],
  ['esc', 'Escape'],
  ['escape', 'Escape'],
  ['return', 'Enter'],
  ['enter', 'Enter'],
  ['tab', 'Tab'],
  ['backspace', 'Backspace'],
  ['delete', 'Delete'],
  ['del', 'Delete'],
  ['insert', 'Insert'],
  ['ins', 'Insert'],
  ['home', 'Home'],
  ['end', 'End'],
  ['pageup', 'PageUp'],
  ['pagedown', 'PageDown'],
])

const CODE_NAMES = new Map<string, string>([
  ['BracketLeft', '['],
  ['BracketRight', ']'],
])

const MOD_ORDER = ['Ctrl', 'Alt', 'Shift', 'Meta']

function isLetter(ch: string): boolean {
  return ch.toLowerCase() !== ch.toUpperCase()
}

function prefix(ev: KeyEv, withShift: boolean): string {
  return (
    (ev.control ? 'Ctrl+' : '') +
    (ev.alt ? 'Alt+' : '') +
    (withShift && ev.shift ? 'Shift+' : '') +
    (ev.meta ? 'Meta+' : '')
  )
}

/**
 * The canonical chord strings an event may match, most specific first.
 *
 * Two readings are produced because layouts differ: one from the character the
 * key produces (so "Mod+Plus" works where + has its own key) and one from the
 * physical key (so "Alt+1" works on macOS, where Option+1 types a symbol).
 */
export function chordCandidates(ev: KeyEv): string[] {
  const out: string[] = []
  const k = ev.key
  if (k.length === 1) {
    if (isLetter(k)) out.push(prefix(ev, true) + k.toUpperCase())
    else if (k === ' ') out.push(prefix(ev, true) + 'Space')
    // Shift is already part of a symbol such as "?" or "+".
    else out.push(prefix(ev, false) + (KEY_NAMES.get(k) ?? k))
  } else if (k && !isModifierKey(k)) {
    out.push(prefix(ev, true) + (KEY_NAMES.get(k) ?? k))
  }
  // The physical reading is a fallback for keys whose character says nothing
  // useful (Option+1 = "¡", a Cyrillic letter, a dead key). When the key
  // already produced a plain ASCII character that character wins, otherwise
  // Ctrl+A on AZERTY (physical KeyQ) would also read as Ctrl+Q.
  const ascii = k.length === 1 && k >= '!' && k <= '~'
  const alnum = /^[a-z0-9]$/i.test(k)
  const letter = /^Key([A-Z])$/.exec(ev.code)
  const digit = /^Digit(\d)$/.exec(ev.code)
  const physical = letter ? (ascii ? undefined : letter[1]) : alnum ? undefined : (digit?.[1] ?? CODE_NAMES.get(ev.code))
  if (physical) {
    const c = prefix(ev, true) + physical
    if (!out.includes(c)) out.push(c)
  }
  return out
}

/**
 * Normalise a chord written in settings ("mod+shift+t") to canonical form.
 * "Mod" is Cmd on macOS and Ctrl elsewhere. Returns null when unparseable.
 */
export function normalizeChord(text: string, mac: boolean): string | null {
  const parts = text.split('+').map((p) => p.trim())
  // "Ctrl++" splits into an empty final part: treat as the plus key.
  if (parts.length > 1 && parts[parts.length - 1] === '' && parts[parts.length - 2] === '') {
    parts.splice(parts.length - 2, 2, 'Plus')
  }
  let key = parts.pop()
  if (!key) return null
  const mods = new Set<string>()
  for (const raw of parts) {
    const m = raw.toLowerCase()
    if (m === 'mod') mods.add(mac ? 'Meta' : 'Ctrl')
    else if (m === 'ctrl' || m === 'control') mods.add('Ctrl')
    else if (m === 'alt' || m === 'option' || m === 'opt') mods.add('Alt')
    else if (m === 'shift') mods.add('Shift')
    else if (m === 'meta' || m === 'cmd' || m === 'command' || m === 'super' || m === 'win') mods.add('Meta')
    else return null
  }
  if (key.length === 1) {
    key = key === ' ' ? 'Space' : key === '+' ? 'Plus' : key.toUpperCase()
  } else {
    key =
      SETTING_NAMES.get(key.toLowerCase()) ??
      (/^f\d{1,2}$/i.test(key) ? key.toUpperCase() : key[0]!.toUpperCase() + key.slice(1))
  }
  return MOD_ORDER.filter((m) => mods.has(m)).map((m) => m + '+').join('') + key
}

/**
 * The key as used inside a leader sequence or hint mode: the typed character
 * (case-sensitive), or a name for a few control keys. Null when the event is
 * not a plain key press.
 */
export function bareKey(ev: KeyEv): string | null {
  if (ev.control || ev.meta) return null
  if (ev.key.length === 1) return ev.key === ' ' ? 'Space' : ev.key
  if (ev.key === 'Escape' || ev.key === 'Enter' || ev.key === 'Backspace' || ev.key === 'Tab') return ev.key
  return null
}

/** Human-readable form of a canonical chord for the current platform. */
export function displayChord(chord: string, mac: boolean): string {
  if (!mac) return chord
  return chord.replace('Meta+', 'Cmd+').replace('Alt+', 'Opt+')
}
