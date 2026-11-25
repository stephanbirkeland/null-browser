// Terse builders for key events shaped like Electron's before-input-event Input.

import type { KeyEv } from '../src/shared/keys'

const NAMED_CODES: Record<string, string> = {
  ' ': 'Space',
  '-': 'Minus',
  '=': 'Equal',
  '[': 'BracketLeft',
  ']': 'BracketRight',
  '/': 'Slash',
  ',': 'Comma',
  '.': 'Period',
}

function guessCode(key: string): string {
  if (/^[a-z]$/i.test(key)) return 'Key' + key.toUpperCase()
  if (/^\d$/.test(key)) return 'Digit' + key
  return NAMED_CODES[key] ?? key
}

/**
 * Build a keyDown. `mods` is any mix of "ctrl", "alt", "shift", "meta", "repeat"
 * separated by "+". `code` defaults to the US-layout key for `key`.
 */
export function down(key: string, mods = '', code?: string): KeyEv {
  const m = mods.toLowerCase().split('+')
  return {
    type: 'keyDown',
    key,
    code: code ?? guessCode(key),
    shift: m.includes('shift'),
    control: m.includes('ctrl'),
    alt: m.includes('alt'),
    meta: m.includes('meta'),
    repeat: m.includes('repeat'),
  }
}

export function up(key: string, mods = '', code?: string): KeyEv {
  return { ...down(key, mods, code), type: 'keyUp', repeat: false }
}

/** The platform's "Mod" modifier as a `mods` token. */
export function mod(mac: boolean): string {
  return mac ? 'meta' : 'ctrl'
}

export const altDown = (side: 'Left' | 'Right' = 'Left'): KeyEv => down('Alt', 'alt', 'Alt' + side)
export const altUp = (side: 'Left' | 'Right' = 'Left'): KeyEv => up('Alt', '', 'Alt' + side)
