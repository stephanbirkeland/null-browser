# Contributing

Bug reports, fixes and small improvements are welcome. For anything larger, open an issue first so the approach can be agreed before you write code.

Security problems go through a private report, not an issue. See [SECURITY.md](SECURITY.md).

## Build

You need [Rust](https://rustup.rs) (stable).

```bash
cargo build                # debug build
cargo run -- --incognito   # run without touching your own tabs or history
```

- **Linux** needs `libwebkit2gtk-4.1-dev libgtk-3-dev libxdo-dev`.
- **Windows** needs the Visual Studio C++ Build Tools and the WebView2 runtime.
- **macOS**: `./scripts/bundle-macos.sh` wraps the release binary as `dist/null.app`.

## Test

Run all three before sending a change:

```bash
cargo test                                   # unit tests
cargo clippy --all-targets -- -D warnings    # lints; any warning fails
NULL_SMOKE=1 cargo run                       # scripted check in a real window
```

The scripted check starts the real app with a throwaway profile and exits non-zero on failure. On macOS it sends real key presses; on Windows and Linux it skips the key steps. Set `NULL_BROWSER_DATA=<dir>` to keep any other manual run away from your real profile.

## Code layout

The wiki page [How it works](https://github.com/stephanbirkeland/null-browser/wiki/How-it-works) (source: `docs/wiki/How-it-works.md`) explains the parts and lists the source files. [PROTOCOL.md](PROTOCOL.md) is the exact contract between the host and the two scripts; update it when you change a message.

## Documentation

User documentation is the wiki, and its source is `docs/wiki/` in this repository. Do not edit pages on GitHub; they are overwritten.

- Change the pages in `docs/wiki/` in the same pull request as the behaviour they describe.
- A new or changed command or default key touches `Cheat-sheet.md`, `Change-keys.md` and the README tables.
- `python3 scripts/check-wiki.py` checks links and images.
- `./scripts/publish-wiki.sh` publishes the wiki. Maintainers run it after a merge.
- Add user-visible changes to `CHANGELOG.md`.

Write for people who are not developers: plain words, one name per concept (leader menu, menu panel, address box, tab list, command list, link labels, spaces).

## Pull requests

- Keep changes small and about one thing. A fix and an unrelated clean-up are two pull requests.
- CI must pass on macOS, Windows and Linux: clippy, unit tests, release build and the scripted check.
- Add or update a unit test for logic you change (key engine, keymap, address handling, storage).
- Say which systems you tried the change on by hand. Most development happens on macOS, so reports from Windows and Linux are especially useful.
- Do not add dependencies without a reason given in the pull request. The small size of the program is a feature.
- Do not claim in the documentation what the code does not do. Where something is untested, say so.

## License

By contributing you agree that your work is released under the [MIT license](LICENSE).
