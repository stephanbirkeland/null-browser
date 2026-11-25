import { describe, expect, test } from 'bun:test'
import { KeyEngine, TAP_MS, type Outcome } from '../src/shared/engine'
import { buildChords, buildTree } from '../src/shared/keymap'
import type { KeyEv } from '../src/shared/keys'
import { altDown, altUp, down, mod, up } from './helpers'

interface Opts {
  mac?: boolean
  leader?: string
  keys?: Record<string, string | null>
  leaderKeys?: Record<string, string | null>
}

/** An engine plus a clock, so tests read as a sequence of key presses. */
class Rig {
  readonly engine: KeyEngine
  now = 1_000_000
  text = false

  constructor(o: Opts = {}) {
    const mac = o.mac ?? false
    this.engine = new KeyEngine(
      buildChords({ keys: o.keys ?? {} }, mac),
      buildTree({ leaderKeys: o.leaderKeys ?? {} }),
      o.leader ?? 'Alt',
      mac,
    )
  }

  send(ev: KeyEv, advance = 10): Outcome {
    this.now += advance
    return this.engine.handle(ev, this.now, this.text)
  }

  /** Press and release a key; returns the keyDown outcome. */
  press(key: string, mods = '', code?: string): Outcome {
    const out = this.send(down(key, mods, code))
    this.send(up(key, mods, code))
    return out
  }

  /** Tap left Alt; returns [keyDown outcome, keyUp outcome]. */
  tap(held = 60): [Outcome, Outcome] {
    return [this.send(altDown()), this.send(altUp(), held)]
  }

  leader(): this {
    this.tap()
    expect(this.engine.mode).toBe('leader')
    return this
  }

  get mode() {
    return this.engine.mode
  }
  get path() {
    return this.engine.path
  }
}

