`Mod` is Cmd on macOS and Ctrl elsewhere. `Alt` is Option on macOS.

## Three layers

Websites own the keyboard while they have focus: letters type, space scrolls, and web apps keep their own shortcuts. null takes nothing from the page until you ask.

1. **Chords** such as `Mod+T` always work.
2. **The leader menu.** Tap `Alt` on its own. A panel lists every next key with a label. Press one.
3. **Link labels.** `Alt` then `f` puts a letter on every link and button. Type it to follow.

The leader works inside text fields too, because a lone Alt tap is a key no page uses. Holding Alt for a chord, for typing a symbol, or while clicking does not trigger it.

## Inside the leader menu

| Key | Effect |
|---|---|
| a letter or symbol | Runs that entry, or opens its group (`+tab`, `+space`, `+view`, `+settings`). |
| a key marked `↻` | Runs and keeps the menu open, so it can be repeated: `j j j` walks tabs. |
| `Esc` or `Alt` again | Closes the menu. |
| `Backspace` | Goes up one level. |
| any other key | Closes the menu. The key is not passed to the page. |

## Assisted labels

The panel and the `alt · keys` reminder in the bar are the assisted labels.

- `Alt` `,` `l` turns them on or off. So does `"labels": false` in the settings file.
- `"labelDelay": 400` shows the panel only after 400 ms of hesitation.

With labels off, every key works the same and the bar still shows the pending sequence.

## Leader keys

| Keys | Action |
|---|---|
| `o` | open URL or search |
| `e` | edit current URL |
| `t` / `x` / `u` | new tab / close tab / reopen closed tab |
| `j` / `k` ↻ | next / previous tab |
| `h` / `l` ↻ | back / forward |
| `r` | reload |
| `f` / `F` | follow link / follow link in a background tab |
| `b` | switch tab (search open tabs in every space) |
| `/` | find in page |
| `:` | all commands |
| `y` / `p` | copy URL / paste and go |
| `m` | bookmark or remove bookmark |
| `1`-`9` | go to space |
| `q` | quit |

### `T` tab

| Keys | Action |
|---|---|
| `p` | pin or unpin (a pinned tab is not closed by `x` or `Mod+W`) |
| `d` | duplicate |
| `o` | close other tabs (pinned tabs stay) |
| `<` / `>` ↻ | move tab left / right |

### `s` space

| Keys | Action |
|---|---|
| `n` / `p` ↻ | next / previous space that has tabs |
| `r` | rename |
| `c` ↻ | step to the next colour |
| `m` then `1`-`9` | move the current tab to that space |

### `v` view

| Keys | Action |
|---|---|
| `+` / `-` ↻ | zoom in / out |
| `0` | reset zoom |
| `f` | fullscreen |
| `b` ↻ | move the bar: top, bottom, hidden |
| `d` | developer tools |
| `p` | print |

### `,` settings

| Keys | Action |
|---|---|
| `l` | turn key labels on or off |
| `e` | open the settings file |
| `r` | reload settings |

## Chords

| Chord | Action |
|---|---|
| `Mod+T` / `Mod+W` | new tab / close tab |
| `Mod+Shift+T` | reopen closed tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | next / previous tab |
| `Mod+1`-`9` | go to tab (9 is the last tab) |
| `Alt+1`-`9`, on macOS `Ctrl+1`-`9` | go to space |
| `Mod+L` | edit current URL |
| `Mod+K` | open URL or search |
| `Mod+Shift+A` | switch tab |
| `Mod+Shift+P` | all commands |
| `Mod+F` | find in page |
| `Mod+R`, `F5`, `Mod+Shift+R` | reload |
| `Alt+Left` / `Alt+Right`, on macOS `Cmd+[` / `Cmd+]` | back / forward |
| `Alt+Home` | home page |
| `Mod+Plus`, `Mod+=` / `Mod+-` / `Mod+0` | zoom in / out / reset |
| `F11`, on macOS `Ctrl+Cmd+F` | fullscreen |
| `F12` | developer tools |
| `Mod+P` | print |
| `Mod+D` | bookmark |
| `Mod+Shift+C` / `Mod+Shift+V` | copy URL / paste and go |
| `Mod+Q` | quit |

Spaces use `Ctrl` on macOS because Option plus a digit types characters there (`|`, `[` and `]` on Nordic keyboards).

## The palette

`Mod+L`, `Mod+K`, `Mod+Shift+A` and `Mod+Shift+P` all open the same box.

| Key | Effect |
|---|---|
| typing | Filters. In the address palette it suggests open tabs, bookmarks and history. |
| `Down` / `Up`, `Tab` / `Shift+Tab`, `Ctrl+N` / `Ctrl+P` | Move the selection. |
| `Enter` | Opens the selection, or the typed text if nothing is selected. |
| `Esc` | Closes. |

Typed text becomes an address when it looks like one (`example.com`, `localhost:3000`) and a search otherwise.

## Find

`Mod+F` or `Alt` `/`. `Enter` goes to the next match, `Shift+Enter` to the previous, `Esc` closes. The bar shows how many matches there are.

## Changing keys

See [[Settings]].
