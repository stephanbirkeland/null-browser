`Alt` `,` `e` opens `settings.json` in your editor. `Alt` `,` `r` applies changes without restarting.

## The file

```json
{
  "labels": true,
  "labelDelay": 0,
  "leader": "Alt",
  "bar": "top",
  "search": "https://duckduckgo.com/?q=%s",
  "home": "",
  "restore": true,
  "keys": {},
  "leaderKeys": {}
}
```

| Setting | Meaning |
|---|---|
| `labels` | Show the which-key panel and the reminder in the bar. |
| `labelDelay` | Milliseconds before the panel appears. `0` is instantly. Maximum 5000. |
| `leader` | A modifier to tap (`Alt`, `Control`, `Shift`, `Meta`) or a chord such as `Ctrl+Space`. |
| `bar` | `top`, `bottom` or `hidden`. A hidden bar reappears for notices, a pending key sequence, link labels and find. |
| `search` | Search address. `%s` is replaced by what you typed. |
| `home` | Page opened by `Alt+Home`. Empty means a blank page. |
| `restore` | Bring back tabs and spaces on start. |
| `keys` | Rebind chords. |
| `leaderKeys` | Rebind leader sequences. |

A value of the wrong type falls back to its default. If the file has a syntax error, null uses the defaults and refuses to overwrite the file, so a typo never costs you your bindings; the bar says so when a toggle could not be saved.

## Rebinding

```json
{
  "keys": {
    "Mod+J": "tab.next",
    "Mod+P": null,
    "Alt+9": "space.go:3"
  },
  "leaderKeys": {
    "g h": "nav.home",
    "q": null
  }
}
```

- `Mod` is Cmd on macOS and Ctrl elsewhere.
- `null` removes a binding.
- A number after a colon is an argument: `space.go:3` goes to space 3.
- A leader sequence is written as keys separated by spaces. `"g h"` creates a group `g` with `h` inside it.
- An unknown command or an unreadable chord is ignored.

## Commands

| Command | Action |
|---|---|
| `tab.new`, `tab.close`, `tab.reopen` | new, close, reopen closed |
| `tab.next`, `tab.prev`, `tab.go:N` | next, previous, go to tab N |
| `tab.duplicate`, `tab.pin`, `tab.closeOthers` | duplicate, pin, close others |
| `tab.moveLeft`, `tab.moveRight`, `tab.toSpace:N` | reorder, move to space N |
| `nav.back`, `nav.forward`, `nav.reload`, `nav.hardReload`, `nav.stop`, `nav.home` | navigation |
| `palette.open`, `palette.edit`, `palette.tabs`, `palette.commands` | the four palettes |
| `find.open` | find in page |
| `hint.open`, `hint.newtab` | link labels |
| `space.go:N`, `space.next`, `space.prev`, `space.rename`, `space.color` | spaces |
| `view.zoomIn`, `view.zoomOut`, `view.zoomReset`, `view.fullscreen`, `view.bar`, `view.devtools` | view |
| `page.print` | print |
| `url.copy`, `url.paste` | copy URL, paste and go |
| `bookmark.toggle` | bookmark |
| `settings.labels`, `settings.edit`, `settings.reload` | settings |
| `app.quit` | quit |

## Where data is stored

Everything is in a `null-browser` folder in the per-user application data directory:

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/null-browser` |
| Linux | `~/.local/share/null-browser` |
| Windows | `%APPDATA%\null-browser` |

| File | Contents |
|---|---|
| `settings.json` | this page |
| `session.json` | spaces (name, colour), their tabs, window size |
| `history.json` | visited pages, most recent 5000 |
| `bookmarks.json` | bookmarks |
| `web/` | website data on Windows and Linux, one folder per space |

Set the environment variable `NULL_BROWSER_DATA` to use a different folder.
