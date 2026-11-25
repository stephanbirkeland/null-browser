import { describe, expect, test } from 'bun:test'
import {
  buildChords,
  buildTree,
  COMMANDS,
  HIDDEN_COMMANDS,
  isCommand,
  nodeAt,
  parseBinding,
  shortcutIndex,
  whichItems,
  type LeaderNode,
} from '../src/shared/keymap'
import { chordCandidates, normalizeChord } from '../src/shared/keys'
import { down, mod } from './helpers'

const chords = (keys: Record<string, unknown> = {}, mac = false) =>
  buildChords({ keys: keys as Record<string, string | null> }, mac)
const tree = (leaderKeys: Record<string, unknown> = {}) =>
  buildTree({ leaderKeys: leaderKeys as Record<string, string | null> })

/** What a key event runs through the direct chords, the way the engine looks it up. */
function hit(map: ReturnType<typeof buildChords>, ev: ReturnType<typeof down>) {
  for (const c of chordCandidates(ev)) {
    const b = map.get(c)
    if (b) return b
  }
  return undefined
}

describe('isCommand / parseBinding', () => {
  test('known ids only', () => {
    expect(isCommand('tab.new')).toBe(true)
    expect(isCommand('tab.nope')).toBe(false)
    expect(isCommand('')).toBe(false)
    for (const k of ['constructor', '__proto__', 'toString', 'hasOwnProperty']) expect(isCommand(k)).toBe(false)
  })

  test('plain command and command with argument', () => {
    expect(parseBinding('tab.next')).toEqual({ command: 'tab.next' })
    expect(parseBinding('space.go:3')).toEqual({ command: 'space.go', arg: 3 })
    expect(parseBinding('tab.go:9')).toEqual({ command: 'tab.go', arg: 9 })
  })

  test('invalid bindings are null', () => {
    expect(parseBinding('')).toBeNull()
    expect(parseBinding('nope')).toBeNull()
    expect(parseBinding('constructor')).toBeNull()
    expect(parseBinding('__proto__:1')).toBeNull()
    expect(parseBinding('space.go:x')).toBeNull()
    expect(parseBinding('space.go:1.5')).toBeNull()
    expect(parseBinding(':3')).toBeNull()
  })

  test('a missing or malformed argument is not silently read as a number', () => {
    expect(parseBinding('space.go:')).toBeNull()
    expect(parseBinding('space.go: ')).toBeNull()
    expect(parseBinding('space.go:2:3')).toBeNull()
    expect(parseBinding('space.go:1e3')).toBeNull()
    expect(parseBinding('space.go:0x10')).toBeNull()
    expect(parseBinding('space.go:Infinity')).toBeNull()
  })
})

describe('COMMANDS', () => {
  test('every hidden command exists', () => {
    for (const id of HIDDEN_COMMANDS) expect(isCommand(id)).toBe(true)
  })
  test('every command has a non-empty label', () => {
    for (const label of Object.values(COMMANDS)) expect(label.length).toBeGreaterThan(0)
  })
})

