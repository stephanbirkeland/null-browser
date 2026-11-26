# Known limits

null is small because it uses the web engine your system already has. This page lists what that costs, and what is not finished.

## Platform status

| System | Status |
|---|---|
| macOS | Developed and used day to day here. Automated runs send real key presses. |
| Windows | Builds and passes unit tests, and the real app is started by a scripted check in CI. That check cannot press keys, and the app has not been used day to day. |
| Linux | Builds and passes unit tests, and the real app is started by a scripted check in CI. That check cannot press keys, and the app has not been used day to day. Window layout uses code written without a Linux machine, so problems are most likely here. |

This is version 0.9.0, the first public version.

## Downloads

| Area | Status |
|---|---|
| macOS download | Not notarised by Apple. The first launch must be allowed by hand. See [Install](Install). |
| Windows download | Not code-signed. SmartScreen may warn on the first launch. See [Install](Install). |
| Windows and Linux downloads | Built automatically. They have not been installed and tried by hand. |
| Updates | null does not check for or install updates. Download a newer version from the Releases page. |

## Not supported

| Feature | Why |
|---|---|
| Default browser on Windows | null does not register itself as a browser there. macOS and Linux can use it as the default; see [Install](Install). |
| Browser extensions | The system web engines do not offer them to apps. |
| Password manager integration | Same reason. |
| Protected video (DRM) on Linux | Not available in WebKitGTK. |
| Muting a tab | No way to do it through the system engines. |
| View page source | No way to do it through the system engines. Developer tools (<kbd>F12</kbd>) show the source. |

## Works differently from what you may expect

| Area | Behaviour |
|---|---|
| Web engine | Different on each system, so a site can look or behave differently between macOS, Windows and Linux. |
| Embedded frames | Shortcuts do not work while the keyboard is inside one. Click outside it first. |
| Special pages | Shortcuts do not work in the built-in PDF viewer. |
| Link labels | They use a keyboard click that file upload buttons and some drop-down menus ignore. They do not reach inside embedded frames. |
| Link labels | While labels are showing, other shortcuts are ignored. Press <kbd>Esc</kbd> first. |
| Find | The position ("2 of 5") is left out on very large pages, and when the page's text cannot be counted reliably. The number of matches is still shown. |
| Pop-ups | Open as tabs. On macOS a sign-in pop-up stays connected to the page that opened it, and the tab closes when the pop-up closes itself. On Windows and Linux the connection is missing, so sign-in flows that rely on a pop-up can get stuck. A page can open one pop-up per second. |
| Starting twice | There is one window per profile. A second start opens its address in the window that is already running. Private (`--incognito`) windows stay separate. |
| History and bookmarks | Shared by all spaces. |
| Incognito | On macOS and Linux each incognito tab has its own logins, so a login does not carry over to a new tab. Bookmarks cannot be added. |
| Links that open another app | Mail, phone, text message and FaceTime links open in the system's app. Teams, Zoom and similar links open only after you allow them in the [settings](Settings). null never asks before opening an allowed link. |
| Camera and microphone on Linux | The web engine refuses them, so video calls in the browser do not work. |
| A page that stops working | Loaded again automatically on macOS only. On Windows and Linux, reload the tab. |
| Downloads | Only the tab on screen can start one, and only one per second. |
| Bookmarks and history lists | Show up to 200 rows. Type to narrow them. |
| `--version` and `--help` on Windows | The text appears after the prompt has come back, because the program is built as a window app. This has not been tried by hand on Windows. |
| Lone Alt on Windows | May also trigger the system's own menu behaviour. See [Troubleshooting](Troubleshooting). |
| Separate logins per space | Need macOS 14 or later. |