describe('leader by tapping left Alt', () => {
  test('tap opens the menu and neither Alt event is consumed', () => {
    const r = new Rig()
    const [d, u] = r.tap()
    expect(d).toEqual({ consume: false })
    expect(u.consume).toBe(false)
    expect(u.changed).toBe(true)
    expect(u.run).toBeUndefined()
    expect(r.mode).toBe('leader')
    expect(r.path).toEqual([])
  })

  test('tapping again closes it, still without consuming', () => {
    const r = new Rig().leader()
    const [d, u] = r.tap()
    expect(d.consume).toBe(false)
    expect(u).toEqual({ consume: false, changed: true })
    expect(r.mode).toBe('normal')
  })

  test('a press of exactly TAP_MS counts; one millisecond longer does not', () => {
    const a = new Rig()
    a.tap(TAP_MS)
    expect(a.mode).toBe('leader')
    const b = new Rig()
    const [, u] = b.tap(TAP_MS + 1)
    expect(b.mode).toBe('normal')
    expect(u).toEqual({ consume: false })
  })

  test('holding Alt (auto-repeat) and releasing late does not open', () => {
    const r = new Rig()
    r.send(altDown())
    for (let i = 0; i < 20; i++) r.send({ ...altDown(), repeat: true }, 30)
    r.send(altUp())
    expect(r.mode).toBe('normal')
  })

  test('auto-repeat of Alt does not re-arm the tap', () => {
    const r = new Rig()
    r.send(altDown())
    r.send({ ...altDown(), repeat: true }, TAP_MS)
    r.send(altUp(), 20)
    expect(r.mode).toBe('normal')
  })

  test('works when the clock starts at zero', () => {
    const r = new Rig()
    r.engine.handle(altDown(), 0)
    r.engine.handle(altUp(), 50)
    expect(r.mode).toBe('leader')
  })

  test('Alt+1 is a chord, not a tap', () => {
    const r = new Rig()
    r.send(altDown())
    const out = r.send(down('1', 'alt'))
    expect(out).toMatchObject({ consume: true, run: { command: 'space.go', arg: 1 } })
    r.send(up('1', 'alt'))
    const u = r.send(altUp())
    expect(u).toEqual({ consume: false })
    expect(r.mode).toBe('normal')
  })

  test('Alt+Left is a chord, not a tap', () => {
    const r = new Rig()
    r.send(altDown())
    expect(r.send(down('ArrowLeft', 'alt')).run).toEqual({ command: 'nav.back' })
    r.send(altUp())
    r.send(up('ArrowLeft'))
    expect(r.mode).toBe('normal')
  })

  test('Alt+unbound key (Alt+Tab away, Alt+F4) is not a tap either', () => {
    const r = new Rig()
    r.send(altDown())
    expect(r.send(down('F4', 'alt')).consume).toBe(false)
    r.send(altUp())
    expect(r.mode).toBe('normal')
  })

  test('another key released while Alt is down cancels the tap', () => {
    const r = new Rig()
    r.send(down('a'))
    r.send(altDown())
    r.send(up('a', 'alt'))
    r.send(altUp())
    expect(r.mode).toBe('normal')
  })

  test('right Alt (AltGr) never opens the menu', () => {
    const r = new Rig()
    r.send(down('Alt', 'alt', 'AltRight'))
    r.send(up('Alt', '', 'AltRight'), 50)
    expect(r.mode).toBe('normal')
    r.send(down('AltGraph', '', 'AltRight'))
    r.send(up('AltGraph', '', 'AltRight'), 50)
    expect(r.mode).toBe('normal')
  })

  test('AltGr on Windows (ControlLeft + AltRight) does not open the menu', () => {
    const r = new Rig()
    r.send(down('Control', 'ctrl', 'ControlLeft'))
    r.send(down('AltGraph', 'ctrl+alt', 'AltRight'))
    r.send(up('AltGraph', 'ctrl', 'AltRight'))
    r.send(up('Control', '', 'ControlLeft'))
    expect(r.mode).toBe('normal')
  })

  test('Alt pressed while another modifier is held is not a tap', () => {
    const r = new Rig()
    r.send(down('Shift', 'shift', 'ShiftLeft'))
    r.send(down('Alt', 'alt+shift', 'AltLeft'))
    r.send(up('Alt', 'shift', 'AltLeft'))
    r.send(up('Shift', '', 'ShiftLeft'))
    expect(r.mode).toBe('normal')
    const c = new Rig()
    c.send(down('Control', 'ctrl', 'ControlLeft'))
    c.send(down('Alt', 'alt+ctrl', 'AltLeft'))
    c.send(up('Alt', 'ctrl', 'AltLeft'))
    expect(c.mode).toBe('normal')
  })

  test('a stray Alt keyUp without a keyDown does nothing', () => {
    const r = new Rig()
    expect(r.send(altUp())).toEqual({ consume: false })
    expect(r.mode).toBe('normal')
  })

  test('one keyDown gives at most one tap', () => {
    const r = new Rig()
    r.send(altDown())
    r.send(altUp())
    r.send(altUp())
    expect(r.mode).toBe('leader')
  })

  test('a failed tap does not poison the next one', () => {
    const r = new Rig()
    r.tap(TAP_MS + 500)
    expect(r.mode).toBe('normal')
    r.tap()
    expect(r.mode).toBe('leader')
  })

  test('with a text box focused the tap closes the overlay instead', () => {
    const r = new Rig()
    r.text = true
    const [d, u] = r.tap()
    expect(d.consume).toBe(false)
    expect(u).toEqual({ consume: false, run: { command: 'overlay.close' } })
    expect(r.mode).toBe('normal')
  })

  test('other tap leaders: Control', () => {
    const r = new Rig({ leader: 'control' })
    r.send(down('Control', 'ctrl', 'ControlLeft'))
    r.send(up('Control', '', 'ControlLeft'), 50)
    expect(r.mode).toBe('leader')
    // And Alt no longer is one.
    const a = new Rig({ leader: 'Control' })
    a.tap()
    expect(a.mode).toBe('normal')
  })
})