for (const mac of [false, true]) {
  const os = mac ? 'macOS' : 'Windows/Linux'
  const M = mod(mac)

  describe(`default chords on ${os}`, () => {
    const map = chords({}, mac)

    test('all keys are canonical', () => {
      for (const c of map.keys()) expect(normalizeChord(c, mac)).toBe(c)
    })

    test('tabs', () => {
      expect(hit(map, down('t', M))).toEqual({ command: 'tab.new' })
      expect(hit(map, down('w', M))).toEqual({ command: 'tab.close' })
      expect(hit(map, down(mac ? 't' : 'T', M + '+shift'))).toEqual({ command: 'tab.reopen' })
      expect(hit(map, down('Tab', 'ctrl'))).toEqual({ command: 'tab.next' })
      expect(hit(map, down('Tab', 'ctrl+shift'))).toEqual({ command: 'tab.prev' })
    })

    test('Mod+1..9 goes to tab n', () => {
      for (let n = 1; n <= 9; n++) {
        expect(hit(map, down(String(n), M))).toEqual({ command: 'tab.go', arg: n })
      }
    })

    test('Mod+0 resets zoom and is not a tab', () => {
      expect(hit(map, down('0', M))).toEqual({ command: 'view.zoomReset' })
    })

    test('Ctrl+1..9 (macOS) or Alt+1..9 goes to space n', () => {
      for (let n = 1; n <= 9; n++) {
        expect(hit(map, down(String(n), mac ? 'ctrl' : 'alt', 'Digit' + n))).toEqual({ command: 'space.go', arg: n })
      }
    })

    test('Option+digit on macOS is left for typing characters', () => {
      if (!mac) return
      // Norwegian layout: Option+7/8/9 type | [ ]
      for (const [key, n] of [['|', 7], ['[', 8], [']', 9], ['¡', 1]] as const) {
        expect(hit(map, down(key, 'alt', 'Digit' + n))).toBeUndefined()
      }
    })

    test('zoom on a US layout', () => {
      expect(hit(map, down('+', M + '+shift', 'Equal'))).toEqual({ command: 'view.zoomIn' })
      expect(hit(map, down('=', M, 'Equal'))).toEqual({ command: 'view.zoomIn' })
      expect(hit(map, down('-', M, 'Minus'))).toEqual({ command: 'view.zoomOut' })
    })

    test('zoom on a Norwegian layout', () => {
      expect(hit(map, down('+', M, 'Minus'))).toEqual({ command: 'view.zoomIn' })
      expect(hit(map, down('-', M, 'Slash'))).toEqual({ command: 'view.zoomOut' })
    })

    test('history navigation', () => {
      if (mac) {
        expect(hit(map, down('[', M))).toEqual({ command: 'nav.back' })
        expect(hit(map, down(']', M))).toEqual({ command: 'nav.forward' })
        expect(hit(map, down('å', M, 'BracketLeft'))).toEqual({ command: 'nav.back' })
      } else {
        expect(hit(map, down('ArrowLeft', 'alt'))).toEqual({ command: 'nav.back' })
        expect(hit(map, down('ArrowRight', 'alt'))).toEqual({ command: 'nav.forward' })
      }
    })

    test('fullscreen', () => {
      if (mac) expect(hit(map, down('f', 'ctrl+meta'))).toEqual({ command: 'view.fullscreen' })
      else expect(hit(map, down('F11'))).toEqual({ command: 'view.fullscreen' })
    })

    test('the other platform\'s Mod does nothing', () => {
      expect(hit(map, down('t', mac ? 'ctrl' : 'meta'))).toBeUndefined()
    })

    test('plain typing is not bound', () => {
      for (const k of ['a', 't', 'T', '1', ' ', 'Enter', 'Backspace', 'Escape', 'Tab', '+', '-', '=', '?', 'ArrowLeft']) {
        expect(hit(map, down(k))).toBeUndefined()
        expect(hit(map, down(k, 'shift'))).toBeUndefined()
      }
    })

    test('select-all on AZERTY (physical KeyQ) is not quit', () => {
      expect(hit(map, down('a', M, 'KeyQ'))).toBeUndefined()
      expect(hit(map, down('q', M, 'KeyA'))).toEqual({ command: 'app.quit' })
    })

    test('every default chord targets a real command', () => {
      for (const b of map.values()) expect(isCommand(b.command)).toBe(true)
    })
  })

  describe(`chord overrides on ${os}`, () => {
    test('add, rebind with argument, and unbind', () => {
      const map = chords({ 'mod+j': 'tab.next', 'Mod+T': null, 'Alt+9': 'space.go:3' }, mac)
      expect(hit(map, down('j', M))).toEqual({ command: 'tab.next' })
      expect(hit(map, down('t', M))).toBeUndefined()
      expect(hit(map, down(mac ? 'ª' : '9', 'alt', 'Digit9'))).toEqual({ command: 'space.go', arg: 3 })
      // Untouched defaults survive.
      expect(hit(map, down('w', M))).toEqual({ command: 'tab.close' })
      expect(hit(map, down(mac ? 't' : 'T', M + '+shift'))).toEqual({ command: 'tab.reopen' })
    })

    test('an override written differently still replaces the default', () => {
      const map = chords({ 'shift+MOD+t': 'tab.duplicate' }, mac)
      expect(hit(map, down(mac ? 't' : 'T', M + '+shift'))).toEqual({ command: 'tab.duplicate' })
      expect(map.size).toBe(chords({}, mac).size)
    })

    test('invalid entries are ignored and leave defaults alone', () => {
      const before = chords({}, mac)
      let map = before
      expect(() => {
        map = chords(
          {
            'Mod+T': 'no.such.command',
            'Mod+W': 'constructor',
            'Mod+L': 42,
            'Mod+K': {},
            'Mod+F': undefined,
            'Hyper+X': 'tab.new',
            '': 'tab.new',
            'Ctrl+': 'tab.new',
            'Mod+R': 'space.go:abc',
            '__proto__': 'tab.new',
            'Mod+constructor': 'bogus',
          },
          mac,
        )
      }).not.toThrow()
      expect([...map]).toEqual([...before])
    })

    test('missing keys object is tolerated', () => {
      expect(() => buildChords({} as never, mac)).not.toThrow()
      expect(() => buildChords({ keys: null } as never, mac)).not.toThrow()
    })
  })
}

