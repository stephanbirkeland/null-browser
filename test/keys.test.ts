import { describe, expect, test } from 'bun:test'
import { bareKey, chordCandidates, displayChord, isModifierKey, normalizeChord } from '../src/shared/keys'
import { down, up } from './helpers'

describe('normalizeChord', () => {
  test('Mod is Cmd on macOS and Ctrl elsewhere', () => {
    expect(normalizeChord('Mod+T', false)).toBe('Ctrl+T')
    expect(normalizeChord('Mod+T', true)).toBe('Meta+T')
  })

  test('is case-insensitive and tolerates spaces', () => {
    expect(normalizeChord('mod+j', false)).toBe('Ctrl+J')
    expect(normalizeChord('MOD + SHIFT + t', true)).toBe('Shift+Meta+T')
    expect(normalizeChord(' ctrl+shift+tab ', false)).toBe('Ctrl+Shift+Tab')
  })

  test('modifier order is canonical regardless of how it was written', () => {
    expect(normalizeChord('Shift+Ctrl+T', false)).toBe('Ctrl+Shift+T')
    expect(normalizeChord('Meta+Shift+Alt+Ctrl+x', false)).toBe('Ctrl+Alt+Shift+Meta+X')
    expect(normalizeChord('Ctrl+Ctrl+T', false)).toBe('Ctrl+T')
  })

  test('modifier aliases', () => {
    expect(normalizeChord('Control+a', false)).toBe('Ctrl+A')
    expect(normalizeChord('Option+a', true)).toBe('Alt+A')
    expect(normalizeChord('opt+a', true)).toBe('Alt+A')
    expect(normalizeChord('Cmd+a', true)).toBe('Meta+A')
    expect(normalizeChord('command+a', true)).toBe('Meta+A')
    expect(normalizeChord('Super+a', false)).toBe('Meta+A')
    expect(normalizeChord('Win+a', false)).toBe('Meta+A')
  })

  test('the plus key, written as a name or literally', () => {
    expect(normalizeChord('Mod+Plus', false)).toBe('Ctrl+Plus')
    expect(normalizeChord('Ctrl++', false)).toBe('Ctrl+Plus')
    expect(normalizeChord('Ctrl+Shift++', false)).toBe('Ctrl+Shift+Plus')
    expect(normalizeChord('+', false)).toBe('Plus')
    expect(normalizeChord('mod+plus', true)).toBe('Meta+Plus')
  })

  test('symbols and digits', () => {
    expect(normalizeChord('Mod+=', false)).toBe('Ctrl+=')
    expect(normalizeChord('Mod+-', true)).toBe('Meta+-')
    expect(normalizeChord('Mod+[', true)).toBe('Meta+[')
    expect(normalizeChord('Alt+9', false)).toBe('Alt+9')
  })

  test('named keys are canonical whatever the case', () => {
    expect(normalizeChord('ctrl+space', false)).toBe('Ctrl+Space')
    expect(normalizeChord('Ctrl+SPACE', false)).toBe('Ctrl+Space')
    expect(normalizeChord('esc', false)).toBe('Escape')
    expect(normalizeChord('Esc', false)).toBe('Escape')
    expect(normalizeChord('escape', false)).toBe('Escape')
    expect(normalizeChord('alt+return', false)).toBe('Alt+Enter')
    expect(normalizeChord('alt+arrowleft', false)).toBe('Alt+Left')
    expect(normalizeChord('Alt+ArrowLeft', false)).toBe('Alt+Left')
    expect(normalizeChord('alt+left', false)).toBe('Alt+Left')
    expect(normalizeChord('ctrl+pageup', false)).toBe('Ctrl+PageUp')
    expect(normalizeChord('ctrl+PAGEDOWN', false)).toBe('Ctrl+PageDown')
    expect(normalizeChord('f5', false)).toBe('F5')
    expect(normalizeChord('F12', false)).toBe('F12')
    expect(normalizeChord('alt+home', false)).toBe('Alt+Home')
  })

  test('a named key written in settings matches the event it describes', () => {
    const cases: [string, ReturnType<typeof down>][] = [
      ['ctrl+pageup', down('PageUp', 'ctrl')],
      ['alt+arrowleft', down('ArrowLeft', 'alt')],
      ['esc', down('Escape')],
      ['shift+enter', down('Enter', 'shift')],
      ['ctrl+space', down(' ', 'ctrl')],
      ['ctrl+delete', down('Delete', 'ctrl')],
      ['f5', down('F5')],
    ]
    for (const [text, ev] of cases) {
      expect(chordCandidates(ev)).toContain(normalizeChord(text, false)!)
    }
  })

  test('unparseable chords give null', () => {
    expect(normalizeChord('', false)).toBeNull()
    expect(normalizeChord('   ', false)).toBeNull()
    expect(normalizeChord('Ctrl+', false)).toBeNull()
    expect(normalizeChord('Hyper+T', false)).toBeNull()
    expect(normalizeChord('Ctrl+Foo+T', false)).toBeNull()
    expect(normalizeChord('T+Ctrl', false)).toBeNull()
  })

  test('prototype-ish names do not throw or leak Object.prototype members', () => {
    for (const name of ['constructor', '__proto__', 'toString', 'hasOwnProperty', 'valueOf']) {
      const out = normalizeChord('Ctrl+' + name, false)
      expect(typeof out).toBe('string')
      expect(out).not.toContain('function')
      expect(out).not.toContain('[object')
      expect(normalizeChord(name + '+T', false)).toBeNull()
    }
  })
})