describe('leader menu', () => {
  test('a command key runs and closes the menu', () => {
    const r = new Rig().leader()
    expect(r.press('t')).toEqual({ consume: true, changed: true, run: { command: 'tab.new' } })
    expect(r.mode).toBe('normal')
  })

  test('a command with an argument', () => {
    const r = new Rig().leader()
    expect(r.press('3').run).toEqual({ command: 'space.go', arg: 3 })
    expect(r.mode).toBe('normal')
  })

  test('a group key descends', () => {
    const r = new Rig().leader()
    const out = r.press('s')
    expect(out).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('leader')
    expect(r.path).toEqual(['s'])
    expect(r.engine.node().label).toBe('space')
    r.press('m')
    expect(r.path).toEqual(['s', 'm'])
    expect(r.press('4').run).toEqual({ command: 'tab.toSpace', arg: 4 })
    expect(r.mode).toBe('normal')
    expect(r.path).toEqual([])
  })

  test('Shift on its own does not close the menu, so capitals can be typed', () => {
    const r = new Rig().leader()
    expect(r.send(down('Shift', 'shift', 'ShiftLeft'))).toEqual({ consume: false })
    expect(r.mode).toBe('leader')
    expect(r.send(down('T', 'shift')).consume).toBe(true)
    expect(r.path).toEqual(['T'])
    r.send(up('T', 'shift'))
    r.send(up('Shift', '', 'ShiftLeft'))
    expect(r.mode).toBe('leader')
    expect(r.press('p').run).toEqual({ command: 'tab.pin' })
  })

  test('shifted symbols work inside groups', () => {
    const r = new Rig().leader()
    r.press('T', 'shift')
    expect(r.press('>', 'shift', 'Period').run).toEqual({ command: 'tab.moveRight' })
    expect(r.mode).toBe('leader')
  })

  test('case is significant: f and F differ', () => {
    const a = new Rig().leader()
    expect(a.press('f').run).toEqual({ command: 'hint.open' })
    const b = new Rig().leader()
    expect(b.press('F', 'shift').run).toEqual({ command: 'hint.newtab' })
  })

  test('a sticky command keeps the menu open at the same level', () => {
    const r = new Rig().leader()
    for (let i = 0; i < 3; i++) {
      expect(r.press('j')).toMatchObject({ consume: true, run: { command: 'tab.next' } })
      expect(r.mode).toBe('leader')
      expect(r.path).toEqual([])
    }
    expect(r.press('k').run).toEqual({ command: 'tab.prev' })
    expect(r.press('t').run).toEqual({ command: 'tab.new' })
    expect(r.mode).toBe('normal')
  })

  test('a sticky command inside a group stays in that group', () => {
    const r = new Rig().leader()
    r.press('v')
    expect(r.press('+', 'shift', 'Equal').run).toEqual({ command: 'view.zoomIn' })
    expect(r.press('+', '', 'Minus').run).toEqual({ command: 'view.zoomIn' })
    expect(r.press('-').run).toEqual({ command: 'view.zoomOut' })
    expect(r.path).toEqual(['v'])
    expect(r.press('0').run).toEqual({ command: 'view.zoomReset' })
    expect(r.mode).toBe('normal')
  })

  test('auto-repeat repeats a sticky command', () => {
    const r = new Rig().leader()
    expect(r.send(down('j')).run).toEqual({ command: 'tab.next' })
    for (let i = 0; i < 5; i++) {
      expect(r.send(down('j', 'repeat'))).toMatchObject({ consume: true, run: { command: 'tab.next' } })
    }
    expect(r.mode).toBe('leader')
  })

  test('auto-repeat of a non-sticky command runs it once and never leaks', () => {
    const r = new Rig().leader()
    expect(r.send(down('x')).run).toEqual({ command: 'tab.close' })
    expect(r.mode).toBe('normal')
    for (let i = 0; i < 5; i++) {
      expect(r.send(down('x', 'repeat'))).toEqual({ consume: true })
    }
    r.send(up('x'))
    // A fresh press afterwards is ordinary typing again.
    expect(r.press('x')).toEqual({ consume: false })
  })

  test('holding a group key does not fall through and close the menu', () => {
    const r = new Rig().leader()
    r.send(down('s'))
    for (let i = 0; i < 5; i++) expect(r.send(down('s', 'repeat'))).toEqual({ consume: true })
    expect(r.mode).toBe('leader')
    expect(r.path).toEqual(['s'])
  })

  test('an unknown key closes the menu and is consumed', () => {
    const r = new Rig().leader()
    expect(r.press('Z', 'shift')).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('normal')
  })

  test('an unknown key inside a group closes the whole menu', () => {
    const r = new Rig().leader()
    r.press('s')
    expect(r.press('z')).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('normal')
    expect(r.path).toEqual([])
  })

  test('holding an unknown key does not start typing into the page', () => {
    const r = new Rig().leader()
    r.send(down('z'))
    expect(r.mode).toBe('normal')
    for (let i = 0; i < 5; i++) expect(r.send(down('z', 'repeat')).consume).toBe(true)
    r.send(up('z'))
    expect(r.press('z').consume).toBe(false)
  })

  test('Space, Enter and Tab are unknown keys by default: consumed, menu closed', () => {
    for (const k of [' ', 'Enter', 'Tab']) {
      const r = new Rig().leader()
      const out = r.press(k)
      expect(out.consume).toBe(true)
      expect(out.run).toBeUndefined()
      expect(r.mode).toBe('normal')
    }
  })

  test('prototype-ish key names are unknown keys, not crashes', () => {
    for (const k of ['constructor', '__proto__', 'toString', 'hasOwnProperty', 'valueOf']) {
      const r = new Rig().leader()
      let out: Outcome = { consume: false }
      expect(() => {
        out = r.send(down(k, '', k))
      }).not.toThrow()
      expect(out.consume).toBe(true)
      expect(out.run).toBeUndefined()
    }
  })

  test('Escape closes from any depth', () => {
    const r = new Rig().leader()
    r.press('s')
    r.press('m')
    expect(r.press('Escape')).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('normal')
    expect(r.path).toEqual([])
  })

  test('Backspace goes up one level, and closes at the top', () => {
    const r = new Rig().leader()
    r.press('s')
    r.press('m')
    expect(r.press('Backspace')).toEqual({ consume: true, changed: true })
    expect(r.path).toEqual(['s'])
    expect(r.mode).toBe('leader')
    r.press('Backspace')
    expect(r.path).toEqual([])
    expect(r.mode).toBe('leader')
    expect(r.press('Backspace')).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('normal')
  })

  test('arrows and function keys are swallowed and leave the menu open', () => {
    const r = new Rig().leader()
    r.press('s')
    for (const k of ['ArrowDown', 'ArrowLeft', 'F5', 'PageDown', 'Home']) {
      expect(r.press(k)).toEqual({ consume: true })
    }
    expect(r.mode).toBe('leader')
    expect(r.path).toEqual(['s'])
  })

  test('a dead key is swallowed, not leaked to the page', () => {
    const r = new Rig().leader()
    expect(r.send(down('Dead', '', 'BracketRight')).consume).toBe(true)
  })

  test('keyUp events are never consumed', () => {
    const r = new Rig().leader()
    r.send(down('s'))
    expect(r.send(up('s'))).toEqual({ consume: false })
    expect(r.path).toEqual(['s'])
  })

  for (const mac of [false, true]) {
    test(`a Mod chord closes the menu and still runs (${mac ? 'macOS' : 'other'})`, () => {
      const r = new Rig({ mac }).leader()
      r.press('s')
      r.send(down(mac ? 'Meta' : 'Control', mod(mac), mac ? 'MetaLeft' : 'ControlLeft'))
      expect(r.mode).toBe('leader')
      expect(r.send(down('t', mod(mac)))).toEqual({ consume: true, changed: true, run: { command: 'tab.new' } })
      expect(r.mode).toBe('normal')
      expect(r.path).toEqual([])
    })

    test(`an unbound Mod chord closes the menu and passes through (${mac ? 'macOS' : 'other'})`, () => {
      const r = new Rig({ mac }).leader()
      // Mod+C: copy, handled by the page.
      expect(r.send(down('c', mod(mac)))).toEqual({ consume: false, changed: true })
      expect(r.mode).toBe('normal')
    })
  }

  test('user overrides are honoured', () => {
    const r = new Rig({ leaderKeys: { 'T p': null, 'g h': 'nav.home', x: 'tab.pin' } }).leader()
    expect(r.press('x').run).toEqual({ command: 'tab.pin' })
    r.leader()
    r.press('g')
    expect(r.path).toEqual(['g'])
    expect(r.press('h').run).toEqual({ command: 'nav.home' })
    r.leader()
    r.press('T', 'shift')
    expect(r.press('p')).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('normal')
  })

  test('reset() reports whether anything changed', () => {
    const r = new Rig()
    expect(r.engine.reset()).toBe(false)
    r.leader()
    r.press('s')
    expect(r.engine.reset()).toBe(true)
    expect(r.mode).toBe('normal')
    expect(r.path).toEqual([])
    expect(r.engine.reset()).toBe(false)
  })

  test('node() is the root in normal mode', () => {
    const r = new Rig()
    expect(r.engine.node().label).toBe('keys')
  })
})

