# Settings

Settings live in one small text file.

> **Reading the keys.** <kbd>Mod</kbd> is <kbd>Cmd</kbd> on macOS and <kbd>Ctrl</kbd> on Windows and Linux. <kbd>Alt</kbd> is <kbd>Option</kbd> on macOS.
> Keys joined with + are held together. Keys shown side by side are pressed one after the other: tap <kbd>Alt</kbd>, let go, then press the next key.

## Change a setting

1. Press <kbd>Alt</kbd> <kbd>,</kbd> <kbd>e</kbd>. The file opens in the app your system uses for `.json` files. If nothing opens, open `settings.json` from the folder listed at the end of this page.
2. Change a value and save.
3. Back in null, press <kbd>Alt</kbd> <kbd>,</kbd> <kbd>r</kbd>. The change applies at once.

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
  "apps": [],
  "keys": {},
  "leaderKeys": {}
}
```

## What each setting does

| Setting | What it does | Values |
|---|---|---|
| `labels` | Shows the menu panel and the reminder in the bar. | `true`, `false` |
| `labelDelay` | How long to wait before the panel appears, in milliseconds. | `0` (at once) to `5000` |
| `leader` | The key that opens the menu. | See below |
| `bar` | Where the bar sits. | `"top"`, `"bottom"`, `"hidden"` |
| `search` | The search engine. `%s` stands for what you typed. | An address |
| `home` | The page <kbd>Alt</kbd>+<kbd>Home</kbd> opens. | An address, or `""` for a blank page |
| `restore` | Brings back your tabs and spaces at start. | `true`, `false` |
| `apps` | Kinds of link that are handed to another app, besides mail and phone links. | A list of names, such as `["msteams"]` |
| `keys`, `leaderKeys` | Your own shortcuts. | See [Change keys](Change-keys) |

## Common changes

Each line below goes inside the `{ }` of the file, replacing the line with the same name.

**Use Google for search**

```json
"search": "https://www.google.com/search?q=%s"
```

**Show the menu panel only when I hesitate**

```json
"labelDelay": 400
```

**Hide the bar**

```json
"bar": "hidden"
```

A hidden bar comes back by itself when it has something to tell you: a message, the keys you have pressed so far, link labels, or the find box. Then it hides again.

**Open Teams and Zoom links in their apps**

```json
"apps": ["msteams", "zoommtg"]
```

The name is the part of the link before the first colon. When you click a link that null does not pass on, the bar tells you the name, for example "msteams links are not opened". Add only apps you trust: once a name is listed, a page you are looking at can open that app without asking. Web addresses, files and scripts (`https`, `file`, `javascript` and the like) cannot be listed.

**Open the menu with a different key**

```json
"leader": "Ctrl+Space"
```

`leader` can be one key that you tap on its own, always the left one: `"Alt"`, `"Control"`, `"Shift"` or `"Meta"` (<kbd>Cmd</kbd> on macOS, the Windows key elsewhere). Or a combination such as `"Ctrl+Space"`.

## If you make a mistake

- A value null does not understand is ignored, and the default is used for it.
- If the file has a typing error, such as a missing comma, null uses the defaults and leaves your file untouched. Fix the error and press <kbd>Alt</kbd> <kbd>,</kbd> <kbd>r</kbd>.

## Where your data is kept

Settings, tabs, history and bookmarks are in one folder:

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/null-browser` |
| Linux | `~/.local/share/null-browser` |
| Windows | `%APPDATA%\null-browser` |

| File | Contains |
|---|---|
| `settings.json` | Your settings |
| `session.json` | Your spaces and open tabs |
| `history.json` | Pages you have visited (the latest 5000) |
| `bookmarks.json` | Your bookmarks |
| `zoom.json` | The zoom level of each site where it is not 100% |
| `web/` | Website data and logins for each space (Windows and Linux; on macOS the system keeps these elsewhere) |

While null is running the folder also holds a small file named `instance`, which lets a second start pass its address to the window that is already open. It is removed when null quits. The empty file `instance.lock` next to it stops two starts at the same moment from both opening a window; it stays in the folder.

To start fresh, see "I want to start over" in [Troubleshooting](Troubleshooting).
