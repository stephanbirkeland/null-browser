# null

A minimal, keyboard-driven browser for macOS, Windows and Linux. One thin bar, the page, and a key system that stays out of the website's way.

Built on Electron (Chromium), written in TypeScript.

## The key system

Websites own the keyboard while they have focus: letters type, space scrolls, and web apps keep their own shortcuts. null takes nothing from the page until you ask, through three layers:

1. **Chords** you already know: `Ctrl/Cmd+T`, `Ctrl/Cmd+W`, `Ctrl/Cmd+L`, `Ctrl+Tab` and so on. They always work.
2. **The leader menu.** Tap **Alt** (Option on macOS) on its own. A panel lists every next key with a label; press one. Groups (`+tab`, `+space`, `+view`, `+settings`) open a further level. Keys marked `↻` keep the menu open so they can be repeated (`j j j` to walk tabs). `Esc` closes, `Backspace` goes up a level.
3. **Link labels.** `Alt` then `f` puts a letter on every link and button; type it to follow. `F` opens the link in a background tab.

The leader works everywhere, including inside text fields, because a lone Alt tap is a key no page uses. Holding Alt for a chord (`Alt+1`) or for typing a symbol does not trigger it.

### Assisted labels

The which-key panel and the `alt · keys` reminder in the bar are the assisted labels. They are a setting:

- `Alt` `,` `l` toggles them, or set `"labels": false` in the settings file.
- `"labelDelay": 400` shows the panel only if you hesitate for 400 ms, so known sequences never flash it.

With labels off the keys work exactly the same; the bar still shows the pending sequence.

Forgot a key entirely? `Ctrl/Cmd+Shift+P` (or `Alt` `:`) lists every command with its shortcuts, and runs the one you pick.

### Leader keys

| Keys | Action | Keys | Action |
|------|--------|------|--------|
| `o` | open URL or search | `f` / `F` | follow link / in new tab |
| `e` | edit current URL | `/` | find in page |
| `t` | new tab | `:` | all commands |
| `x` | close tab | `b` | switch tab |
| `u` | reopen closed tab | `y` / `p` | copy URL / paste and go |
| `j` / `k` | next / previous tab | `m` | bookmark |
| `h` / `l` | back / forward | `1`-`9` | go to space |
| `r` | reload | `q` | quit |
| `T` | tab: `p` pin, `m` mute, `d` duplicate, `o` close others, `<` `>` move |
| `s` | space: `n` next, `p` previous, `r` rename, `m` + digit move tab to space |
| `v` | view: `+` `-` `0` zoom, `f` fullscreen, `b` move or hide bar, `d` devtools, `s` source, `p` print |
| `,` | settings: `l` toggle labels, `e` open settings file, `r` reload settings |

### Chords

`Mod` is Cmd on macOS and Ctrl elsewhere.

| Chord | Action | Chord | Action |
|-------|--------|-------|--------|
| `Mod+T` / `Mod+W` | new / close tab | `Mod+L` | edit URL |
| `Mod+Shift+T` | reopen closed tab | `Mod+K` | open URL or search |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | next / previous tab | `Mod+F` | find in page |
| `Mod+1`-`9` | go to tab (9 = last) | `Mod+R` / `Mod+Shift+R` | reload / ignoring cache |
| `Alt+1`-`9` (`Ctrl+1`-`9` on macOS) | go to space | `Mod+Plus` / `Mod+-` / `Mod+0` | zoom |
| `Mod+Shift+A` | switch tab | `Mod+D` | bookmark |
| `Mod+Shift+P` | all commands | `Mod+Shift+C` / `Mod+Shift+V` | copy URL / paste and go |
| `Alt+Left` / `Alt+Right` (`Cmd+[` / `Cmd+]` on macOS) | back / forward | `F12`, `Mod+U`, `Mod+P` | devtools, source, print |

## Features

- **Spaces**: nine independent sets of tabs, optionally named.
- **Session restore**: tabs and spaces come back on start; background tabs load only when first shown.
- **One palette** for URLs, search, open tabs, bookmarks, history and commands.
- **Tabs**: pin, mute, duplicate, reorder, reopen closed.
- **Find in page**, zoom, fullscreen, print, view source, devtools, downloads, context menu.
- **Incognito**: `--incognito` keeps everything in memory.
- **Quiet by default**: notification requests are denied; camera, microphone, location and clipboard reads ask once per site.

## Settings

`Alt` `,` `e` opens `settings.json`; `Alt` `,` `r` applies changes.

```json
{
  "labels": true,
  "labelDelay": 0,
  "leader": "Alt",
  "bar": "top",
  "search": "https://duckduckgo.com/?q=%s",
  "home": "",
  "restore": true,
  "keys": { "Mod+J": "tab.next", "Mod+P": null },
  "leaderKeys": { "g h": "nav.home", "q": null }
}
```

- `leader`: a modifier to tap (`Alt`, `Control`, `Shift`, `Meta`) or a chord such as `Ctrl+Space`.
- `bar`: `top`, `bottom` or `hidden`.
- `keys` rebinds chords and `leaderKeys` rebinds leader sequences; `null` unbinds. Command ids are listed in `src/shared/keymap.ts`; an argument is written `space.go:2`.

Data lives in the per-user application data directory under `null-browser/` (`settings.json`, `session.json`, `history.json`, `bookmarks.json`).

## Build

Requires [Bun](https://bun.sh).

```bash
bun install
bun run start        # build and run
bun run start -- --incognito
bun test             # unit tests for the key engine, keymap and URL logic
bun run typecheck
bun run smoke        # scripted end-to-end run in a real window
bun run dist         # installers for the current OS, in release/
```

`bun run dist` produces a `.dmg` on macOS, an NSIS installer on Windows and an AppImage on Linux. The workflow in `.github/workflows/build.yml` builds all three.

## Layout

```
src/
├── shared/     pure logic, no Electron: key engine, keymap, URL handling, types
├── main/       main process: window, tabs, spaces, commands, persistence
├── preload/    bridges: the UI's API, and link labels inside pages
└── ui/         the bar, which-key panel and palette
test/           unit tests for src/shared
```

## Known limits

- No DRM video (Netflix, Spotify web): stock Electron ships without Widevine.
- No browser extensions and no password manager integration.
- Pop-ups open as tabs, so sign-in flows that depend on a pop-up talking to its opener may fail.
- Link labels do not reach inside iframes or shadow DOM.

## License

MIT