for (const mac of [false, true]) {
  const os = mac ? 'macOS' : 'Windows/Linux'
  const M = mod(mac)

  describe(`normal mode on ${os}`, () => {
    test('plain typing is never consumed', () => {
      const r = new Rig({ mac })
      const keys = ['a', 't', 'x', 'j', 'q', '1', '9', ' ', 'Enter', 'Backspace', 'Tab', 'Escape', '/', ':', ',', '-', '+', '=']
      for (const k of keys) {
        expect(r.send(down(k))).toEqual({ consume: false })
        expect(r.send(down(k, 'repeat'))).toEqual({ consume: false })
        expect(r.send(up(k))).toEqual({ consume: false })
      }
      for (const k of ['A', 'T', 'F', '?', '!', '>']) {
        expect(r.send(down(k, 'shift'))).toEqual({ consume: false })
      }
      expect(r.mode).toBe('normal')
    })

    test('Mod+T, Mod+Shift+T, Mod+digit', () => {
      const r = new Rig({ mac })
      expect(r.send(down('t', M))).toEqual({ consume: true, run: { command: 'tab.new' }, changed: false })
      expect(r.send(down(mac ? 't' : 'T', M + '+shift')).run).toEqual({ command: 'tab.reopen' })
      expect(r.send(down('5', M)).run).toEqual({ command: 'tab.go', arg: 5 })
      expect(r.mode).toBe('normal')
    })

    test('the space chord goes to a space and is not a leader tap', () => {
      const r = new Rig({ mac })
      if (mac) {
        expect(r.send(down('3', 'ctrl', 'Digit3'))).toMatchObject({ consume: true, run: { command: 'space.go', arg: 3 } })
        // Option+3 types a character on macOS and must reach the page.
        r.send(altDown())
        expect(r.send(down('£', 'alt', 'Digit3')).consume).toBe(false)
        r.send(altUp())
      } else {
        r.send(altDown())
        expect(r.send(down('3', 'alt'))).toMatchObject({ consume: true, run: { command: 'space.go', arg: 3 } })
        r.send(up('3', 'alt', 'Digit3'))
        r.send(altUp())
      }
      expect(r.mode).toBe('normal')
    })

    test('zoom on US and Norwegian layouts', () => {
      const r = new Rig({ mac })
      expect(r.send(down('+', M + '+shift', 'Equal')).run).toEqual({ command: 'view.zoomIn' })
      expect(r.send(down('=', M, 'Equal')).run).toEqual({ command: 'view.zoomIn' })
      expect(r.send(down('+', M, 'Minus')).run).toEqual({ command: 'view.zoomIn' })
      expect(r.send(down('-', M, 'Minus')).run).toEqual({ command: 'view.zoomOut' })
      expect(r.send(down('-', M, 'Slash')).run).toEqual({ command: 'view.zoomOut' })
    })

    test('unbound chords pass through; keyUp of a chord is not consumed', () => {
      const r = new Rig({ mac })
      expect(r.send(down('c', M))).toEqual({ consume: false })
      expect(r.send(down('a', M))).toEqual({ consume: false })
      r.send(down('t', M))
      expect(r.send(up('t', M))).toEqual({ consume: false })
    })

    test('select-all on a remapped layout does not quit', () => {
      const r = new Rig({ mac })
      expect(r.send(down('a', M, 'KeyQ'))).toEqual({ consume: false })
    })

    test('modifier keys alone are passed through', () => {
      const r = new Rig({ mac })
      for (const [k, code, m] of [
        ['Shift', 'ShiftLeft', 'shift'],
        ['Control', 'ControlLeft', 'ctrl'],
        ['Meta', 'MetaLeft', 'meta'],
        ['Alt', 'AltRight', 'alt'],
        ['CapsLock', 'CapsLock', ''],
      ] as const) {
        expect(r.send(down(k, m, code))).toEqual({ consume: false })
        expect(r.send(up(k, '', code))).toEqual({ consume: false })
      }
      expect(r.mode).toBe('normal')
    })

    test('chord overrides', () => {
      const r = new Rig({ mac, keys: { 'mod+j': 'tab.next', 'Mod+T': null, 'Alt+9': 'space.go:3' } })
      expect(r.send(down('j', M)).run).toEqual({ command: 'tab.next' })
      expect(r.send(down('t', M))).toEqual({ consume: false })
      expect(r.send(down(mac ? 'ª' : '9', 'alt', 'Digit9')).run).toEqual({ command: 'space.go', arg: 3 })
    })

    test('with a text box focused, typing passes and chords still work', () => {
      const r = new Rig({ mac })
      r.text = true
      expect(r.send(down('t'))).toEqual({ consume: false })
      expect(r.send(down(' '))).toEqual({ consume: false })
      expect(r.send(down('Enter'))).toEqual({ consume: false })
      expect(r.send(down('t', M)).run).toEqual({ command: 'tab.new' })
      expect(r.mode).toBe('normal')
    })
  })
}

