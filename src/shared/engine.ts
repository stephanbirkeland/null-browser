// The key state machine. Pure: it is fed normalised key events and answers
// what should happen, so it can be tested without Electron.
//
// Three layers, in order:
//   1. direct chords (Ctrl/Cmd+T ...), always available;
//   2. the leader menu: one leader key, then plain keys walk a labelled tree;
//   3. hint mode: plain keys pick a link label on the page.
//
// The leader is what makes single-letter keys safe while a website has focus:
// nothing is taken from the page until the leader is pressed, and the default
// leader (tapping Alt on its own) is a key no page or text field uses.

import { bareKey, chordCandidates, isModifierKey, normalizeChord, type KeyEv } from './keys'
import { nodeAt, type Bound, type LeaderNode } from './keymap'

export type Mode = 'normal' | 'leader' | 'hint'

export interface Outcome {
  /** Swallow the event so the page never sees it. */
  consume: boolean
  run?: Bound
  /** Mode or pending sequence changed; the UI needs a refresh. */
  changed?: boolean
  /** A key for the page's link-hint overlay. */
  hintKey?: string
}

/** A modifier tapped on its own: leader name -> physical key code. */
const TAP_CODES: Record<string, string> = {
  alt: 'AltLeft',
  control: 'ControlLeft',
  ctrl: 'ControlLeft',
  shift: 'ShiftLeft',
  meta: 'MetaLeft',
}

/** Longest press, in ms, that still counts as a tap. */
export const TAP_MS = 350

// Shared by every pass-through result, so it must not be mutable.
const PASS: Outcome = Object.freeze({ consume: false })

export class KeyEngine {
  mode: Mode = 'normal'
  path: string[] = []
  /** When the leader modifier went down on its own; null when not armed. */
  private armedAt: number | null = null
  /** Physical key whose auto-repeat must not reach the page after it closed a menu. */
  private swallow: string | null = null
  private readonly tapCode: string | undefined
  private readonly leaderChord: string | null

  constructor(
    private readonly chords: Map<string, Bound>,
    private readonly tree: LeaderNode,
    leader: string,
    mac: boolean,
  ) {
    const name = leader.trim().toLowerCase()
    this.tapCode = Object.prototype.hasOwnProperty.call(TAP_CODES, name) ? TAP_CODES[name] : undefined
    this.leaderChord = this.tapCode ? null : normalizeChord(leader, mac)
  }

  /** The tree node the pending sequence points at. */
  node(): LeaderNode {
    return nodeAt(this.tree, this.path) ?? this.tree
  }

  /** Back to normal mode. Returns true when anything changed. */
  reset(): boolean {
    const changed = this.mode !== 'normal' || this.path.length > 0
    this.mode = 'normal'
    this.path = []
    this.armedAt = null
    return changed
  }

  enterHint(): void {
    this.mode = 'hint'
    this.path = []
  }

  /**
   * @param text true while a text box of the browser's own UI (palette, find)
   *             has focus: plain keys must reach it, so the leader only closes it.
   */
  handle(ev: KeyEv, now: number, text = false): Outcome {
    if (this.tapCode) {
      const tap = this.trackTap(ev, now, this.tapCode)
      if (tap) return this.toggleLeader(text, false)
    }
    if (ev.type !== 'keyDown') {
      if (ev.code === this.swallow) this.swallow = null
      return PASS
    }
    // A dead key (Option+N on macOS) is a real key press, not a modifier.
    if (isModifierKey(ev.key) && ev.key !== 'Dead') return PASS

    // A key held down after it closed the menu must not start typing in the page.
    if (ev.repeat && this.mode === 'normal' && this.swallow !== null && ev.code === this.swallow) {
      return { consume: true }
    }
    if (!ev.repeat) this.swallow = null

    // The leader chord toggles from every mode, so check it before the modes.
    const candidates = chordCandidates(ev)
    if (this.leaderChord && candidates.includes(this.leaderChord)) {
      if (ev.repeat) return { consume: true }
      return this.toggleLeader(text, true)
    }

    if (this.mode === 'hint') {
      if (ev.code) this.swallow = ev.code
      return this.handleHint(ev)
    }

    let changed = false
    if (this.mode === 'leader') {
      // A chord with Ctrl/Cmd leaves the menu and is handled as a normal chord.
      if (!ev.control && !ev.meta) {
        if (ev.code) this.swallow = ev.code
        return this.handleLeader(ev)
      }
      changed = this.reset()
    }

    for (const c of candidates) {
      const bound = this.chords.get(c)
      if (bound) return { consume: true, run: bound, changed }
    }
    return changed ? { consume: false, changed } : PASS
  }

  /** Returns true when the leader modifier was pressed and released alone. */
  private trackTap(ev: KeyEv, now: number, code: string): boolean {
    if (ev.type === 'keyDown') {
      if (ev.code === code) {
        if (!ev.repeat) {
          const others = Number(ev.alt) + Number(ev.control) + Number(ev.shift) + Number(ev.meta)
          this.armedAt = others <= 1 ? now : null
        }
      } else {
        this.armedAt = null
      }
      return false
    }
    if (ev.code !== code) {
      // Another key was involved: it was a chord, not a tap.
      this.armedAt = null
      return false
    }
    const hit = this.armedAt !== null && now - this.armedAt <= TAP_MS
    this.armedAt = null
    return hit
  }

  private toggleLeader(text: boolean, consume: boolean): Outcome {
    if (text) return { consume, run: { command: 'overlay.close' } }
    if (this.mode === 'hint') {
      this.reset()
      return { consume, changed: true, run: { command: 'hint.stop' } }
    }
    if (this.mode === 'leader') {
      this.reset()
      return { consume, changed: true }
    }
    this.mode = 'leader'
    this.path = []
    return { consume, changed: true }
  }

  private handleHint(ev: KeyEv): Outcome {
    if (ev.key === 'Escape') {
      this.reset()
      return { consume: true, changed: true, run: { command: 'hint.stop' } }
    }
    if (ev.control || ev.meta || ev.alt) return { consume: true }
    const k = bareKey(ev)
    if (k && (k.length === 1 || k === 'Backspace')) return { consume: true, hintKey: k }
    return { consume: true }
  }

  private handleLeader(ev: KeyEv): Outcome {
    const k = bareKey(ev)
    if (k === null) return { consume: true } // arrows, function keys: ignore
    if (k === 'Escape') {
      this.reset()
      return { consume: true, changed: true }
    }
    if (k === 'Backspace') {
      if (this.path.length === 0) this.reset()
      else this.path.pop()
      return { consume: true, changed: true }
    }
    const next = nodeAt(this.node(), [k])
    // Auto-repeat only repeats a sticky command; a held group or unknown key does nothing.
    if (ev.repeat && !(next && !next.children && next.command && next.sticky)) return { consume: true }
    if (!next) {
      // Unknown key: close the menu rather than leak the key to the page.
      this.reset()
      return { consume: true, changed: true }
    }
    if (next.children) {
      this.path.push(k)
      return { consume: true, changed: true }
    }
    if (!next.command) return { consume: true }
    if (!next.sticky) this.reset()
    const run: Bound = next.arg === undefined ? { command: next.command } : { command: next.command, arg: next.arg }
    return { consume: true, changed: true, run }
  }
}
