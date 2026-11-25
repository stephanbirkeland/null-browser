## Build

You need [Rust](https://rustup.rs).

```bash
git clone git@github.com:stephanbirkeland/null-browser.git
cd null-browser
cargo run --release
```

| System | Extra requirement |
|---|---|
| macOS | None. macOS 14 or later is needed for separate logins per space. |
| Linux | `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev` |
| Windows | The WebView2 runtime, which ships with Windows 10 and 11. |

On macOS, `./scripts/bundle-macos.sh` wraps the binary as `dist/null.app`, which you can move to `/Applications`.

## Command line

```bash
null                        # restore the previous session
null https://example.com    # open an address
null notes.html             # open a local file
null --incognito            # nothing is written to disk (-i for short)
```

## The first five keys

`Mod` is Cmd on macOS and Ctrl elsewhere. `Alt` is Option on macOS.

| Keys | What happens |
|---|---|
| `Mod+L` | Type an address or a search, then Enter. |
| tap `Alt` | The leader menu opens and labels every next key. |
| `Alt` then `f` | Every link gets a letter. Type it to follow the link. |
| `Mod+Shift+P` | Every command, with its shortcuts. Type to filter, Enter to run. |
| `Alt` then `2` | Go to space 2. On macOS `Ctrl+2` does the same. |

Everything else is on the [[Keys]] page, and the leader menu shows it on screen.

## Tests

```bash
cargo test                # unit tests
NULL_SMOKE=1 cargo run    # scripted run in a real window
```

The scripted run sends real key presses through the window on macOS. On other systems it skips the key steps and checks the rest. Set `NULL_BROWSER_DATA=/some/dir` to keep a test run away from your real profile.
