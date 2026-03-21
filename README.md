# null

A minimal, keyboard-driven browser built on [CEF](https://bitbucket.org/chromiumembedded/cef) (Chromium Embedded Framework). Content first — the browser disappears, the web takes center stage.

## Philosophy

- **Content is king** — maximize viewport, minimize chrome
- **Keyboard first** — every action reachable without a mouse
- **Terminal aesthetic** — monospace, muted colors, no decorations
- **Fast** — Chromium rendering with near-zero shell overhead

## Features

- **Spaces** — independent virtual desktops, each with its own tabs (`Alt+1-9`)
- **Overlay URL bar** — thin translucent strip, appears on demand (`Ctrl+L`)
- **Side panel** — tab list with vim-style navigation (`Ctrl+Tab`, `j/k`)
- **Frameless** — no title bar; your window manager provides the border
- **Context menu** — right-click to open links in new tab, copy link, edit text
- **Downloads** — file dialog prompt for downloads
- **Zoom** — `Ctrl+=/-/0` for zoom in/out/reset
- **Smart URL bar** — auto-detects URLs vs search queries
- **New tab page** — minimal landing with keybinding hints
- **Reopen closed tabs** — `Ctrl+Shift+T` restores recently closed tabs
- **Move tabs between spaces** — `Alt+Shift+1-9`

## Keybindings

| Key | Action |
|-----|--------|
| `Alt+1-9` | Switch to space |
| `Alt+Shift+1-9` | Move current tab to space |
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close tab |
| `Ctrl+Shift+T` | Reopen closed tab |
| `Ctrl+Tab` | Next tab |
| `Ctrl+Shift+Tab` | Previous tab |
| `Ctrl+L` | Toggle URL bar |
| `Ctrl+P` | Toggle side panel |
| `Ctrl+=` / `Ctrl+-` | Zoom in / out |
| `Ctrl+0` | Reset zoom |
| `Alt+Left/Right` | Back / Forward |
| `F5` | Reload |
| `F11` | Fullscreen |
| `F12` | DevTools |
| `j` / `k` | Navigate panel |
| `d` | Close tab from panel |
| `Enter` | Select in panel |
| `Escape` | Dismiss overlay / panel |

Middle-click and `target="_blank"` links open in a new tab.

## Building

Requires Linux, CMake 3.21+, and a C++17 compiler.

```bash
git clone git@github.com:stephanbirkeland/null-browser.git
cd null-browser
mkdir build && cd build
cmake -G "Unix Makefiles" -DCMAKE_BUILD_TYPE=Release ..
make -j$(nproc)
```

CEF is downloaded automatically on first build (~300 MB).

```bash
./Release/null-browser
```

## Architecture

```
src/
├── main.cpp                 Entry point, CEF subprocess routing
├── app.h/.cpp               CefApp — browser process handler
├── core/
│   ├── commands.h           Command enum, keybinding table
│   ├── tab.h                Tab state (browser view + metadata)
│   └── space.h              Space (virtual desktop of tabs)
├── browser/
│   ├── controller.h         Controller interface
│   ├── handler.h/.cpp       CefClient — context menu, downloads, popups
│   └── window.h/.cpp        Window delegate — main controller
└── ui/
    ├── colors.h             Color palette and constants
    ├── overlay_bar.h/.cpp   URL bar overlay
    └── side_panel.h/.cpp    Tab list panel
```

## Requirements

- Linux (Wayland or X11)
- CMake 3.21+
- GCC 10+ or Clang 13+
- ~1 GB disk for CEF runtime

## License

MIT
