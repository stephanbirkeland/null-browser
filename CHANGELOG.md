# Changelog

All notable changes to null are recorded here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.9.0] - Unreleased

First public version. A minimal, keyboard-driven browser for macOS, Windows and Linux, built on the web engine the operating system already has.

### Keys

- Websites keep the keyboard. null takes only its bound chords and a tap of the leader key.
- Chords for the common actions (`Mod+T`, `Mod+W`, `Mod+L`, `Ctrl+Tab` and so on).
- The leader menu: tap Alt (Option on macOS) and a menu panel lists every next key. Groups for tabs, spaces, view and settings; repeatable keys keep the menu open.
- Link labels: a letter on every visible link, button and text box; type it to follow, or open the link in a background tab.
- A command list (`Mod+Shift+P`) with every command and its shortcuts.
- Every chord and leader key can be changed, added or removed in the settings file. The leader itself can be another modifier or a chord.
- The menu panel can be switched off or delayed.

### Spaces

- Nine spaces, each a separate identity with its own tabs, cookies, logins and site data, its own name and its own colour.
- Moving a tab to another space loads the page again under that space's identity.
- "Sign this space out" removes one space's cookies and site data and reloads its pages, after you type `clear` to confirm.
- History, bookmarks and settings are shared by all spaces.

### Browsing

- One address box for addresses, web search, open tabs, bookmarks and visited pages. The default search engine is DuckDuckGo and can be changed.
- Tabs: pin, duplicate, reorder, close others, reopen closed. Tabs and spaces are restored at start; background tabs load when first shown.
- Bookmarks, with a bookmarks list (`Mod+Shift+B`), and a history list (`Mod+Shift+H`). Both are newest first and filter as you type.
- "Clear history" forgets visited pages and closed tabs, after you type `clear` to confirm.
- Find in page shows which match you are on ("2 of 5") and stays on the same match while you type.
- macOS: a sign-in pop-up opens as a tab that stays connected to the page that opened it, and the tab closes when the pop-up closes itself.
- Zoom is remembered per site, across tabs and restarts.
- Camera, microphone and location are asked for per site by the web engine; on macOS a tab in the background is refused.
- macOS: a page whose process stops on its own is loaded again, once.
- Fullscreen, print, developer tools, downloads to the Downloads folder.
- Mail and phone links (`mailto:`, `tel:`, `sms:`, `facetime:`) clicked in the tab on screen are handed to the system's app. The `apps` setting adds others, such as Teams and Zoom links; a link that is not allowed says so in the bar.
- A private window with `--incognito`.
- One window per profile: starting null again, or opening a link from another app, opens the address in the window that is already running. Private windows stay separate. Two starts at the same moment still give one window.
- The bar can sit at the top, at the bottom, or be hidden; a hidden bar reappears when it has something to show.
- `null --version` and `null --help`. On Windows they now print in the terminal that started null.

### Platforms

- macOS: the platform null is developed and used on. `null.app` can be chosen as the default browser. Separate logins per space need macOS 14 or later. The download is a universal app (Apple silicon and Intel) and is not notarised by Apple.
- Linux: builds, and the app's scripted check runs in CI. Not used day to day. A desktop entry lets it be chosen as the default browser. Downloads are a `.deb` and a `.tar.gz`.
- Windows: builds, and the app's scripted check runs in CI. Not used day to day. Not registered as a browser, so it cannot be the default. The download is a `.zip` and is not code-signed.
- An app icon on all three systems.

[0.9.0]: https://github.com/stephanbirkeland/null-browser/releases
