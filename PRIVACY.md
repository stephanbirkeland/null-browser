# Privacy

null is a program on your computer. It has no accounts, no sync and no server of its own.

## What null sends

Nothing to its author.

- No telemetry, usage statistics or crash reports.
- No update checks.
- No accounts.

The only network traffic is what a browser is for: loading the pages you open.

- **Search.** Text typed in the address box that is not an address is sent to the search engine as a search. The default is DuckDuckGo (`https://duckduckgo.com/?q=%s`). Change it with `search` in the settings file. Nothing is sent while you type; suggestions come from your own tabs, bookmarks and history.
- **Websites** see what any browser shows them, and can store cookies and site data in the space you opened them in.
- **The system web engine** (WebKit on macOS and Linux, Edge WebView2 on Windows) renders the pages. It is part of your operating system and follows its settings and policies, which null does not control.

## What null stores, and where

Everything stays on your computer, in null's data folder:

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/null-browser` |
| Linux | `~/.local/share/null-browser` |
| Windows | `%APPDATA%\null-browser` |

| File | Contains |
|---|---|
| `settings.json` | Your settings and your own shortcuts |
| `session.json` | Your spaces (names, colours), open tabs and window size |
| `history.json` | Pages you have visited: address, title and time, the latest 5000 |
| `bookmarks.json` | Your bookmarks |
| `zoom.json` | The names of sites you have zoomed, with the zoom level |
| `web/` | Windows and Linux: cookies, logins and site data, one folder per space |
| `instance` | Only while null runs: a local port number and a random secret, so a second start can pass its address to the open window |

On macOS, cookies and site data for each space are kept by the system's WebKit, outside this folder.

Downloaded files go to your Downloads folder.

These files are not encrypted by null. Anyone who can read your user account's files can read them.

## Private windows

`null --incognito` opens a window that writes no tabs, history or bookmarks to disk, and keeps site data in memory until the window closes.

## Delete your data

From inside null, through the command list (`Ctrl/Cmd+Shift+P`). Both ask you to type `clear` to confirm:

- **"clear history"** forgets every visited page and the list of closed tabs.
- **"sign this space out"** removes the cookies and site data of the space you are in. Repeat it in each space.

To delete everything:

1. On macOS, run "sign this space out" in every space you have used. Site data is kept outside the data folder there, so deleting the folder does not remove it.
2. Quit null.
3. Delete the data folder listed above.

On Windows and Linux, step 3 also removes the site data of every space.

## Questions

Open an issue on the repository. For a security problem, see [SECURITY.md](SECURITY.md).
