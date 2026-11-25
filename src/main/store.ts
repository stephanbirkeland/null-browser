// Settings, session, history and bookmarks as small JSON files in the user data directory.
import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { DEFAULT_SETTINGS, type Settings } from '../shared/types'

export interface SavedTab {
  url: string
  title: string
  pinned: boolean
  muted: boolean
}

export interface SavedSession {
  active: number
  spaces: { name: string; active: number; tabs: SavedTab[] }[]
  bounds?: { x: number; y: number; width: number; height: number }
}

export interface Visit {
  url: string
  title: string
  count: number
  last: number
}

export interface Bookmark {
  url: string
  title: string
}

const HISTORY_LIMIT = 5000

function readJson(file: string): unknown {
  try {
    return JSON.parse(readFileSync(file, 'utf8'))
  } catch {
    return undefined
  }
}

function writeJson(file: string, data: unknown): void {
  // Write to a temporary file first so a crash never leaves a half-written file.
  const tmp = file + '.tmp'
  writeFileSync(tmp, JSON.stringify(data, null, 2))
  renameSync(tmp, file)
}

function str(v: unknown, fallback: string): string {
  return typeof v === 'string' ? v : fallback
}

/** Coerce whatever is in settings.json into a valid Settings object. */
export function parseSettings(raw: unknown): Settings {
  const d = DEFAULT_SETTINGS
  const r = (raw && typeof raw === 'object' ? raw : {}) as Record<string, unknown>
  const map = (v: unknown): Record<string, string | null> => {
    const out: Record<string, string | null> = {}
    if (v && typeof v === 'object' && !Array.isArray(v)) {
      for (const [k, val] of Object.entries(v)) {
        if (typeof val === 'string' || val === null) out[k] = val
      }
    }
    return out
  }
  const delay = typeof r.labelDelay === 'number' && r.labelDelay >= 0 ? Math.min(r.labelDelay, 5000) : d.labelDelay
  return {
    labels: typeof r.labels === 'boolean' ? r.labels : d.labels,
    labelDelay: delay,
    leader: str(r.leader, d.leader).trim() || d.leader,
    bar: r.bar === 'top' || r.bar === 'bottom' || r.bar === 'hidden' ? r.bar : d.bar,
    search: str(r.search, d.search) || d.search,
    home: str(r.home, d.home),
    restore: typeof r.restore === 'boolean' ? r.restore : d.restore,
    keys: map(r.keys),
    leaderKeys: map(r.leaderKeys),
  }
}

export class Store {
  settings: Settings
  private history = new Map<string, Visit>()
  private bookmarks: Bookmark[] = []
  private historyDirty = false

  /** @param persist false in incognito: nothing about browsing is written to disk. */
  constructor(
    private readonly dir: string,
    private readonly persist: boolean,
  ) {
    mkdirSync(dir, { recursive: true })
    this.settings = this.loadSettings()
    const visits = readJson(this.file('history.json'))
    if (Array.isArray(visits)) {
      for (const v of visits) {
        if (v && typeof v.url === 'string') {
          this.history.set(v.url, { url: v.url, title: str(v.title, ''), count: Number(v.count) || 1, last: Number(v.last) || 0 })
        }
      }
    }
    const marks = readJson(this.file('bookmarks.json'))
    if (Array.isArray(marks)) {
      this.bookmarks = marks
        .filter((b) => b && typeof b.url === 'string')
        .map((b) => ({ url: b.url, title: str(b.title, '') }))
    }
  }

  private file(name: string): string {
    return join(this.dir, name)
  }

  get settingsPath(): string {
    return this.file('settings.json')
  }

  loadSettings(): Settings {
    const path = this.settingsPath
    this.settings = parseSettings(readJson(path))
    // Create the file on first run so there is something to edit.
    if (!existsSync(path)) this.saveSettings()
    return this.settings
  }

  saveSettings(): void {
    try {
      writeJson(this.settingsPath, this.settings)
    } catch (err) {
      console.error('could not save settings', err)
    }
  }

