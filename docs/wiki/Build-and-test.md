# Build and test

For developers. To just use null, see [Install](Install).

## Build

```bash
cargo build              # debug build
cargo build --release    # optimised build, a little over 1 MB
cargo run -- --incognito # run without touching your profile's tabs or history
```

Linux needs `libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev`.

## Test

| Command | What it checks |
|---|---|
| `cargo test` | Unit tests: key engine, shortcuts, address handling, storage. |
| `cargo clippy --all-targets -- -D warnings` | Lints. CI fails on any warning. |
| `NULL_SMOKE=1 cargo run` | A scripted run in a real window. Exits non-zero on failure. |

The scripted run sends real key presses through the window on macOS, so the whole path from web view to engine is exercised. It includes a check that a login cookie set in one space is invisible in another. On Windows and Linux it skips the key steps.

## Useful switches

| Variable | Effect |
|---|---|
| `NULL_BROWSER_DATA=<dir>` | Use another data folder. Keeps test runs away from your real profile. |
| `NULL_SMOKE=1` | Run the scripted test. |
| `NULL_SMOKE_SHOTS=<dir>` | Also save a picture of the window after each step (macOS). |
| `NULL_TRACE=1` | Print the messages pages send to the host, and load events. |
| `NULL_TOUR=<dir>` | Run the documentation tour and save its pictures (macOS). |

## Not yet verified

- Moving the window on macOS by dragging the bar has not been tested with a real mouse.
- On Windows and Linux, the error page for an unreachable address is assumed to come from the system engine.
- The app has not been run on Windows or Linux; only built and unit-tested there.

## Continuous integration

`.github/workflows/build.yml` runs on every push and pull request, on macOS, Windows and Linux: lint, unit tests, release build. On macOS it also packages `null.app`.

## Package for macOS

```bash
./scripts/bundle-macos.sh    # creates dist/null.app and dist/null-macos.zip
```

## Update this wiki

The wiki is generated from `docs/wiki/` in the repository. Do not edit pages on GitHub directly; they are overwritten on the next publish.

```bash
./scripts/wiki-screenshots.sh   # retake the screenshots from the real browser (macOS, needs Pillow)
./scripts/publish-wiki.sh       # copy docs/wiki to the GitHub wiki
```

The screenshots come from the documentation tour, which drives the browser against a made-up portal page (`assets/demo.html`) with a throwaway profile. Retake them after changing anything visible.
