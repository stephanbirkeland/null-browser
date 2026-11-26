# How it works

For developers. null is a Rust program that owns all state, plus two scripts that run inside web views. `PROTOCOL.md` in the repository is the exact contract; this page is the overview.

## The parts

| Part | Where | Job |
|---|---|---|
| Host | `src/` | Window, tabs, spaces, commands, storage, and the engine that decides what a key does. |
| Page script | `assets/page.js` | Runs in the main frame of every page. Captures keys, draws link labels, runs find. |
| UI | `assets/ui.*` | The bar, the key menu and the address box, in a web view of their own. |

Windows and web views come from [tao](https://github.com/tauri-apps/tao) and [wry](https://github.com/tauri-apps/wry), which wrap WebKit on macOS and Linux and WebView2 on Windows.

## Why a script captures the keys

The host cannot see a key typed into a web view. The page script sees it first, because it is registered before any script of the page.

A key has to be swallowed at once, but the host answers later. So the work is split:

1. The page script decides **whether to swallow** a key, from a small table of bound shortcuts the host gave it.
2. It reports the key to the host.
3. The host's engine decides **what runs**.

While the leader menu or link labels are active, the page script is in *capture mode*: it swallows and reports every key. A page turns capture on itself the moment it sees the leader, so fast typing after the tap cannot leak into the page. The host turns it off.

## Keeping pages from forging keys

The page script runs in the same JavaScript world as the page, so a page could try to send fake messages.

| Defence | What it stops |
|---|---|
| Every message starts with a secret generated at start-up, held in a closure and sent through a function captured before any page code ran. | A page sending its own commands. |
| Only real key presses (`isTrusted`) are reported. | A page simulating key events. |
| The host accepts key messages only from the tab on screen. | A background tab driving the browser. |
| The script runs in the main frame only. | A page preparing a subframe to leak the secret. This is why shortcuts do not work inside embedded frames. |
| The host never trusts an address reported by a page; it asks the web view. | A page faking the address bar. |

## Spaces

Each space gets its own website data store, so logins never cross.

| System | Mechanism |
|---|---|
| macOS | A named `WKWebsiteDataStore` per space. The name is derived from the data folder and the space number, so a test profile never shares logins with the real one. |
| Windows, Linux | A web context with its own data directory per space: `web/space-1` to `space-9`. |

Moving a tab to another space drops its web view and loads the page again in the target space's store.

## Layout

The UI view sits at the top or bottom and the page view fills the rest. They never overlap: when a panel opens, the page keeps its size and slides aside, so the website never re-flows.

## Source layout

```
src/
├── main.rs      entry point and event loop
├── browser.rs   window, tabs, spaces, commands
├── engine.rs    key state machine (leader menu, link labels)
├── keymap.rs    commands and default shortcuts
├── keys.rs      key event normalisation
├── url.rs       turning typed text into an address
├── store.rs     settings, session, history, bookmarks
├── ipc.rs       data exchanged with the UI
├── instance.rs  one window per profile: a later start hands its addresses to the first
└── smoke.rs     end-to-end test and documentation tour
assets/
├── page.js      key capture, link labels, find
├── ui.*         the bar, key menu and address box
├── demo.html    made-up portal page for screenshots
├── icon/        the app icon in every format
└── linux/       the Linux desktop entry
docs/wiki/       the source of this wiki
```

**Next:** [Build and test](Build-and-test)