  loadSession(): SavedSession | null {
    if (!this.persist) return null
    const raw = readJson(this.file('session.json')) as SavedSession | undefined
    if (!raw || !Array.isArray(raw.spaces)) return null
    const spaces = raw.spaces.map((s) => ({
      name: str(s?.name, ''),
      active: Number(s?.active) || 0,
      tabs: (Array.isArray(s?.tabs) ? s.tabs : [])
        .filter((t) => t && typeof t.url === 'string')
        .map((t) => ({ url: t.url, title: str(t.title, ''), pinned: !!t.pinned, muted: !!t.muted })),
    }))
    const b = raw.bounds
    const bounds =
      b && [b.x, b.y, b.width, b.height].every((n) => Number.isFinite(n)) && b.width > 200 && b.height > 150
        ? { x: b.x, y: b.y, width: b.width, height: b.height }
        : undefined
    return { active: Number(raw.active) || 0, spaces, bounds }
  }

  saveSession(session: SavedSession): void {
    if (!this.persist) return
    try {
      writeJson(this.file('session.json'), session)
    } catch (err) {
      console.error('could not save session', err)
    }
  }

  addVisit(url: string, title: string): void {
    if (!this.persist || !/^https?:/.test(url)) return
    const v = this.history.get(url)
    if (v) {
      v.count++
      v.last = Date.now()
      if (title) v.title = title
    } else {
      this.history.set(url, { url, title, count: 1, last: Date.now() })
    }
    this.historyDirty = true
  }

  /** Update the title of an already recorded visit (titles arrive after navigation). */
  setTitle(url: string, title: string): void {
    const v = this.history.get(url)
    if (v && title && v.title !== title) {
      v.title = title
      this.historyDirty = true
    }
  }

  flushHistory(): void {
    if (!this.persist || !this.historyDirty) return
    this.historyDirty = false
    let visits = [...this.history.values()]
    if (visits.length > HISTORY_LIMIT) {
      visits = visits.sort((a, b) => b.last - a.last).slice(0, HISTORY_LIMIT)
      this.history = new Map(visits.map((v) => [v.url, v]))
    }
    try {
      writeJson(this.file('history.json'), visits)
    } catch (err) {
      console.error('could not save history', err)
    }
  }

  isBookmarked(url: string): boolean {
    return this.bookmarks.some((b) => b.url === url)
  }

  /** Returns true when the page is bookmarked after the call. */
  toggleBookmark(url: string, title: string): boolean {
    const i = this.bookmarks.findIndex((b) => b.url === url)
    if (i >= 0) this.bookmarks.splice(i, 1)
    else this.bookmarks.push({ url, title })
    try {
      writeJson(this.file('bookmarks.json'), this.bookmarks)
    } catch (err) {
      console.error('could not save bookmarks', err)
    }
    return i < 0
  }

  /** Bookmarks and history matching every word of the query, best first. */
  search(query: string, limit: number): { url: string; title: string; bookmark: boolean }[] {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean)
    if (words.length === 0) return []
    const match = (url: string, title: string) => {
      const hay = (url + ' ' + title).toLowerCase()
      return words.every((w) => hay.includes(w))
    }
    const out: { url: string; title: string; bookmark: boolean }[] = []
    const seen = new Set<string>()
    for (const b of this.bookmarks) {
      if (match(b.url, b.title) && !seen.has(b.url)) {
        seen.add(b.url)
        out.push({ url: b.url, title: b.title, bookmark: true })
      }
    }
    const now = Date.now()
    const day = 86_400_000
    // Frequently and recently visited pages rank first.
    const score = (v: Visit) => v.count / (1 + (now - v.last) / (7 * day))
    const visits = [...this.history.values()].filter((v) => !seen.has(v.url) && match(v.url, v.title))
    visits.sort((a, b) => score(b) - score(a))
    for (const v of visits) out.push({ url: v.url, title: v.title, bookmark: false })
    return out.slice(0, limit)
  }
}
