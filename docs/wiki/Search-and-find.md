# Search and find

The address box does four jobs: open an address, search the web, switch to an open tab, and run a command. Two more lists show your bookmarks and your history. A separate, smaller box finds text on the page.

> **Reading the keys.** <kbd>Mod</kbd> is <kbd>Cmd</kbd> on macOS and <kbd>Ctrl</kbd> on Windows and Linux. <kbd>Alt</kbd> is <kbd>Option</kbd> on macOS.
> Keys joined with + are held together. Keys shown side by side are pressed one after the other: tap <kbd>Alt</kbd>, let go, then press the next key.

## Go to an address or search the web

| To do this | Press | Or |
|---|---|---|
| Start from an empty box | <kbd>Mod</kbd>+<kbd>K</kbd> | <kbd>Alt</kbd> <kbd>o</kbd> |
| Start from the current address | <kbd>Mod</kbd>+<kbd>L</kbd> | <kbd>Alt</kbd> <kbd>e</kbd> |

Type and press <kbd>Enter</kbd>.

| You type | You get |
|---|---|
| `example.com` | That website |
| `localhost:3000` | A site running on your own computer |
| `rust tutorial` | A web search |

## Pick from suggestions

As you type, null suggests tabs you have open, bookmarks, and pages you have visited.

![The address box with three suggestions](images/palette.png)

The label on the left says what each row is: `tab` switches to an open tab, `url` opens a page.

| Key | Result |
|---|---|
| <kbd>Down</kbd> / <kbd>Up</kbd> | Move through the suggestions. <kbd>Tab</kbd> and <kbd>Shift</kbd>+<kbd>Tab</kbd> do the same. |
| <kbd>Enter</kbd> | Open the highlighted row. With nothing highlighted, open what you typed. |
| <kbd>Esc</kbd> | Close the address box. |

You can also click a row. Open tabs are listed first, then bookmarks, then pages you have visited.

## Switch to an open tab

Press <kbd>Mod</kbd>+<kbd>Shift</kbd>+<kbd>A</kbd>, or <kbd>Alt</kbd> <kbd>b</kbd>. Type part of the tab's title or address and press <kbd>Enter</kbd>.

This searches tabs in every [space](Spaces), and takes you to the right space.

## Open a bookmark

Press <kbd>Mod</kbd>+<kbd>Shift</kbd>+<kbd>B</kbd>, or <kbd>Alt</kbd> <kbd>M</kbd> (capital, so <kbd>Shift</kbd>+<kbd>m</kbd>). The bookmarks list shows every bookmark, newest first. Type part of a name or address to narrow it and press <kbd>Enter</kbd>.

## Go back to a page you visited

Press <kbd>Mod</kbd>+<kbd>Shift</kbd>+<kbd>H</kbd>, or <kbd>Alt</kbd> <kbd>H</kbd> (capital, so <kbd>Shift</kbd>+<kbd>h</kbd>). The history list shows visited pages, most recent first. Type to narrow it and press <kbd>Enter</kbd>.

Both lists show up to 200 rows; type a word or two to reach older entries. Several words must all match. The keys are the same as in the address box.

To empty the history, run "clear history" from the command list. See [Tabs and navigation](Tabs-and-navigation).

## Run a command

Press <kbd>Mod</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd>, or <kbd>Alt</kbd> <kbd>:</kbd>. Type a word from the command's name and press <kbd>Enter</kbd>.

![The command list](images/commands.png)

The shortcut for each command is shown on the right, so this is also the quickest way to look one up.

## Find text on the page

Press <kbd>Mod</kbd>+<kbd>F</kbd>, or <kbd>Alt</kbd> <kbd>/</kbd>. The find box appears in the bar.

![The find box in the bar, showing which match is selected](images/find-bar.png)

| Key | Result |
|---|---|
| Typing | Jumps to the first match and shows which match you are on, for example "1 of 3". |
| <kbd>Enter</kbd> | Next match. |
| <kbd>Shift</kbd>+<kbd>Enter</kbd> | Previous match. |
| <kbd>Esc</kbd> | Close the find box. |

## Change the search engine

Set `search` in [Settings](Settings). The default is DuckDuckGo.
