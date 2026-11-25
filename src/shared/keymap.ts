// Commands and the default key bindings. Pure data plus merge helpers.

import { normalizeChord } from './keys'
import type { Settings, WhichItem } from './types'

/** Every command, with the label shown in the which-key panel and palette. */
export const COMMANDS = {
  'tab.new': 'new tab',
  'tab.close': 'close tab',
  'tab.reopen': 'reopen closed tab',
  'tab.next': 'next tab',
  'tab.prev': 'previous tab',
  'tab.go': 'go to tab',
  'tab.duplicate': 'duplicate tab',
  'tab.pin': 'pin / unpin tab',
  'tab.mute': 'mute / unmute tab',
  'tab.closeOthers': 'close other tabs',
  'tab.moveLeft': 'move tab left',
  'tab.moveRight': 'move tab right',
  'tab.toSpace': 'move tab to space',
  'nav.back': 'back',
  'nav.forward': 'forward',
  'nav.reload': 'reload',
  'nav.hardReload': 'reload ignoring cache',
  'nav.stop': 'stop loading',
  'nav.home': 'home page',
  'palette.open': 'open URL or search',
  'palette.edit': 'edit current URL',
  'palette.tabs': 'switch tab',
  'palette.commands': 'all commands',
  'find.open': 'find in page',
  'hint.open': 'follow link',
  'hint.newtab': 'follow link in new tab',
  'hint.stop': 'cancel link labels',
  'overlay.close': 'close overlay',
  'space.go': 'go to space',
  'space.next': 'next space',
  'space.prev': 'previous space',
  'space.rename': 'rename space',
  'view.zoomIn': 'zoom in',
  'view.zoomOut': 'zoom out',
  'view.zoomReset': 'reset zoom',
  'view.fullscreen': 'fullscreen',
  'view.bar': 'move / hide bar',
  'view.devtools': 'developer tools',
  'view.source': 'view source',
  'page.print': 'print',
  'url.copy': 'copy URL',
  'url.paste': 'paste and go',
  'bookmark.toggle': 'bookmark / unbookmark',
  'settings.labels': 'toggle key labels',
  'settings.edit': 'open settings file',
  'settings.reload': 'reload settings',
  'app.quit': 'quit',
} as const

export type CommandId = keyof typeof COMMANDS

/** Commands that need an argument or make no sense in the command palette. */
export const HIDDEN_COMMANDS: ReadonlySet<string> = new Set([
  'tab.go',
  'tab.toSpace',
  'space.go',
  'hint.stop',
  'overlay.close',
])

export interface Bound {
  command: CommandId
  arg?: number
}

export interface LeaderNode {
  label: string
  command?: CommandId
  arg?: number
  sticky?: boolean
  /** Not listed in the which-key panel (e.g. digits 2-9 of a range). */
  hidden?: boolean
  /** Key text to show instead of the real key (e.g. "1-9"). */
  display?: string
  children?: Record<string, LeaderNode>
}

export function isCommand(id: string): id is CommandId {
  return Object.prototype.hasOwnProperty.call(COMMANDS, id)
}

/** Parse "space.go:2" into a binding. */
export function parseBinding(text: string): Bound | null {
  const parts = text.split(':').map((p) => p.trim())
  const [id, rawArg] = parts
  if (parts.length > 2 || !id || !isCommand(id)) return null
  if (rawArg === undefined) return { command: id }
  // Digits only: Number('') is 0 and Number('1e3') is 1000.
  return /^-?\d+$/.test(rawArg) ? { command: id, arg: Number(rawArg) } : null
}

const DIGITS = ['1', '2', '3', '4', '5', '6', '7', '8', '9']

