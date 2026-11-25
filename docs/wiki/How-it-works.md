null is a Rust host that owns all state, plus two scripts that run inside web views. `PROTOCOL.md` in the repository is the exact contract; this page is the overview.

## The parts

| Part | Where | Job |
|---|---|---|
| Host | `src/` | Window, tabs, spaces, commands, storage, and the engine that decides what a key does. |
| Page script | `assets/page.js` | Injected into the main frame of every page. Captures keys, draws link labels, runs find. |
| UI | `assets/ui.*` | The bar, the which-key panel and the palette, in a web view of their own. |

Windows and web views come from [tao](https://github.com/tauri-apps/tao) and [wry](https://github.com/tauri-apps/wry).

## Why a script captures the keys

The host cannot see a key typed into a web view. The page script sees it first, because it is registered before any script of the page.

A key has to be swallowed at once, but the host answers later. So the work is split:

1. The page script decides **whether to swallow** a key, from a small table of bound chords the host gave it.
2. It reports the key to the host.
3. The host's engine decides **what runs**.

While the leader menu or link labels are active, the page script is in *capture mode*: it swallows and reports every key. A page turns capture on itself the moment it sees the leader, so fast typing after the tap cannot leak into the page. The host turns it off.

## Keeping pages from forging keys

The page script runs in the same JavaScript world as the page, so the page could try to send fake messages.

- Every message to the host starts with a secret the host generated at start-up. The page script holds it in a closure and sends it only through a message function it captured before any page code ran.
- Only real key presses (`isTrusted`) are reported.
- The host accepts key messages only from the tab that is on screen.
- The script runs in the main frame only. A page can prepare a subframe's globals before a script would run there, which could expose the secret. This is why keys do not work while focus is inside an iframe.
- The host never trusts an address reported by a page; it asks the web view.

## Layout

The UI view sits at the top or bottom. The page view fills the rest. The two never overlap: when a panel opens, the page keeps its size and slides aside. The website therefore never re-flows when you open the menu.

## Source layout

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
└── smoke.rs     end-to-end test
assets/
├── page.js      key capture, link labels, find
└── ui.*         the bar, which-key panel and palette
```

## Testing

- Unit tests live at the bottom of each Rust file: `cargo test`.
- `NULL_SMOKE=1 cargo run` drives the real window. On macOS it sends real key events, so the whole path from web view to engine is exercised. `NULL_SMOKE_SHOTS=<dir>` also saves a picture of the window after each step; `NULL_TRACE=1` prints the messages pages send.
- CI builds, lints and runs the unit tests on macOS, Windows and Linux.