describe('default leader tree', () => {
  const root = tree()

  test('top-level commands', () => {
    expect(nodeAt(root, ['t'])?.command).toBe('tab.new')
    expect(nodeAt(root, ['x'])?.command).toBe('tab.close')
    expect(nodeAt(root, ['F'])?.command).toBe('hint.newtab')
    expect(nodeAt(root, ['f'])?.command).toBe('hint.open')
  })

  test('case matters: T is a group, t is a command', () => {
    expect(nodeAt(root, ['T'])?.children).toBeDefined()
    expect(nodeAt(root, ['T'])?.command).toBeUndefined()
    expect(nodeAt(root, ['T', 'p'])?.command).toBe('tab.pin')
  })

  test('digits go to spaces, nested digits move the tab', () => {
    for (let n = 1; n <= 9; n++) {
      expect(nodeAt(root, [String(n)])).toMatchObject({ command: 'space.go', arg: n })
      expect(nodeAt(root, ['s', 'm', String(n)])).toMatchObject({ command: 'tab.toSpace', arg: n })
    }
    expect(nodeAt(root, ['0'])).toBeNull()
  })

  test('sticky entries', () => {
    for (const path of [['j'], ['k'], ['h'], ['l'], ['T', '<'], ['T', '>'], ['s', 'n'], ['v', '+'], ['v', '-']]) {
      expect(nodeAt(root, path)?.sticky).toBe(true)
    }
    for (const path of [['t'], ['x'], ['q'], ['v', '0'], ['T', 'p']]) {
      expect(nodeAt(root, path)?.sticky).toBeFalsy()
    }
  })

  test('every node is a group or a valid command, never both, and labelled', () => {
    const walk = (node: LeaderNode) => {
      expect(node.label.length).toBeGreaterThan(0)
      if (node.children) {
        expect(node.command).toBeUndefined()
        expect(Object.keys(node.children).length).toBeGreaterThan(0)
        for (const [key, child] of Object.entries(node.children)) {
          // Only keys the engine can actually deliver.
          expect(key.length === 1 || ['Space', 'Enter', 'Tab'].includes(key)).toBe(true)
          walk(child)
        }
      } else {
        expect(isCommand(node.command ?? '')).toBe(true)
      }
    }
    walk(root)
  })

  test('each build is a fresh tree', () => {
    const a = tree({ x: 'tab.pin' })
    expect(nodeAt(a, ['x'])?.command).toBe('tab.pin')
    expect(nodeAt(tree(), ['x'])?.command).toBe('tab.close')
  })
})