describe('chordCandidates', () => {
  test('letters are upper-cased and keep Shift', () => {
    expect(chordCandidates(down('t', 'ctrl'))).toEqual(['Ctrl+T'])
    expect(chordCandidates(down('T', 'ctrl+shift'))).toEqual(['Ctrl+Shift+T'])
    // macOS reports a lower-case key while Cmd is held.
    expect(chordCandidates(down('t', 'meta+shift'))).toEqual(['Shift+Meta+T'])
  })

  test('caps lock does not invent a Shift', () => {
    expect(chordCandidates(down('T', 'ctrl'))).toEqual(['Ctrl+T'])
  })

  test('Mod+digit', () => {
    expect(chordCandidates(down('1', 'ctrl'))).toContain('Ctrl+1')
    expect(chordCandidates(down('9', 'meta'))).toContain('Meta+9')
  })

  test('Alt+digit on macOS, where Option+1 types a symbol', () => {
    expect(chordCandidates(down('¡', 'alt', 'Digit1'))).toContain('Alt+1')
    expect(chordCandidates(down('™', 'alt', 'Digit2'))).toContain('Alt+2')
  })

  test('digits behind Shift (AZERTY) still read as the digit', () => {
    expect(chordCandidates(down('1', 'ctrl+shift', 'Digit1'))).toContain('Ctrl+1')
    // Unshifted AZERTY digit row types "&": the physical digit is the fallback.
    expect(chordCandidates(down('&', 'ctrl', 'Digit1'))).toContain('Ctrl+1')
  })

  test('plus on a US layout (Shift+=) and on a Norwegian layout (own key)', () => {
    expect(chordCandidates(down('+', 'ctrl+shift', 'Equal'))).toContain('Ctrl+Plus')
    expect(chordCandidates(down('+', 'ctrl', 'Minus'))).toContain('Ctrl+Plus')
    expect(chordCandidates(down('+', 'meta', 'Minus'))).toContain('Meta+Plus')
    expect(chordCandidates(down('+', 'ctrl', 'NumpadAdd'))).toContain('Ctrl+Plus')
  })

  test('equals and minus', () => {
    expect(chordCandidates(down('=', 'ctrl'))).toContain('Ctrl+=')
    expect(chordCandidates(down('-', 'ctrl'))).toContain('Ctrl+-')
    // Norwegian: minus sits on the physical Slash key.
    expect(chordCandidates(down('-', 'meta', 'Slash'))).toContain('Meta+-')
  })

  test('Shift is not repeated for symbols that already imply it', () => {
    expect(chordCandidates(down('?', 'shift', 'Slash'))[0]).toBe('?')
    expect(chordCandidates(down('!', 'ctrl+shift', 'Digit1'))).toEqual(['Ctrl+!', 'Ctrl+Shift+1'])
  })

  test('space, arrows and other named keys', () => {
    expect(chordCandidates(down(' ', 'ctrl'))).toEqual(['Ctrl+Space'])
    expect(chordCandidates(down(' ', 'shift'))).toEqual(['Shift+Space'])
    expect(chordCandidates(down('ArrowLeft', 'alt'))).toEqual(['Alt+Left'])
    expect(chordCandidates(down('Tab', 'ctrl+shift'))).toEqual(['Ctrl+Shift+Tab'])
    expect(chordCandidates(down('F5'))).toEqual(['F5'])
    expect(chordCandidates(down('Home', 'alt'))).toEqual(['Alt+Home'])
  })

  test('brackets by physical key, for layouts without a bracket key', () => {
    expect(chordCandidates(down('[', 'meta'))).toContain('Meta+[')
    expect(chordCandidates(down('å', 'meta', 'BracketLeft'))).toContain('Meta+[')
    expect(chordCandidates(down('¨', 'meta', 'BracketRight'))).toContain('Meta+]')
  })

  test('modifier keys on their own produce nothing', () => {
    expect(chordCandidates(down('Alt', 'alt', 'AltLeft'))).toEqual([])
    expect(chordCandidates(down('Shift', 'shift', 'ShiftLeft'))).toEqual([])
    expect(chordCandidates(down('Control', 'ctrl', 'ControlLeft'))).toEqual([])
    expect(chordCandidates(down('Meta', 'meta', 'MetaLeft'))).toEqual([])
    expect(chordCandidates(down('AltGraph', '', 'AltRight'))).toEqual([])
  })

  test('a letter typed on a remapped layout is not also read by its physical position', () => {
    // AZERTY: the "a" key is physical KeyQ. Ctrl+A must not look like Ctrl+Q (quit).
    expect(chordCandidates(down('a', 'ctrl', 'KeyQ'))).toEqual(['Ctrl+A'])
    // QWERTZ: "z" is physical KeyY.
    expect(chordCandidates(down('z', 'ctrl', 'KeyY'))).toEqual(['Ctrl+Z'])
    // Dvorak: "," is physical KeyW. Ctrl+, must not look like Ctrl+W (close tab).
    expect(chordCandidates(down(',', 'ctrl', 'KeyW'))).toEqual(['Ctrl+,'])
    // AZERTY: "m" is physical Semicolon, "q" is physical KeyA.
    expect(chordCandidates(down('q', 'ctrl', 'KeyA'))).toEqual(['Ctrl+Q'])
  })

  test('non-Latin layouts and Option-letters fall back to the physical key', () => {
    expect(chordCandidates(down('е', 'ctrl', 'KeyT'))).toContain('Ctrl+T')
    expect(chordCandidates(down('†', 'alt', 'KeyT'))).toContain('Alt+T')
    expect(chordCandidates(down('Dead', 'alt', 'KeyN'))).toEqual(['Alt+N'])
  })

  test('AltGr on Windows (Ctrl+Alt) is never mistaken for Ctrl+digit or Alt+digit', () => {
    const c = chordCandidates(down('@', 'ctrl+alt', 'Digit2'))
    expect(c).not.toContain('Ctrl+2')
    expect(c).not.toContain('Alt+2')
  })

  test('every candidate is in canonical form (round-trips through normalizeChord)', () => {
    const events = [
      down('t', 'ctrl+alt+shift+meta'),
      down('ArrowUp', 'shift+meta'),
      down(' ', 'ctrl+alt'),
      down('+', 'ctrl+shift', 'Equal'),
      down('¡', 'alt', 'Digit1'),
      down('Escape'),
    ]
    for (const ev of events) {
      for (const c of chordCandidates(ev)) expect(normalizeChord(c, false)).toBe(c)
    }
  })

  test('keyUp and odd input do not throw', () => {
    expect(() => chordCandidates(up('t', 'ctrl'))).not.toThrow()
    expect(chordCandidates(down('', '', ''))).toEqual([])
    expect(chordCandidates(down('Unidentified', '', ''))).toEqual(['Unidentified'])
  })
})

