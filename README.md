# null

A minimal, keyboard-driven browser built on [CEF](https://bitbucket.org/chromiumembedded/cef) (Chromium Embedded Framework). Content first — the browser disappears, the web takes center stage.

## Philosophy

- **Content is king** — maximize viewport, minimize chrome
- **Keyboard first** — every action reachable without a mouse
- **Terminal aesthetic** — monospace, muted colors, no decorations
- **Fast** — Chromium rendering with near-zero shell overhead

## Features

- **Spaces** — independent virtual desktops, each with its own tabs (`Alt+1-9`)
- **Space names** — named spaces shown in title as `[1:work]`, persisted in session
- **Overlay URL bar** — thin translucent strip with space indicator (`Ctrl+L` or `Ctrl+K`)
- **Side panel** — tab list with vim-style navigation (`Ctrl+P`, `j/k/d/c/x`)
- **Frameless** — no title bar; your window manager provides the border
- **Session persistence** — tabs and spaces restored across restarts
- **Lazy session restore** — only active tab per space loads on startup; others load on switch
- **Tab pinning** — pin tabs to prevent accidental closing (`Ctrl+Shift+X`)
- **Tab muting** — toggle audio mute on any tab (`Ctrl+M`)
- **Context menu** — right-click: open in new tab, copy link, edit text
- **Downloads** — file dialog prompt for downloads
- **Zoom** — `Ctrl+=/-/0`
- **Smart URL bar** — auto-detects URLs vs search, HTTPS auto-upgrade, `Ctrl+Enter` adds `.com`
- **Paste and go** — `Ctrl+Shift+V` pastes clipboard and navigates
- **Incognito mode** — `--incognito` for in-memory-only sessions
- **Bookmarks** — `Ctrl+B` saves to `~/.cache/null-browser/bookmarks.txt`
- **History** — visited URLs logged to `~/.cache/null-browser/history.txt`
- **Notification blocking** — permission requests silently denied
- **Loading indicator** — `...` in title during page load
- **Tab count** — total tab count across all spaces shown in title
- **Mute indicator** — `[muted]` in title for muted tabs
- **Dark scrollbars** — thin dark scrollbar CSS injected into every page
- **SSL error pages** — friendly "Certificate Error" heading for cert issues
- **About page** — navigate to `null://about` or type `about` in URL bar
- **Crash-safe sessions** — session saved on every tab close, not just on exit

## Keybindings

### Navigation
| Key | Action |
|-----|--------|
| `Ctrl+L` / `Ctrl+K` / `Alt+D` / `F6` | Focus URL bar |
| `Ctrl+Enter` | Navigate with `.com` suffix |
| `Alt+Left` / `Alt+Right` | Back / Forward (switches spaces at boundary) |
| `F5` / `Ctrl+R` | Reload |
| `Ctrl+Shift+R` | Hard reload (ignore cache) |
| `Escape` | Stop loading (when page is loading) |
| `Alt+Home` | Home page |
| `Ctrl+U` | View page source |
| `Ctrl+F` | Find in page (native) |
| `Ctrl+Shift+V` | Paste and navigate |

### Tabs
| Key | Action |
|-----|--------|
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close tab (skips pinned) |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+D` | Duplicate tab |
| `Ctrl+Tab` | Next tab |
| `Ctrl+Shift+Tab` | Previous tab |
| `Ctrl+1-9` | Switch to tab 1-9 |
| `Ctrl+Shift+C` | Copy URL to clipboard |
| `Ctrl+Shift+Left/Right` | Reorder tabs |
| `Ctrl+Shift+W` | Close other tabs (preserves pinned) |
| `Ctrl+Shift+X` | Pin/unpin tab |
| `Ctrl+M` | Mute/unmute tab |

### Spaces
| Key | Action |
|-----|--------|
| `Alt+1-9` | Switch to space |
| `Alt+Shift+1-9` | Move tab to space |
| `Alt+]` / `Alt+[` | Next / previous space |
| `Ctrl+Shift+A` | Cycle through spaces |

### Side Panel
| Key | Action |
|-----|--------|
| `Ctrl+P` | Toggle panel |
| `j` / `k` | Navigate |
| `d` / `c` | Close highlighted tab |
| `x` | Close tabs to the right |
| `Enter` | Switch to tab |
| `Escape` | Dismiss |

### View
| Key | Action |
|-----|--------|
| `Ctrl+=` / `Ctrl+-` | Zoom in / out |
| `Ctrl+0` | Reset zoom |
| `F11` | Fullscreen |
| `F12` | DevTools |
| `Ctrl+B` | Bookmark current page |

`target="_blank"` links open in a new tab.

## Usage

```bash
null-browser                      # restore previous session
null-browser --url=https://x.com  # open specific URL
null-browser --incognito          # no persistent storage
null-browser -i                   # short form
```

## Building

Requires Linux, CMake 3.21+, and a C++17 compiler.

```bash
git clone git@github.com:stephanbirkeland/null-browser.git
cd null-browser
mkdir build && cd build
cmake -G "Unix Makefiles" -DCMAKE_BUILD_TYPE=Release ..
make -j$(nproc)
./Release/null-browser
```

CEF is downloaded automatically on first build (~300 MB).

## Architecture

```
src/
├── main.cpp                 Entry point, CLI flag parsing
├── app.h/.cpp               CefApp — browser process handler
├── core/
│   ├── commands.h           Command enum, keybinding table
│   ├── session.h            Session save/restore (tab persistence)
│   ├── tab.h                Tab state (browser view + metadata)
│   └── space.h              Space (virtual desktop of tabs)
├── browser/
│   ├── controller.h         Controller interface
│   ├── handler.h/.cpp       CefClient — menus, downloads, permissions, CSS injection
│   └── window.h/.cpp        Window delegate — main controller
└── ui/
    ├── colors.h             Color palette and constants
    ├── overlay_bar.h/.cpp   URL bar overlay with space indicator
    └── side_panel.h/.cpp    Scrollable tab list panel
```

## Data

All data stored in `~/.cache/null-browser/`:

| File | Purpose |
|------|---------|
| `session.txt` | Tab URLs, space layout, and space names (restored on start) |
| `bookmarks.txt` | Saved bookmarks (tab-separated: title, URL) |
| `history.txt` | Visited URLs (appended on navigation) |
| `default/` | CEF cache, cookies, localStorage |

## Requirements

- Linux (Wayland or X11)
- CMake 3.21+
- GCC 10+ or Clang 13+
- ~1 GB disk for CEF runtime

## License

MIT
