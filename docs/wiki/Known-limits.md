## Platform status

| System | Status |
|---|---|
| macOS | Developed and tested here, including a scripted run with real key presses. |
| Windows | Compiles and passes unit tests in CI. The app has not been run. |
| Linux | Compiles and passes unit tests in CI. The app has not been run. Window layout uses GTK-specific code written without a Linux machine, so this is the most likely place for problems. |

## From using the system web engine

null does not bundle a browser engine. That is why it is small, and it has costs:

- **A different engine per system.** WebKit on macOS and Linux, Chromium (WebView2) on Windows. A site can behave differently between them. WebKitGTK on Linux is the weakest.
- **No DRM video on Linux**, no browser extensions, no password manager integration.
- **Find shows only how many matches there are**, not which one you are on.
- **No tab muting and no view-source.** The engines offer no way to do them.

## Keys

- **Keys do not work while focus is inside an embedded frame (iframe).** Click the page outside the frame, or the bar, first. This is deliberate; see [[How it works]].
- **Keys do not work where scripts cannot run**, such as the built-in PDF viewer.
- **Link labels use a scripted click.** A few widgets ignore it: file pickers and some dropdown menus.
- **Link labels do not reach inside iframes or shadow DOM.**
- **While link labels are showing, chords are swallowed** until you press `Esc`.

## Windows and tabs

- **Pop-ups open as tabs.** Sign-in flows that rely on a pop-up talking back to the page that opened it may fail.
- **Each launch opens its own window.** A second launch does not hand its address to the running one.
- **Moving the window on macOS** with the bar at the top is done by dragging an empty part of the bar. This has not been tested with a real mouse. If it does not work, `Alt` `v` `b` moves the bar to the bottom and brings the normal title bar back.

## Spaces and privacy

- **History and bookmarks are shared by all spaces.** The address palette can suggest an address visited in another space.
- **Incognito tabs do not share cookies with each other** on macOS and Linux.
- **Separate logins per space need macOS 14 or later.**

## Untested assumptions

- The error page for an address that cannot be opened is built by null on macOS. Windows and Linux are assumed to show their engine's own error page.
- A bare Alt tap on Windows may trigger the system menu behaviour. If it does, set `"leader": "Ctrl+Space"` in [[Settings]].