describe('dead keys and chords (macOS Option+N)', () => {
  test('a user chord on a key that is dead under Option still fires', () => {
    const r = new Rig({ mac: true, keys: { 'Alt+N': 'tab.next' } })
    expect(r.send(down('Dead', 'alt', 'KeyN')).run).toEqual({ command: 'tab.next' })
  })

  test('an unbound dead key passes through in normal mode', () => {
    const r = new Rig({ mac: true })
    expect(r.send(down('Dead', 'alt', 'KeyN'))).toEqual({ consume: false })
    expect(r.send(down('Dead', '', 'Equal'))).toEqual({ consume: false })
  })
})

describe('leader as a chord (Ctrl+Space)', () => {
  const rig = (o: Opts = {}) => new Rig({ leader: 'Ctrl+Space', ...o })

  test('opens the menu and is consumed', () => {
    const r = rig()
    expect(r.send(down(' ', 'ctrl'))).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('leader')
    expect(r.press('t').run).toEqual({ command: 'tab.new' })
  })

  test('pressing it again closes the menu', () => {
    const r = rig()
    r.press(' ', 'ctrl')
    r.press('s')
    expect(r.press(' ', 'ctrl')).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('normal')
    expect(r.path).toEqual([])
  })

  test('auto-repeat does not flicker the menu', () => {
    const r = rig()
    r.send(down(' ', 'ctrl'))
    for (let i = 0; i < 4; i++) expect(r.send(down(' ', 'ctrl+repeat'))).toEqual({ consume: true })
    expect(r.mode).toBe('leader')
  })

  test('tapping Alt no longer does anything', () => {
    const r = rig()
    r.tap()
    expect(r.mode).toBe('normal')
  })

  test('written loosely in settings', () => {
    const r = rig({ leader: ' control + SPACE ' })
    r.press(' ', 'ctrl')
    expect(r.mode).toBe('leader')
  })

  test('with a text box focused it closes the overlay', () => {
    const r = rig()
    r.text = true
    expect(r.send(down(' ', 'ctrl'))).toEqual({ consume: true, run: { command: 'overlay.close' } })
    expect(r.mode).toBe('normal')
  })

  test('leaves hint mode', () => {
    const r = rig()
    r.engine.enterHint()
    expect(r.send(down(' ', 'ctrl'))).toEqual({ consume: true, changed: true, run: { command: 'hint.stop' } })
    expect(r.mode).toBe('normal')
  })

  test('a leader chord without Ctrl/Cmd also toggles', () => {
    const r = rig({ leader: 'F1' })
    expect(r.press('F1').consume).toBe(true)
    expect(r.mode).toBe('leader')
    expect(r.press('F1')).toEqual({ consume: true, changed: true })
    expect(r.mode).toBe('normal')
  })

  test('Mod+Space on macOS', () => {
    const r = rig({ leader: 'Mod+Space', mac: true })
    expect(r.press(' ', 'ctrl').consume).toBe(false)
    expect(r.mode).toBe('normal')
    r.press(' ', 'meta')
    expect(r.mode).toBe('leader')
  })

  test('nonsense leader settings leave no leader and do not throw', () => {
    for (const leader of ['', '   ', 'Hyper+X', 'constructor', '__proto__', 'toString', 'Ctrl+']) {
      let r!: Rig
      expect(() => {
        r = new Rig({ leader })
      }).not.toThrow()
      r.tap()
      r.press('constructor')
      r.press(' ', 'ctrl')
      expect(r.mode).toBe('normal')
      expect(r.press('t', 'ctrl').run).toEqual({ command: 'tab.new' })
    }
  })
})

