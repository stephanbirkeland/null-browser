**null** is a minimal, keyboard-driven browser for macOS, Windows and Linux. It is a small Rust program (about 1 MB) that drives the web engine the operating system already has: WebKit on macOS and Linux, Edge WebView2 on Windows.

## Start here

- [[Getting started]]: build it, run it, the first five keys.
- [[Keys]]: the leader menu, link labels and every default binding.
- [[Spaces]]: one identity per space, each with its own logins, name and colour.
- [[Settings]]: the settings file, rebinding keys, where data is stored.
- [[How it works]]: the host, the page script and how they talk.
- [[Known limits]]: what the system web engine cannot do, and open issues.

## The idea in three lines

1. Websites own the keyboard while they have focus. null takes nothing from the page until you ask.
2. Tap **Alt** (Option on macOS) on its own to open a menu that labels every next key.
3. Each space is a separate identity, so the same site can be signed in as a different user in every space.

## Status

Developed and tested on macOS. Windows and Linux builds compile and pass the unit tests in CI, but the app has not been run on them yet.
