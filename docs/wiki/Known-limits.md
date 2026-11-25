# Known limits

null is small because it uses the web engine your system already has. This page lists what that costs, and what is not finished.

## Platform status

| System | Status |
|---|---|
| macOS | Developed and tested here, including automated runs with real key presses. |
| Windows | Builds and passes automated tests. The app has not been used day to day. |
| Linux | Builds and passes automated tests. The app has not been used day to day. Window layout uses code written without a Linux machine, so problems are most likely here. |

## Not supported

| Feature | Why |
|---|---|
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
| Find | Shows how many matches there are, not which one you are on. |
| Pop-ups | Open as tabs. Sign-in flows that rely on a pop-up can get stuck. |
| Starting twice | Each start opens its own window. A second start does not pass its address to the first. |
| History and bookmarks | Shared by all spaces. |
| Incognito | On macOS and Linux each incognito tab has its own logins, so a login does not carry over to a new tab. Bookmarks cannot be added. |
| Links that open another app | Mail, Teams, Zoom and similar links do nothing. Copy the link into the app. |
| Downloads | Only the tab on screen can start one, and only one per second. |
| Clearing a space | There is no command to clear one space's logins. Sign out on the website. |
| Lone Alt on Windows | May also trigger the system's own menu behaviour. See [Troubleshooting](Troubleshooting). |
| Separate logins per space | Need macOS 14 or later. |
