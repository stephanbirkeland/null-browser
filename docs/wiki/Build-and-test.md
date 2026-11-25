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

The scripted run starts the real app. On macOS it sends real key presses through the window, so the whole path from web view to engine is exercised. On Windows and Linux key presses cannot be sent, so it skips the key steps; it still opens the window, loads pages and checks spaces, tabs and the UI. It includes a check that a login cookie set in one space is invisible in another.

A scripted run never joins a window that is already open, so it is safe to run while you are using null.

## Useful switches

| Variable | Effect |
|---|---|
| `NULL_BROWSER_DATA=<dir>` | Use another data folder. Keeps test runs away from your real profile. |
| `NULL_SMOKE=1` | Run the scripted test. |
| `NULL_SMOKE_LOG=<file>` | Also append the result lines to a file. A Windows release build has no console to print to. |
| `NULL_SMOKE_SHOTS=<dir>` | Also save a picture of the window after each step (macOS). |
| `NULL_TRACE=1` | Print the messages pages send to the host, and load events. |
| `NULL_TOUR=<dir>` | Run the documentation tour and save its pictures (macOS). |

## Not yet verified

- Moving the window on macOS by dragging the bar has not been tested with a real mouse.
- On Windows and Linux, the error page for an unreachable address is assumed to come from the system engine.
- The app has not been used by hand on Windows or Linux. There it is built, unit-tested and started by the scripted run in CI, without key presses.
- The Windows and Linux downloads made by the release workflow have not been installed by hand.
- Choosing null as the default browser on Linux has not been tried by hand.

## Continuous integration

`.github/workflows/build.yml` runs on every push to `master` and every pull request, on macOS, Windows and Linux: lint, unit tests, release build, then the scripted run (`NULL_SMOKE=1`) against the release build. On Linux the scripted run uses a virtual display (`xvfb`). On macOS the workflow also packages `null.app`.

## Package for macOS

```bash
./scripts/bundle-macos.sh    # creates dist/null.app and dist/null-macos.zip
```

The bundle declares null as a viewer for `http` and `https` addresses and HTML files, which is what lets macOS offer it as the default browser. It is signed ad hoc, not with a Developer ID, and it is not notarised.

On Linux the same role is played by `assets/linux/null-browser.desktop`, which the `.deb` installs. On Windows, `build.rs` gives `null.exe` its icon; nothing registers it as a browser.

## The app icon

Every icon file in `assets/icon/` is generated from one definition:

```bash
python3 scripts/make-icons.py    # needs Pillow; writes null.icns only on macOS
```

Run it after changing the icon, and commit the generated files.

## Release

1. Set the version in `Cargo.toml` and add an entry to `CHANGELOG.md`.
2. Push a tag that matches the version, for example `v0.9.0`. The workflow stops if the tag and `Cargo.toml` disagree.
3. `.github/workflows/release.yml` builds the downloads and attaches them to a **draft** release, with a `SHA256SUMS` file.
4. Review the draft on GitHub and publish it by hand.

| System | Files |
|---|---|
| macOS | `null-<version>-macos.dmg` and `.zip`, one app for Apple silicon and Intel |
| Windows | `null-<version>-windows-x86_64.zip` |
| Linux | `null-<version>-linux-x86_64.tar.gz` and `null-<version>-linux-amd64.deb` |

The macOS build is not notarised and the Windows build is not code-signed. [Install](Install) tells users what to do on first launch.

## Update this wiki

The wiki is generated from `docs/wiki/` in the repository. Do not edit pages on GitHub directly; they are overwritten on the next publish.

```bash
./scripts/wiki-screenshots.sh   # retake the screenshots from the real browser (macOS, needs Pillow)
./scripts/publish-wiki.sh       # copy docs/wiki to the GitHub wiki
```

The screenshots come from the documentation tour, which drives the browser against a made-up portal page (`assets/demo.html`) with a throwaway profile. Retake them after changing anything visible.
