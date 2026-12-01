# Internal protocol

null is a Rust host (`src/`) that owns all state, plus two scripts that run in web views:

- `assets/page.js` is injected into the main frame of **every** web view (pages and the UI) before
  any page script. It never runs in subframes: a page can prepare a subframe's globals before the
  script would run there, which would expose the secret below.
- `assets/ui.js` draws the bar, the which-key panel and the palette in the UI view.

## Why the split

The host cannot see key presses that go to a web view, so `page.js` captures them. A key must be
swallowed synchronously (`preventDefault`) but the host answers asynchronously, so `page.js` makes
the swallow decision locally from a small table, and the host's engine decides what runs.

## page.js configuration

The host wraps the script as `(() => { if (window.top !== window) return; const CFG = <json>; <page.js> })();`

```
CFG = {
  out:    string,   // secret prefix for messages to the host; never appears in evaluated scripts
  in:     string,   // secret CustomEvent type for messages from the host
  ui:     boolean,  // true in the browser's own UI view
  chords: string[], // canonical chords that are bound, e.g. "Meta+T", "Ctrl+Shift+Tab"
  leader: { tap: string } | { chord: string }  // tap: KeyboardEvent.code of the modifier, e.g. "AltLeft"
}
```

## page.js -> host

Sent through the platform's native message handler, bound before any page script runs
(`window.ipc.postMessage` looks the handler up on every call, which a page could intercept). Fields are joined with `|`; the last field may itself contain `|`.
Messages are built by string concatenation with references captured before any page script runs.
Only trusted events (`event.isTrusted`) are ever reported.

| Message | Meaning |
|---|---|
| `<out>\|k\|<flags>\|<code>\|<key>` | a consumed key-down. flags: five `0`/`1` digits: shift, ctrl, alt, meta, repeat |
| `<out>\|leader` | the leader was pressed (tap or chord) |
| `<out>\|hint\|done` | link labels were dismissed from the page side |
| `<out>\|hint\|open\|<url>` | open this http(s) link in a background tab |
| `<out>\|url\|<href>` | the main frame's URL changed without a load (pushState, hash). The host ignores the href and asks the web view |
| `<out>\|find\|<count>\|<index>` | number of matches for the current find text (-1 unknown), and which one is selected, counting from 1 (0 unknown) |

A key-down is consumed and reported when any of these hold: it matches a bound chord; capture mode
is on; it is an auto-repeat of the key that was last consumed. Everything else reaches the page
untouched. The key-up of a consumed key is swallowed too, so the page never sees half a key press.

### Who a message is from

The host knows the sender by the message handler the message came through, and gives each tab a
*channel* number for it: the tab's own id. Key messages (`k`, `leader`), `hint` and `find` are
only honoured from the channel of the tab on screen. `hint|open` only opens http(s) addresses.

A pop-up tab is the exception (macOS: a window a script opened by size, which becomes a tab whose
page keeps its `window.opener`). Its view is built on the opener's configuration, so it shares the
opener's message handler and page script, and its messages arrive on the **opener's channel**, also
after the opener tab is closed. The host therefore cannot tell a pop-up's messages from its
opener's:

- `url` makes the host ask every view on that channel for its address.
- For the other messages this is safe because `page.js` only reports trusted key events, which a
  view that is not on screen never receives, and only reports link labels and find results while
  the host has that view doing them; the host ends both when the view leaves the screen.

A tab moved to another space gets a view of its own again, and with it a channel of its own.

Capture mode means "swallow and report every key-down": it is on while the leader menu or link
labels are active. A page turns it on itself the moment it sees the leader (so fast typing after
the tap cannot leak into the page); the host turns it off. The UI view never turns it on itself.

## host -> page.js

`window.dispatchEvent(new CustomEvent(<in>, { detail: string }))` via evaluate_script.

| detail | Meaning |
|---|---|
| `capture:1` / `capture:0` | capture mode on / off |
| `hint:start:0` / `hint:start:1` | show link labels (1 = open the chosen link in a background tab) |
| `hint:key:<k>` | a typed character, or `Backspace` |
| `hint:stop` | remove link labels (no reply) |
| `find:f:<text>` / `find:b:<text>` | find next / previous; empty text clears. Replies with `find` |
| `find:s:<text>` | find again from the start of the current match (the text changed). Replies with `find` |
| `cfg:<json>` | replace `chords` and `leader` |

A page that learns `<in>` can only affect itself. `<out>` is the secret that matters.

## ui.js <-> host

UI -> host: JSON strings through `window.ipc.postMessage`:
`{t:"ready"}`, `{t:"height",px}`, `{t:"close"}`, `{t:"suggest",id,mode,query}`,
`{t:"submit",mode,text,item}`, `{t:"find",text,forward,next}`, `{t:"selectTab",id}`,
`{t:"closeTab",id}`, `{t:"selectSpace",n}`, `{t:"drag"}`.

Host -> UI: `window.__nb.state(<UiState>)` and `window.__nb.suggestions(<id>, <PaletteItem[]>)`.

`UiState` and `PaletteItem` are defined in `src/ipc.rs`.