describe('hint mode', () => {
  const hint = () => {
    const r = new Rig()
    r.engine.enterHint()
    expect(r.mode).toBe('hint')
    return r
  }

  test('printable characters come back as hintKey', () => {
    const r = hint()
    expect(r.press('a')).toEqual({ consume: true, hintKey: 'a' })
    expect(r.press('S', 'shift')).toEqual({ consume: true, hintKey: 'S' })
    expect(r.press('7')).toEqual({ consume: true, hintKey: '7' })
    expect(r.press(';')).toEqual({ consume: true, hintKey: ';' })
    expect(r.mode).toBe('hint')
  })

  test('Backspace comes back as hintKey', () => {
    expect(hint().press('Backspace')).toEqual({ consume: true, hintKey: 'Backspace' })
  })

  test('Escape stops hints and returns to normal', () => {
    const r = hint()
    expect(r.press('Escape')).toEqual({ consume: true, changed: true, run: { command: 'hint.stop' } })
    expect(r.mode).toBe('normal')
    expect(r.press('a')).toEqual({ consume: false })
  })

  test('every other keyDown is consumed without effect', () => {
    const r = hint()
    const events = [
      down('Enter'),
      down('Tab'),
      down(' '),
      down('ArrowDown'),
      down('F5'),
      down('t', 'ctrl'),
      down('w', 'meta'),
      down('1', 'alt'),
      down('ArrowLeft', 'alt'),
      down('q', 'ctrl'),
      down('Dead', '', 'Equal'),
      down('a', 'repeat'),
    ]
    for (const ev of events) {
      const out = r.send(ev)
      expect(out.consume).toBe(true)
      expect(out.run).toBeUndefined()
      expect(r.mode).toBe('hint')
    }
  })

  test('chords are not hint keys', () => {
    const r = hint()
    expect(r.send(down('a', 'ctrl')).hintKey).toBeUndefined()
    expect(r.send(down('a', 'meta')).hintKey).toBeUndefined()
    expect(r.send(down('å', 'alt', 'KeyA')).hintKey).toBeUndefined()
  })

  test('tapping the leader leaves hint mode', () => {
    const r = hint()
    const [d, u] = r.tap()
    expect(d.consume).toBe(false)
    expect(u).toEqual({ consume: false, changed: true, run: { command: 'hint.stop' } })
    expect(r.mode).toBe('normal')
  })

  test('holding Escape does not leak repeats to the page afterwards', () => {
    const r = hint()
    r.send(down('Escape'))
    expect(r.send(down('Escape', 'repeat'))).toEqual({ consume: true })
    r.send(up('Escape'))
    expect(r.press('Escape')).toEqual({ consume: false })
  })

  test('entering hint mode from the leader menu clears the pending path', () => {
    const r = new Rig().leader()
    r.press('s')
    r.engine.enterHint()
    expect(r.mode).toBe('hint')
    expect(r.path).toEqual([])
  })

  test('the f command followed by enterHint, as the main process would do it', () => {
    const r = new Rig().leader()
    expect(r.press('f').run).toEqual({ command: 'hint.open' })
    r.engine.enterHint()
    expect(r.press('a').hintKey).toBe('a')
    expect(r.press('Escape').run).toEqual({ command: 'hint.stop' })
    expect(r.mode).toBe('normal')
  })
})

describe('outcomes are not shared mutable state', () => {
  test('mutating a returned outcome does not affect later ones', () => {
    const r = new Rig()
    const a = r.send(down('a'))
    try {
      ;(a as { consume: boolean }).consume = true
    } catch {
      // frozen is fine too
    }
    expect(r.send(down('b')).consume).toBe(false)
  })
})
