# Troubleshooting

> **Reading the keys.** <kbd>Mod</kbd> is <kbd>Cmd</kbd> on macOS and <kbd>Ctrl</kbd> on Windows and Linux. <kbd>Alt</kbd> is <kbd>Option</kbd> on macOS.
> Keys joined with + are held together. Keys shown side by side are pressed one after the other: tap <kbd>Alt</kbd>, let go, then press the next key.

## Keys

### My shortcuts stopped working on this page

The keyboard is probably inside an embedded part of the page, such as a video player or an embedded document. Click the page outside that part, or click the bar, and try again.

Shortcuts also do not work on a few special pages, such as the built-in PDF viewer.

### A website's own shortcut stopped working

null takes the shortcuts on the [Cheat sheet](Cheat-sheet) before the website sees them, for example <kbd>Mod</kbd>+<kbd>K</kbd>. Give one back to websites by removing it in the settings file:

```json
"keys": { "Mod+K": null }
```

The command stays in the leader menu. See [Change keys](Change-keys).

### Tapping Alt does nothing

- Tap it quickly and on its own. Holding it, or pressing another key with it, does not count.
- Use the **left** <kbd>Alt</kbd> key. The right one is reserved for typing symbols on many keyboards.
- Try another leader key. Set `"leader": "Ctrl+Space"` in [Settings](Settings).

### On Windows, tapping Alt does something else

Windows uses a lone <kbd>Alt</kbd> for its own menus. Set `"leader": "Ctrl+Space"` in [Settings](Settings).

### Alt with a number types a symbol instead of switching space (macOS)

That is intended. On macOS, <kbd>Option</kbd>+digit types characters, so spaces use <kbd>Ctrl</kbd>+digit. You can also tap <kbd>Option</kbd> and then press the digit.

### A link label does nothing when I type its letter

A few controls ignore keyboard clicks: file upload buttons and some drop-down menus. Use the mouse for those.

### I changed a shortcut and nothing happened

Press <kbd>Alt</kbd> <kbd>,</kbd> <kbd>r</kbd> to apply the settings file. If it still does not work, check the command name against the list in [Change keys](Change-keys).

## Pages

### A page cannot be opened

The address could not be reached. On macOS the page says "cannot open page"; on Windows and Linux you see the system's own error page. Check the spelling and your connection, then reload with <kbd>Mod</kbd>+<kbd>R</kbd>.

### A sign-in window does not finish

Pop-up windows open as tabs in null. Sign-in flows that depend on a pop-up talking back to the page that opened it can get stuck. Try the site's other sign-in option if it has one.

### I am signed out after moving a tab to another space

That is intended. Each space is a separate identity, and a moved tab is loaded as the new space's user. See [Spaces](Spaces).

### A link that should open another app does nothing

Links that open mail, Teams, Zoom and similar apps are not passed on. Copy the link into the app instead.

### A site looks different from Chrome

null uses your system's web engine: Safari's engine on macOS, Edge's on Windows, WebKitGTK on Linux. Sites that only support Chrome may look or behave differently, mostly on Linux.

## The window

### The bar has disappeared

It is set to hidden. Tap <kbd>Alt</kbd>, then <kbd>v</kbd> <kbd>b</kbd> to bring it back. Each press moves it: top, bottom, hidden.

### I cannot move the window (macOS)

With the bar at the top, drag an empty part of the bar. If that does not work for you, tap <kbd>Alt</kbd>, then <kbd>v</kbd> <kbd>b</kbd> to move the bar to the bottom; the normal title bar comes back.

### My tabs did not come back

Check that `"restore"` is `true` in [Settings](Settings). Tabs are not saved in a window started with `--incognito`.

## Settings

### My settings were ignored

The file probably has a typing error, such as a missing comma or quote. null then uses the defaults and leaves your file untouched. Fix the file and press <kbd>Alt</kbd> <kbd>,</kbd> <kbd>r</kbd>.

### I want to start over

Quit null and delete its data folder. The location is listed in [Settings](Settings). This removes settings, tabs, history and bookmarks. On macOS it does not sign you out of websites; sign out on the sites themselves.

## Still stuck

Check [Known limits](Known-limits), then open an issue on the repository with what you did, what you expected and what happened.
