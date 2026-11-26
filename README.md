# null

A minimal, keyboard-driven browser for macOS, Windows and Linux. One thin bar, the page, and a key system that stays out of the website's way.

It is a small Rust program (about 1 MB) that drives the web engine your operating system already has: WebKit on macOS and Linux, Edge WebView2 on Windows. Nothing is bundled, so it starts fast and uses far less memory than a browser that ships its own engine.

![The null window: a thin bar above a web page](docs/wiki/images/window.png)

**Status:** 0.9.0, first public version. Developed on macOS; Linux and Windows builds run in CI.

**[Read the wiki](https://github.com/stephanbirkeland/null-browser/wiki)** for the full guide: install, a five-minute quick start, every shortcut on one page, spaces, settings and troubleshooting.

## The key system

Websites own the keyboard while they have focus: letters type, space scrolls, and web apps keep their own shortcuts. null takes nothing from the page until you ask, through three layers:

1. **Chords** you already know: `Ctrl/Cmd+T`, `Ctrl/Cmd+W`, `Ctrl/Cmd+L`, `Ctrl+Tab` and so on. They always work.
2. **The leader menu.** Tap **Alt** (Option on macOS) on its own. A panel lists every next key with a label; press one. Groups (`+tab`, `+space`, `+view`, `+settings`) open a further level. Keys marked `↻` keep the menu open so they can be repeated (`j j j` to walk tabs). `Esc` closes, `Backspace` goes up a level.
3. **Link labels.** `Alt` then `f` puts a letter on every link and button; type it to follow. `F` opens the link in a background tab.

The leader works everywhere, including inside text fields, because a lone Alt tap is a key no page uses. Holding Alt for a chord or for typing a symbol does not trigger it.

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
| `M` | bookmarks list | `H` | history list |
| `T` | tab: `p` pin, `d` duplicate, `o` close others, `<` `>` move |
| `s` | space: `n` next, `p` previous, `r` rename, `c` colour, `m` + digit move tab to space |
| `v` | view: `+` `-` `0` zoom, `f` fullscreen, `b` move or hide bar, `d` devtools, `p` print |
| `,` | settings: `l` toggle labels, `e` open settings file, `r` reload settings |

### Chords

`Mod` is Cmd on macOS and Ctrl elsewhere.

| Chord | Action | Chord | Action |
|-------|--------|-------|--------|
| `Mod+T` / `Mod+W` | new / close tab | `Mod+L` | edit URL |
| `Mod+Shift+T` | reopen closed tab | `Mod+K` | open URL or search |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | next / previous tab | `Mod+F` | find in page |
| `Mod+1`-`9` | go to tab (9 = last) | `Mod+R` | reload |
| `Alt+1`-`9` (`Ctrl+1`-`9` on macOS) | go to space | `Mod+Plus` / `Mod+-` / `Mod+0` | zoom |
| `Mod+Shift+A` | switch tab | `Mod+D` | bookmark |
| `Mod+Shift+P` | all commands | `Mod+Shift+C` / `Mod+Shift+V` | copy URL / paste and go |
| `Mod+Shift+B` | bookmarks list | `Mod+Shift+H` | history list |
| `Alt+Left` / `Alt+Right` (`Cmd+[` / `Cmd+]` on macOS) | back / forward | `F12`, `Mod+P` | devtools, print |

## Features

- **Spaces are identities**: nine independent sets of tabs, each with its own cookies, logins and site storage, its own name and its own colour. See below.
- **Session restore**: tabs and spaces come back on start; background tabs load only when first shown.
- **One palette** for URLs, search, open tabs, bookmarks, history and commands.
- **Bookmarks and history lists**: `Mod+Shift+B` and `Mod+Shift+H` list them newest first; type to filter.
- **Clearing**: "sign this space out" removes one space's cookies and site data; "clear history" forgets visited pages. Both are in the command list and ask you to type `clear` first.
- **One window per profile**: starting null again, or clicking a link in another app, opens the address in the window that is already running. Incognito windows stay separate.
- **Default browser** on macOS and Linux. Not registered as a browser on Windows.
- **Mail and phone links** (`mailto:`, `tel:`, `sms:`, `facetime:`) are handed to the system's app. Other app links (Teams, Zoom) are handed over once you list them under `apps` in the settings.
- **Tabs**: pin, duplicate, reorder, reopen closed.
- **Find in page**, fullscreen, print, devtools, downloads (saved to your Downloads folder).
- **Zoom per site**: a site keeps its zoom level across tabs and restarts.
- **Camera, microphone and location** are asked for per site, never granted silently.
- **Incognito**: `--incognito` keeps everything in memory.
- **No re-flow**: an open panel slides the page aside instead of resizing it.
- **No title bar on macOS**: with the bar at the top, the window buttons sit inside it and the bar moves the window.
- **A hidden bar still speaks up**: with `"bar": "hidden"` it reappears for notices, a pending key sequence, link labels and find, then goes away again.
- **Error page** when an address cannot be opened; reload retries it.

## Spaces

A space is a separate identity, not just a group of tabs. Sign in to a site in space 1 and space 2 knows nothing about it, so you can be logged in to the same service as a different user in every space: one space per customer, each with that customer's test accounts.

- `Alt+1`-`9` (`Ctrl+1`-`9` on macOS) or `Alt` then a digit switches space.
- `Alt` `s` `r` names the space; `Alt` `s` `c` steps through colours. Both are remembered.
- The space's colour is on its chip and on the line under the bar, so it is always visible which identity you are in.
- `Alt` `s` `m` then a digit moves the current tab to another space. The page is loaded again there under that space's identity; a tab never carries a login across.
- "sign this space out" in the command list removes the space's cookies and site data and reloads its pages. It has no default key.
- History, bookmarks and settings are shared by all spaces.

On macOS each space is a named WebKit data store (needs macOS 14 or later); on Windows and Linux each space has its own data directory under `null-browser/web/`.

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
  "apps": ["msteams"],
  "keys": { "Mod+J": "tab.next", "Mod+P": null },
  "leaderKeys": { "g h": "nav.home", "q": null }
}
```

- `leader`: a modifier to tap (`Alt`, `Control`, `Shift`, `Meta`) or a chord such as `Ctrl+Space`.
- `bar`: `top`, `bottom` or `hidden`.
- `apps`: kinds of link handed to another app besides mail and phone links, named by the part before the colon (`msteams`, `zoommtg`).
- `keys` rebinds chords and `leaderKeys` rebinds leader sequences; `null` unbinds. Command ids are listed in `src/keymap.rs`; an argument is written `space.go:2`.

Data lives in the per-user application data directory under `null-browser/` (`settings.json`, `session.json`, `history.json`, `bookmarks.json`, `zoom.json`).

## Install

Download the file for your system from the **[Releases page](https://github.com/stephanbirkeland/null-browser/releases)**: a universal `.dmg` or `.zip` for macOS, a `.zip` for Windows, a `.deb` or `.tar.gz` for Linux.

- **macOS**: the app is not notarised by Apple. The first time macOS refuses to open it: go to System Settings > Privacy & Security and choose Open Anyway. (On macOS 14 and earlier, right-clicking the app and choosing Open also works.) To make it the default browser, choose it under System Settings > Desktop & Dock > Default web browser.
- **Windows**: the program is not code-signed. If SmartScreen warns, choose "More info", then "Run anyway". It needs the WebView2 runtime, which ships with Windows 11 and usually with Windows 10.
- **Linux**: `sudo apt install ./null-0.9.0-linux-amd64.deb` on Debian and Ubuntu; the `.tar.gz` needs WebKitGTK 4.1 from your distribution.

`null --version` prints the version and `null --help` the options. The [Install page](https://github.com/stephanbirkeland/null-browser/wiki/Install) of the wiki has the details.

### Build from source

Requires [Rust](https://rustup.rs).

```bash
cargo run --release                 # build and run
cargo run --release -- --incognito
cargo test                          # unit tests: key engine, keymap, URL logic, storage
NULL_SMOKE=1 cargo run              # scripted end-to-end run in a real window
./scripts/bundle-macos.sh           # macOS: wrap the binary as dist/null.app
```

- **Linux** needs the WebKitGTK development packages: `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev`.
- **Windows** uses the WebView2 runtime, which ships with Windows 11 and usually with Windows 10.

The workflow in `.github/workflows/build.yml` lints, tests, builds and runs the scripted check on all three systems. Pushing a version tag runs `.github/workflows/release.yml`, which builds the downloads into a draft release.

## Layout

```
src/
├── main.rs      entry point and event loop
├── browser.rs   window, tabs, spaces, commands
├── engine.rs    key state machine (leader menu, link-label mode)
├── keymap.rs    commands and default bindings
├── keys.rs      key event normalisation
├── url.rs       turning typed text into a URL
├── store.rs     settings, session, history, bookmarks
├── ipc.rs       data exchanged with the UI
├── instance.rs  one window per profile
└── smoke.rs     end-to-end test
assets/
├── page.js      injected into every page: key capture, link labels, find
├── ui.*         the bar, which-key panel and palette
├── icon/        the app icon, generated by scripts/make-icons.py
└── linux/       the Linux desktop entry
```

`PROTOCOL.md` describes how the host and the two scripts talk.

The wiki is written in `docs/wiki/`. `./scripts/wiki-screenshots.sh` retakes its screenshots from the real browser and `./scripts/publish-wiki.sh` publishes it.

## Known limits

These come from using the system web engine instead of bundling one:

- Pages render with a different engine on each system (WebKit on macOS and Linux, Chromium on Windows), so a site can behave differently between them. WebKitGTK on Linux is the weakest of the three.
- While keyboard focus is inside an embedded frame (an iframe), the browser's keys do not work; click the page outside the frame or the bar first. This is deliberate: the key script holds a secret that a page could steal through a frame.
- In incognito every tab has its own cookie jar on macOS and Linux, so a login does not carry over to a new tab.
- Keys are captured by a script inside the page. They do not work on content where scripts cannot run (the built-in PDF viewer, a page that failed to load) until you click the bar or open the leader from another tab.
- No DRM video on Linux; no browser extensions; no password manager integration.
- Pop-ups open as tabs. On macOS a sign-in pop-up keeps its link to the page that opened it; on Windows and Linux it does not, so such sign-ins may fail there.
- Link labels click with a scripted click, which a few widgets (file pickers, some dropdowns) ignore, and they do not reach inside iframes or shadow DOM.
- Links to other apps (Teams, Zoom and similar) open only after you list them under `apps` in the settings.
- The macOS download is not notarised and the Windows download is not code-signed. null does not update itself.
- The Windows and Linux builds are exercised by CI only; they are not used day to day.

The wiki's [Known limits](https://github.com/stephanbirkeland/null-browser/wiki/Known-limits) page has the full list.

## Project

- [CHANGELOG.md](CHANGELOG.md): what is in each version.
- [PRIVACY.md](PRIVACY.md): what null stores, and what it sends (nothing to its author).
- [SECURITY.md](SECURITY.md): the security model and how to report a vulnerability.
- [CONTRIBUTING.md](CONTRIBUTING.md): building, testing and sending changes.

## License

MIT
