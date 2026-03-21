# null

A minimal, keyboard-driven browser built on [CEF](https://bitbucket.org/chromiumembedded/cef) (Chromium Embedded Framework). Content first — the browser disappears, the web takes center stage.

## Philosophy

- **Content is king** — maximize viewport, minimize chrome
- **Keyboard first** — every action reachable without a mouse
- **Terminal aesthetic** — monospace, muted colors, no decorations
- **Fast** — Chromium rendering with near-zero shell overhead

## Features

- **Spaces** — independent virtual desktops, each with its own tabs (`Alt+1-9`)
- **Overlay URL bar** — thin translucent strip with space indicator (`Ctrl+L`)
- **Side panel** — tab list with vim-style navigation (`Ctrl+P`, `j/k/d`)
- **Frameless** — no title bar; your window manager provides the border
- **Session persistence** — tabs and spaces restored across restarts
- **Context menu** — right-click: open in new tab, copy link, edit text
- **Downloads** — file dialog prompt for downloads
- **Zoom** — `Ctrl+=/-/0`
- **Smart URL bar** — auto-detects URLs vs search, HTTPS auto-upgrade
- **Incognito mode** — `--incognito` for in-memory-only sessions
- **Bookmarks** — `Ctrl+B` saves to `~/.cache/null-browser/bookmarks.txt`
- **Notification blocking** — permission requests silently denied
- **Loading indicator** — `...` in title during page load

## Keybindings

### Navigation
| Key | Action |
|-----|--------|
| `Ctrl+L` | Toggle URL bar |
| `Alt+Left` / `Alt+Right` | Back / Forward |
| `F5` | Reload |
| `Ctrl+Shift+R` | Hard reload (ignore cache) |
| `Escape` | Stop loading |
| `Alt+Home` | Home page |
| `Ctrl+U` | View page source |
| `Ctrl+F` | Find in page |

### Tabs
| Key | Action |
|-----|--------|
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close tab |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+D` | Duplicate tab |
| `Ctrl+Tab` | Next tab |
| `Ctrl+Shift+Tab` | Previous tab |
| `Ctrl+Shift+C` | Copy URL to clipboard |
| `Ctrl+Shift+Left/Right` | Reorder tabs |
| `Ctrl+Shift+W` | Close other tabs |

### Spaces
| Key | Action |
|-----|--------|
| `Alt+1-9` | Switch to space |
| `Alt+Shift+1-9` | Move tab to space |

### Side Panel
| Key | Action |
|-----|--------|
| `Ctrl+P` | Toggle panel |
| `j` / `k` | Navigate |
| `d` | Close highlighted tab |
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

Middle-click and `target="_blank"` links open in a new tab.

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
│   ├── handler.h/.cpp       CefClient — menus, downloads, permissions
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
| `session.txt` | Tab URLs and space layout (restored on start) |
| `bookmarks.txt` | Saved bookmarks (tab-separated: title, URL) |
| `default/` | CEF cache, cookies, localStorage |

## Requirements

- Linux (Wayland or X11)
- CMake 3.21+
- GCC 10+ or Clang 13+
- ~1 GB disk for CEF runtime

## License

MIT