describe('bareKey', () => {
  test('typed characters are case-sensitive', () => {
    expect(bareKey(down('t'))).toBe('t')
    expect(bareKey(down('T', 'shift'))).toBe('T')
    expect(bareKey(down('?', 'shift', 'Slash'))).toBe('?')
    expect(bareKey(down('1'))).toBe('1')
  })

  test('space and control keys get names', () => {
    expect(bareKey(down(' '))).toBe('Space')
    expect(bareKey(down('Escape'))).toBe('Escape')
    expect(bareKey(down('Enter'))).toBe('Enter')
    expect(bareKey(down('Backspace'))).toBe('Backspace')
    expect(bareKey(down('Tab'))).toBe('Tab')
  })

  test('Ctrl/Cmd chords and non-character keys are not bare keys', () => {
    expect(bareKey(down('t', 'ctrl'))).toBeNull()
    expect(bareKey(down('t', 'meta'))).toBeNull()
    expect(bareKey(down('ArrowLeft'))).toBeNull()
    expect(bareKey(down('F5'))).toBeNull()
    expect(bareKey(down('Shift', 'shift', 'ShiftLeft'))).toBeNull()
    expect(bareKey(down('Dead', '', 'BracketRight'))).toBeNull()
  })
})

describe('isModifierKey', () => {
  test('recognises modifiers only', () => {
    for (const k of ['Shift', 'Control', 'Alt', 'Meta', 'AltGraph', 'CapsLock']) expect(isModifierKey(k)).toBe(true)
    for (const k of ['a', 'Enter', ' ', 'Escape', 'F1', '']) expect(isModifierKey(k)).toBe(false)
  })
})

describe('displayChord', () => {
  test('unchanged off macOS', () => {
    expect(displayChord('Ctrl+Shift+T', false)).toBe('Ctrl+Shift+T')
    expect(displayChord('Alt+1', false)).toBe('Alt+1')
  })

  test('macOS names for Meta and Alt', () => {
    expect(displayChord('Meta+T', true)).toBe('Cmd+T')
    expect(displayChord('Shift+Meta+T', true)).toBe('Shift+Cmd+T')
    expect(displayChord('Alt+1', true)).toBe('Opt+1')
    expect(displayChord('Ctrl+Alt+Shift+Meta+F', true)).toBe('Ctrl+Opt+Shift+Cmd+F')
    expect(displayChord('F5', true)).toBe('F5')
  })
})