describe('nodeAt', () => {
  const root = tree()

  test('empty path is the root; unknown paths are null', () => {
    expect(nodeAt(root, [])).toBe(root)
    expect(nodeAt(root, ['Z'])).toBeNull()
    expect(nodeAt(root, ['t', 'x'])).toBeNull()
    expect(nodeAt(root, ['T', 'nope'])).toBeNull()
  })

  test('inherited object members are not tree entries', () => {
    for (const k of ['constructor', '__proto__', 'toString', 'hasOwnProperty', 'valueOf']) {
      expect(nodeAt(root, [k])).toBeNull()
      expect(nodeAt(root, ['T', k])).toBeNull()
    }
  })
})

describe('leader overrides', () => {
  test('unbind, bind in a new group, and replace', () => {
    const root = tree({ 'T p': null, 'g h': 'nav.home', x: 'tab.pin' })
    expect(nodeAt(root, ['T', 'p'])).toBeNull()
    expect(nodeAt(root, ['T', 'm'])?.command).toBe('tab.mute')
    expect(nodeAt(root, ['g'])?.children).toBeDefined()
    expect(nodeAt(root, ['g', 'h'])).toMatchObject({ command: 'nav.home', label: COMMANDS['nav.home'] })
    expect(nodeAt(root, ['x'])?.command).toBe('tab.pin')
  })

  test('arguments are kept and shown in the label', () => {
    const root = tree({ 'g 3': 'space.go:3' })
    expect(nodeAt(root, ['g', '3'])).toMatchObject({ command: 'space.go', arg: 3 })
    expect(nodeAt(root, ['g', '3'])?.label).toContain('3')
  })

  test('extra whitespace in the path is ignored', () => {
    const root = tree({ '  g   h  ': 'nav.home' })
    expect(nodeAt(root, ['g', 'h'])?.command).toBe('nav.home')
  })

  test('a path through an existing command is refused until that command is unbound', () => {
    expect(nodeAt(tree({ 't a': 'nav.home' }), ['t'])?.command).toBe('tab.new')
    const root = tree({ t: null, 't a': 'nav.home' })
    expect(nodeAt(root, ['t', 'a'])?.command).toBe('nav.home')
  })

  test('invalid commands are ignored and do not leave empty groups behind', () => {
    const root = tree({ 'z q': 'no.such.command', 'y y y': 42, x: 'bogus', 'w w': 'space.go:abc' })
    expect(nodeAt(root, ['z'])).toBeNull()
    expect(nodeAt(root, ['w'])).toBeNull()
    expect(nodeAt(root, ['y'])?.command).toBe('url.copy')
    expect(nodeAt(root, ['x'])?.command).toBe('tab.close')
    expect(root).toEqual(tree())
  })

  test('unbinding something that does not exist changes nothing', () => {
    expect(tree({ 'z q': null, Z: null, 'T Z': null, 'a b c d': null })).toEqual(tree())
  })

  test('empty and prototype-ish paths do not throw or corrupt the tree', () => {
    let root = tree()
    expect(() => {
      root = tree({
        '': 'tab.new',
        '   ': 'tab.new',
        __proto__x: 'tab.new',
        constructor: null,
        'constructor x': 'tab.pin',
        toString: null,
        'toString x': null,
        'hasOwnProperty a': 'bogus',
      })
    }).not.toThrow()
    // JSON.parse yields "__proto__" as an own key; an object literal would not.
    const parsed = JSON.parse('{"__proto__": "tab.pin", "__proto__ a": "tab.pin", "T __proto__": "tab.pin"}')
    expect(() => {
      root = tree(parsed)
    }).not.toThrow()
    expect(root).toEqual(tree())
    expect(Object.getPrototypeOf(root.children)).toBe(Object.prototype)
    expect(Object.getPrototypeOf(root.children!.T!.children)).toBe(Object.prototype)
    expect(({} as Record<string, unknown>).command).toBeUndefined()
  })

  test('missing leaderKeys object is tolerated', () => {
    expect(() => buildTree({} as never)).not.toThrow()
    expect(() => buildTree({ leaderKeys: null } as never)).not.toThrow()
  })
})