function defaultChordList(mac: boolean): [string, CommandId, number?][] {
  const list: [string, CommandId, number?][] = [
    ['Mod+T', 'tab.new'],
    ['Mod+W', 'tab.close'],
    ['Mod+Shift+T', 'tab.reopen'],
    ['Ctrl+Tab', 'tab.next'],
    ['Ctrl+Shift+Tab', 'tab.prev'],
    ['Mod+L', 'palette.edit'],
    ['Mod+K', 'palette.open'],
    ['Mod+Shift+A', 'palette.tabs'],
    ['Mod+Shift+P', 'palette.commands'],
    ['Mod+F', 'find.open'],
    ['Mod+R', 'nav.reload'],
    ['F5', 'nav.reload'],
    ['Mod+Shift+R', 'nav.hardReload'],
    ['Alt+Home', 'nav.home'],
    ['Mod+Plus', 'view.zoomIn'],
    ['Mod+=', 'view.zoomIn'],
    ['Mod+-', 'view.zoomOut'],
    ['Mod+0', 'view.zoomReset'],
    ['F12', 'view.devtools'],
    ['Mod+U', 'view.source'],
    ['Mod+P', 'page.print'],
    ['Mod+D', 'bookmark.toggle'],
    ['Mod+Shift+C', 'url.copy'],
    ['Mod+Shift+V', 'url.paste'],
    ['Mod+Q', 'app.quit'],
  ]
  if (mac) {
    list.push(['Mod+[', 'nav.back'], ['Mod+]', 'nav.forward'], ['Ctrl+Meta+F', 'view.fullscreen'])
  } else {
    list.push(['Alt+Left', 'nav.back'], ['Alt+Right', 'nav.forward'], ['F11', 'view.fullscreen'])
  }
  // On macOS Option+digit types characters ("|", "[", "]" on Nordic layouts),
  // so spaces use Ctrl there.
  const spaceMod = mac ? 'Ctrl' : 'Alt'
  for (const d of DIGITS) {
    list.push([`Mod+${d}`, 'tab.go', Number(d)], [`${spaceMod}+${d}`, 'space.go', Number(d)])
  }
  return list
}

/** Direct chords, after applying the user's overrides. Keys are canonical chords. */
export function buildChords(settings: Pick<Settings, 'keys'>, mac: boolean): Map<string, Bound> {
  const map = new Map<string, Bound>()
  for (const [chord, command, arg] of defaultChordList(mac)) {
    const c = normalizeChord(chord, mac)
    if (c) map.set(c, arg === undefined ? { command } : { command, arg })
  }
  for (const [chord, target] of Object.entries(settings.keys ?? {})) {
    const c = normalizeChord(chord, mac)
    if (!c) continue
    if (target === null) {
      map.delete(c)
      continue
    }
    const bound = typeof target === 'string' ? parseBinding(target) : null
    if (bound) map.set(c, bound)
  }
  return map
}

function leaf(command: CommandId, extra: Partial<LeaderNode> = {}): LeaderNode {
  return { label: COMMANDS[command], command, ...extra }
}

function digitRange(command: CommandId, label: string): Record<string, LeaderNode> {
  const out: Record<string, LeaderNode> = {}
  for (const d of DIGITS) {
    out[d] = { label, command, arg: Number(d), hidden: d !== '1', display: '1-9' }
  }
  return out
}

function defaultTree(): LeaderNode {
  return {
    label: 'keys',
    children: {
      o: leaf('palette.open'),
      e: leaf('palette.edit'),
      t: leaf('tab.new'),
      x: leaf('tab.close'),
      u: leaf('tab.reopen'),
      j: leaf('tab.next', { sticky: true }),
      k: leaf('tab.prev', { sticky: true }),
      h: leaf('nav.back', { sticky: true }),
      l: leaf('nav.forward', { sticky: true }),
      r: leaf('nav.reload'),
      f: leaf('hint.open'),
      F: leaf('hint.newtab'),
      b: leaf('palette.tabs'),
      '/': leaf('find.open'),
      ':': leaf('palette.commands'),
      y: leaf('url.copy'),
      p: leaf('url.paste'),
      m: leaf('bookmark.toggle'),
      ...digitRange('space.go', 'go to space'),
      T: {
        label: 'tab',
        children: {
          p: leaf('tab.pin'),
          m: leaf('tab.mute'),
          d: leaf('tab.duplicate'),
          o: leaf('tab.closeOthers'),
          '<': leaf('tab.moveLeft', { sticky: true }),
          '>': leaf('tab.moveRight', { sticky: true }),
        },
      },
      s: {
        label: 'space',
        children: {
          n: leaf('space.next', { sticky: true }),
          p: leaf('space.prev', { sticky: true }),
          r: leaf('space.rename'),
          m: { label: 'move tab to space', children: digitRange('tab.toSpace', 'move tab to space') },
        },
      },
      v: {
        label: 'view',
        children: {
          '+': leaf('view.zoomIn', { sticky: true }),
          '-': leaf('view.zoomOut', { sticky: true }),
          '0': leaf('view.zoomReset'),
          f: leaf('view.fullscreen'),
          b: leaf('view.bar', { sticky: true }),
          d: leaf('view.devtools'),
          s: leaf('view.source'),
          p: leaf('page.print'),
        },
      },
      ',': {
        label: 'settings',
        children: {
          l: leaf('settings.labels'),
          e: leaf('settings.edit'),
          r: leaf('settings.reload'),
        },
      },
      q: leaf('app.quit'),
    },
  }
}

