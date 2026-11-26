# Troubleshooting

> **Reading the keys.** <kbd>Mod</kbd> is <kbd>Cmd</kbd> on macOS and <kbd>Ctrl</kbd> on Windows and Linux. <kbd>Alt</kbd> is <kbd>Option</kbd> on macOS.
> Keys joined with + are held together. Keys shown side by side are pressed one after the other: tap <kbd>Alt</kbd>, let go, then press the next key.

## Starting null

### macOS says null cannot be opened because the developer cannot be verified

The download is not notarised by Apple, so macOS stops the first launch. The wording differs between macOS versions; it may also say that Apple could not verify that null is free of malware.

- Right-click (or <kbd>Ctrl</kbd>-click) `null.app`, choose **Open**, then **Open** again.
- If that offers no **Open** button, which is the case on recent macOS versions: open **System Settings > Privacy & Security**, scroll down to the message about null, and choose **Open Anyway**.

This is needed once. If you would rather not, [build it from source](Install).

### Windows shows "Windows protected your PC"

The download is not code-signed, so SmartScreen may warn. Choose **More info**, then **Run anyway**.

### On Windows nothing happens when I start null

null needs the WebView2 runtime. Windows 11 includes it and Windows 10 usually has it. If it is missing, install the WebView2 Runtime from Microsoft.

### Starting null again does not open a second window

That is intended. There is one window per profile: starting null again, or clicking a link in another app when null is your default browser, opens the address as a new tab in the window that is already running and brings that window forward. A private window started with `--incognito` is always separate.

### I cannot choose null as my default browser

- **macOS:** open `null.app` once from the Applications folder, then look under **System Settings > Desktop & Dock > Default web browser**. A copy built from source must be packaged with `./scripts/bundle-macos.sh` first.
- **Linux:** the `.deb` installs what is needed. With the `.tar.gz`, follow the steps in [Install](Install).
- **Windows:** null does not register itself as a browser, so it cannot be chosen.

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

Pop-up windows open as tabs in null. On macOS a sign-in pop-up can talk back to the page that opened it, and its tab closes by itself when the sign-in is done. On Windows and Linux that connection is missing and such sign-ins can get stuck; try the site's other sign-in option if it has one.

### I am signed out after moving a tab to another space

That is intended. Each space is a separate identity, and a moved tab is loaded as the new space's user. See [Spaces](Spaces).

### A link that should open another app does nothing

Mail, phone, text message and FaceTime links (`mailto:`, `tel:`, `sms:`, `facetime:`) are handed to your system's app for them. If nothing opens, check that the system has a default app for that kind of link. They are passed on only from the tab you are looking at, and only once every two seconds.

Links to other apps, such as Teams and Zoom, are passed on only when you have allowed them. The bar says which name is missing, for example "msteams links are not opened". Add that name to `apps` in the [settings](Settings) and press <kbd>Alt</kbd> <kbd>,</kbd> <kbd>r</kbd>.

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

Two commands in the command list (<kbd>Mod</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>) clear things without touching the rest. Both ask you to type the word `clear` first.

| Command | Removes |
|---|---|
| "sign this space out" | The cookies and website data of the space you are in. See [Spaces](Spaces). |
| "clear history" | Every visited page, and the closed tabs that can be brought back. |

To remove everything:

1. On macOS, run "sign this space out" in every space you have used. macOS keeps website data outside null's folder, so deleting the folder does not sign you out.
2. Quit null and delete its data folder. The location is listed in [Settings](Settings). This removes settings, tabs, history and bookmarks, and on Windows and Linux also the website data of every space.

## Still stuck

Check [Known limits](Known-limits), then open an issue on the repository with what you did, what you expected and what happened.