describe('whichItems', () => {
  const root = tree()

  test('lists root entries with group and sticky flags', () => {
    const items = whichItems(root)
    expect(items.find((i) => i.key === 't')).toEqual({ key: 't', label: 'new tab', group: false, sticky: false })
    expect(items.find((i) => i.key === 'j')).toMatchObject({ sticky: true, group: false })
    expect(items.find((i) => i.key === 'T')).toEqual({ key: 'T', label: 'tab', group: true, sticky: false })
  })

  test('a digit range is one "1-9" entry', () => {
    const items = whichItems(root)
    expect(items.filter((i) => i.key === '1-9')).toHaveLength(1)
    for (const d of '123456789') expect(items.find((i) => i.key === d)).toBeUndefined()
    expect(whichItems(nodeAt(root, ['s', 'm'])!)).toEqual([
      { key: '1-9', label: 'move tab to space', group: false, sticky: false },
    ])
  })

  test('keys are unique at every level', () => {
    const walk = (node: LeaderNode) => {
      const keys = whichItems(node).map((i) => i.key)
      expect(new Set(keys).size).toBe(keys.length)
      for (const child of Object.values(node.children ?? {})) if (child.children) walk(child)
    }
    walk(root)
  })

  test('a leaf has no items; overrides show up', () => {
    expect(whichItems(nodeAt(root, ['t'])!)).toEqual([])
    const custom = tree({ 'T p': null, 'g h': 'nav.home' })
    expect(whichItems(nodeAt(custom, ['T'])!).find((i) => i.key === 'p')).toBeUndefined()
    expect(whichItems(custom).find((i) => i.key === 'g')).toMatchObject({ group: true })
    expect(whichItems(nodeAt(custom, ['g'])!)).toEqual([{ key: 'h', label: 'home page', group: false, sticky: false }])
  })
})

describe('shortcutIndex', () => {
  const index = shortcutIndex(chords({}, false), tree(), 'alt')

  test('lists leader sequences and chords for a command', () => {
    expect(index.get('tab.new')).toEqual(['alt t', 'Ctrl+T'])
    expect(index.get('tab.pin')).toEqual(['alt T p'])
    expect(index.get('nav.reload')).toEqual(['alt r', 'Ctrl+R', 'F5'])
    expect(index.get('view.zoomIn')).toEqual(['alt v +', 'Ctrl+Plus', 'Ctrl+='])
  })

  test('digit ranges appear once; argument chords are left out', () => {
    expect(index.get('space.go')).toEqual(['alt 1-9'])
    expect(index.get('tab.toSpace')).toEqual(['alt s m 1-9'])
    expect(index.get('tab.go')).toBeUndefined()
  })

  test('no duplicates, and only real commands', () => {
    for (const [cmd, list] of index) {
      expect(isCommand(cmd)).toBe(true)
      expect(new Set(list).size).toBe(list.length)
    }
  })

  test('follows overrides', () => {
    const idx = shortcutIndex(chords({ 'Mod+T': null, 'mod+j': 'tab.next' }, true), tree({ t: null, 'g h': 'nav.home' }), 'opt')
    expect(idx.get('tab.new')).toBeUndefined()
    expect(idx.get('tab.next')).toEqual(['opt j', 'Ctrl+Tab', 'Meta+J'])
    expect(idx.get('nav.home')).toEqual(['opt g h', 'Alt+Home'])
  })
})