function own(children: Record<string, LeaderNode> | undefined, key: string): LeaderNode | undefined {
  return children && Object.prototype.hasOwnProperty.call(children, key) ? children[key] : undefined
}

/** The leader tree, after applying the user's "T p": "command" overrides. */
export function buildTree(settings: Pick<Settings, 'leaderKeys'>): LeaderNode {
  const root = defaultTree()
  for (const [path, target] of Object.entries(settings.leaderKeys ?? {})) {
    const keys = path.split(/\s+/).filter(Boolean)
    // "__proto__" as a key would replace the prototype of the children object.
    if (keys.includes('__proto__')) continue
    const last = keys.pop()
    if (!last) continue
    const bound = typeof target === 'string' ? parseBinding(target) : null
    // Nothing to bind: do not create empty groups along the way.
    if (target !== null && !bound) continue
    let node = root
    let ok = true
    for (const k of keys) {
      const next = own(node.children, k)
      if (next && !next.children) {
        ok = false // a command is already bound on the way; unbind it first
        break
      }
      if (!next) {
        if (target === null) {
          ok = false // unbinding something that does not exist
          break
        }
        node.children ??= {}
        node.children[k] = { label: k, children: {} }
      }
      node = node.children![k]!
    }
    if (!ok) continue
    node.children ??= {}
    if (target === null || !bound) {
      delete node.children[last]
      continue
    }
    const label = COMMANDS[bound.command] + (bound.arg === undefined ? '' : ` ${bound.arg}`)
    node.children[last] = { label, command: bound.command, arg: bound.arg }
  }
  return root
}

/** Walk the tree along a key path. Null when the path does not exist. */
export function nodeAt(root: LeaderNode, path: readonly string[]): LeaderNode | null {
  let node: LeaderNode = root
  for (const k of path) {
    const next = own(node.children, k)
    if (!next) return null
    node = next
  }
  return node
}

/** The entries to list in the which-key panel for a node. */
export function whichItems(node: LeaderNode): WhichItem[] {
  const items: WhichItem[] = []
  for (const [key, child] of Object.entries(node.children ?? {})) {
    if (child.hidden) continue
    items.push({
      key: child.display ?? key,
      label: child.label,
      group: !!child.children,
      sticky: !!child.sticky,
    })
  }
  return items
}

/** command id -> the shortcuts that reach it, for the command palette. */
export function shortcutIndex(chords: Map<string, Bound>, tree: LeaderNode, leaderLabel: string): Map<string, string[]> {
  const index = new Map<string, string[]>()
  const add = (cmd: string, text: string) => {
    const list = index.get(cmd) ?? []
    if (!list.includes(text)) list.push(text)
    index.set(cmd, list)
  }
  const walk = (node: LeaderNode, path: string[]) => {
    for (const [key, child] of Object.entries(node.children ?? {})) {
      if (child.hidden) continue
      const next = [...path, child.display ?? key]
      if (child.children) walk(child, next)
      else if (child.command) add(child.command, [leaderLabel, ...next].join(' '))
    }
  }
  walk(tree, [])
  for (const [chord, bound] of chords) {
    if (bound.arg === undefined) add(bound.command, chord)
  }
  return index
}
