// Contracts shared by the main process, the UI renderer and the preloads.

export interface Settings {
  /** Show assisted key labels: the which-key panel and the hint in the bar. */
  labels: boolean
  /** Milliseconds to wait before the which-key panel appears. 0 = instantly. */
  labelDelay: number
  /**
   * Leader key. Either a modifier to tap on its own ("Alt", "Control",
   * "Shift", "Meta") or a chord such as "Ctrl+Space".
   */
  leader: string
  bar: 'top' | 'bottom' | 'hidden'
  /** Search URL; %s is replaced by the query. */
  search: string
  /** Page opened by nav.home. Empty = blank page. */
  home: string
  /** Restore tabs and spaces on start. */
  restore: boolean
  /** Chord overrides: chord -> command id ("space.go:2" passes an argument), or null to unbind. */
  keys: Record<string, string | null>
  /** Leader sequence overrides: "T p" -> command id, or null to unbind. */
  leaderKeys: Record<string, string | null>
}

export const DEFAULT_SETTINGS: Settings = {
  labels: true,
  labelDelay: 0,
  leader: 'Alt',
  bar: 'top',
  search: 'https://duckduckgo.com/?q=%s',
  home: '',
  restore: true,
  keys: {},
  leaderKeys: {},
}

export interface TabState {
  id: number
  title: string
  url: string
  pinned: boolean
  muted: boolean
  audible: boolean
  loading: boolean
}

export interface SpaceState {
  /** 1-based number shown to the user. */
  n: number
  name: string
  tabs: number
  active: boolean
}

/** One entry in the which-key panel. */
export interface WhichItem {
  key: string
  label: string
  /** Opens a further level instead of running a command. */
  group: boolean
  /** The menu stays open after this key, so it can be repeated. */
  sticky: boolean
}

export type PaletteMode = 'open' | 'tabs' | 'commands' | 'rename'

export type Overlay =
  | { kind: 'none' }
  /** seq changes every time a palette is opened, so the UI can reset its input. */
  | { kind: 'palette'; mode: PaletteMode; initial: string; seq: number }
  | { kind: 'find'; seq: number }

export interface UiState {
  spaces: SpaceState[]
  tabs: TabState[]
  /** Id of the active tab, or -1. */
  activeTab: number
  url: string
  loading: boolean
  /** Zoom in percent. */
  zoom: number
  bookmarked: boolean
  incognito: boolean
  bar: Settings['bar']
  labels: boolean
  /** How the leader key is written in the bar, e.g. "alt". */
  leaderLabel: string
  mode: 'normal' | 'leader' | 'hint'
  /** Keys pressed so far in the leader sequence. */
  pending: string[]
  /** Which-key entries to show; null when the panel is hidden. */
  which: WhichItem[] | null
  overlay: Overlay
  find: { matches: number; active: number }
  /** Short transient message, or ''. */
  notice: string
  /** Height of the window content, for capping panel height. */
  windowHeight: number
}

export interface PaletteItem {
  kind: 'tab' | 'url' | 'command' | 'search'
  title: string
  detail: string
  /** Tab id, URL, command id or search text depending on kind. */
  value: string
}

export interface PaletteSubmit {
  mode: PaletteMode
  text: string
  item: PaletteItem | null
}

export interface FindQuery {
  text: string
  forward: boolean
  /** true = step to the next match of the same text. */
  next: boolean
}

/** API exposed to the UI renderer as window.nb by the UI preload. */
export interface UiBridge {
  onState(cb: (state: UiState) => void): void
  ready(): void
  /** Report the height in CSS pixels the UI currently needs. */
  height(px: number): void
  /** Close any overlay and return focus to the page. */
  close(): void
  suggest(mode: PaletteMode, query: string): Promise<PaletteItem[]>
  submit(payload: PaletteSubmit): void
  find(query: FindQuery): void
  selectTab(id: number): void
  closeTab(id: number): void
  selectSpace(n: number): void
}

/** IPC channel names. */
export const IPC = {
  state: 'ui:state',
  ready: 'ui:ready',
  height: 'ui:height',
  close: 'ui:close',
  suggest: 'ui:suggest',
  submit: 'ui:submit',
  find: 'ui:find',
  selectTab: 'ui:select-tab',
  closeTab: 'ui:close-tab',
  selectSpace: 'ui:select-space',
  // main -> tab preload
  hintStart: 'hint:start',
  hintKey: 'hint:key',
  hintStop: 'hint:stop',
  // tab preload -> main
  hintDone: 'hint:done',
  hintOpen: 'hint:open',
  hintClick: 'hint:click',
} as const

export interface HintStart {
  /** Open the chosen link in a new background tab instead of following it. */
  newTab: boolean
}

/**
 * Sent by the page preload when a label is chosen: main clicks this point with
 * a real mouse event, so the page sees a trusted click with user activation.
 * Coordinates are CSS pixels relative to the viewport (clientX / clientY).
 */
export interface HintClick {
  x: number
  y: number
}

