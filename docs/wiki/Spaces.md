A space is a separate identity, not just a group of tabs. There are nine.

## What a space keeps to itself

- Cookies and logins
- Site storage (local storage, IndexedDB, caches)
- Its tabs
- Its name and colour

Sign in to a site in space 1 and space 2 knows nothing about it. You can therefore be signed in to the same service as a different user in every space.

## Working with several customers

Give each customer a space:

1. Go to a space: `Alt` then a digit, or `Alt+digit` (`Ctrl+digit` on macOS).
2. Name it: `Alt` `s` `r`, type the customer's name, Enter.
3. Pick a colour: `Alt` `s` `c`, repeat `c` until you like it, then `Esc`.
4. Sign in to that customer's test accounts there.

From then on the space's colour is on its chip in the bar and on the line under the bar, so it is always visible which identity you are in.

## Keys

| Keys | Action |
|---|---|
| `Alt` then `1`-`9` | go to space |
| `Alt+1`-`9`, on macOS `Ctrl+1`-`9` | go to space |
| `Alt` `s` `n` / `p` | next / previous space that has tabs (repeatable) |
| `Alt` `s` `r` | rename |
| `Alt` `s` `c` | next colour (repeatable) |
| `Alt` `s` `m` then a digit | move the current tab to that space |

Going to an empty space opens the address palette straight away.

## Moving a tab between spaces

The page is loaded again in the new space, under that space's identity. A tab never carries a login across. If you were signed in, you will be signed out in the moved tab unless the target space is signed in too.

## What is shared

History, bookmarks and settings are shared by all spaces. Typing in the address palette can therefore suggest an address you visited in another space.

## Where the data lives

| System | Storage |
|---|---|
| macOS | One named WebKit data store per space. Needs macOS 14 or later; on older versions all spaces share one store. |
| Windows, Linux | One directory per space: `null-browser/web/space-1` to `space-9` in the application data folder. |

The store names on macOS are derived from the data directory, so a profile started with `NULL_BROWSER_DATA=/other/dir` has its own nine identities.

## Incognito

`null --incognito` writes nothing to disk. On macOS and Linux every incognito tab has its own cookie jar, so a login does not carry over to a new tab even within one space.
