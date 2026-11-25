# Change keys

> **Reading the keys.** <kbd>Mod</kbd> is <kbd>Cmd</kbd> on macOS and <kbd>Ctrl</kbd> on Windows and Linux. <kbd>Alt</kbd> is <kbd>Option</kbd> on macOS.
> Keys joined with + are held together. Keys shown side by side are pressed one after the other: tap <kbd>Alt</kbd>, let go, then press the next key.

Every shortcut can be changed, removed or added in the [settings file](Settings).

There are two kinds of shortcut, so there are two lists:

| List | For | Example |
|---|---|---|
| `keys` | Combinations pressed together | <kbd>Ctrl</kbd>+<kbd>J</kbd> |
| `leaderKeys` | Keys pressed after tapping <kbd>Alt</kbd> (the [leader menu](The-leader-menu)) | <kbd>Alt</kbd> <kbd>g</kbd> <kbd>h</kbd> |

## Add a shortcut

```json
"keys": {
  "Mod+J": "tab.next"
}
```

Left of the colon is the key. Right of it is the command. `Mod` stands for <kbd>Cmd</kbd> on macOS and <kbd>Ctrl</kbd> elsewhere.

## Remove a shortcut

Use `null` instead of a command:

```json
"keys": {
  "Mod+P": null
}
```

## Add a key to the leader menu

Write the keys with a space between them:

```json
"leaderKeys": {
  "g h": "nav.home"
}
```

This adds a group <kbd>g</kbd> to the menu, with <kbd>h</kbd> inside it.

## Commands that need a number

Put the number after a colon:

```json
"keys": {
  "F2": "space.go:3"
}
```

## A complete example

```json
{
  "keys": {
    "Mod+J": "tab.next",
    "Mod+P": null,
    "F2": "space.go:3"
  },
  "leaderKeys": {
    "g h": "nav.home",
    "q": null
  }
}
```

After saving, press <kbd>Alt</kbd> <kbd>,</kbd> <kbd>r</kbd> to apply.

## All commands

| Command | Action |
|---|---|
| `tab.new` | New tab |
| `tab.close` | Close tab |
| `tab.reopen` | Reopen closed tab |
| `tab.next`, `tab.prev` | Next, previous tab |
| `tab.go:N` | Go to tab N |
| `tab.duplicate` | Duplicate tab |
| `tab.pin` | Pin or unpin tab |
| `tab.closeOthers` | Close other tabs |
| `tab.moveLeft`, `tab.moveRight` | Move tab |
| `tab.toSpace:N` | Move tab to space N |
| `nav.back`, `nav.forward` | Back, forward |
| `nav.reload`, `nav.hardReload` | Reload |
| `nav.stop` | Stop loading |
| `nav.home` | Home page |
| `palette.open` | Open address or search |
| `palette.edit` | Edit current address |
| `palette.tabs` | Switch tab by name |
| `palette.commands` | List every command |
| `palette.bookmarks` | Open the bookmarks list |
| `palette.history` | Open the history list |
| `find.open` | Find on page |
| `hint.open`, `hint.newtab` | Follow a link, follow in a new tab |
| `space.go:N` | Go to space N |
| `space.next`, `space.prev` | Next, previous space |
| `space.rename`, `space.color` | Rename, recolour space |
| `space.clear` | Sign this space out (asks you to type `clear` first) |
| `history.clear` | Clear history (asks you to type `clear` first) |
| `view.zoomIn`, `view.zoomOut`, `view.zoomReset` | Zoom |
| `view.fullscreen` | Fullscreen |
| `view.bar` | Move the bar |
| `view.devtools` | Developer tools |
| `page.print` | Print |
| `url.copy`, `url.paste` | Copy address, paste and go |
| `bookmark.toggle` | Bookmark or remove bookmark |
| `settings.labels` | Show or hide the menu panel |
| `settings.edit`, `settings.reload` | Open, apply settings |
| `app.quit` | Quit |

## Good to know

- A command name null does not recognise is ignored.
- In `keys`, always include `Mod`, `Ctrl` or `Alt`, or use a function key. A plain letter would stop that letter from typing on every page.
- In `keys`, names are not case sensitive: `mod+j` and `Mod+J` are the same. In `leaderKeys`, case matters: `t` and `T` are two different keys.
- Keys to hold: `Mod`, `Ctrl`, `Alt` (or `Option`), `Shift`, `Cmd` (or `Win`, `Meta`).
- Named keys: `Space`, `Enter`, `Tab`, `Escape`, `Backspace`, `Delete`, `Insert`, `Left`, `Right`, `Up`, `Down`, `Home`, `End`, `PageUp`, `PageDown`, `Plus`, `F1` to `F12`. In `leaderKeys` only single characters, `Space`, `Enter` and `Tab` work.
- A leader key that already runs a command cannot get keys beneath it. Remove it first, for example `"t": null`.
- Removing a shortcut gives that key back to websites. The command stays reachable through the leader menu and the command list.
