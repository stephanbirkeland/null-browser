# Spaces

A space is a separate identity. Each one has its own tabs and its own logins, so the same website can be signed in as a different user in every space.

There are nine spaces. Use one per customer, per project, or per account.

![Two spaces, acme and globex, each signed in as a different user](images/spaces.png)

> **Reading the keys.** <kbd>Mod</kbd> is <kbd>Cmd</kbd> on macOS and <kbd>Ctrl</kbd> on Windows and Linux. <kbd>Alt</kbd> is <kbd>Option</kbd> on macOS.
> Keys joined with + are held together. Keys shown side by side are pressed one after the other: tap <kbd>Alt</kbd>, let go, then press the next key.

## Set up a space for a customer

1. **Go to an empty space.** Tap <kbd>Alt</kbd>, then press a digit, for example <kbd>2</kbd>.
2. **Open the customer's site.** The address box is already open; type the address and press <kbd>Enter</kbd>.
3. **Name the space.** <kbd>Alt</kbd> <kbd>s</kbd> <kbd>r</kbd>, type the customer's name (up to 24 characters), <kbd>Enter</kbd>.
4. **Pick a colour.** <kbd>Alt</kbd> <kbd>s</kbd> <kbd>c</kbd>. Keep pressing <kbd>c</kbd> to step through the colours, then <kbd>Esc</kbd>.
5. **Sign in** with that customer's test account.

The name, the colour and the login are all remembered the next time you start null.

## See which space you are in

![The bar showing two named, coloured spaces](images/space-chips.png)

- Each space that has tabs is a chip at the left of the bar, with its number and name.
- The space you are in is filled with its colour.
- The line under the bar has the same colour, so you can tell at a glance.

## Switch space

| To do this | Press |
|---|---|
| Go to space 1 to 9 | <kbd>Alt</kbd> then the digit |
| The same, in one stroke | <kbd>Alt</kbd>+digit on Windows and Linux, <kbd>Ctrl</kbd>+digit on macOS |
| Next / previous space that has tabs | <kbd>Alt</kbd> <kbd>s</kbd> then <kbd>n</kbd> / <kbd>p</kbd> |

You can also click a space's chip.

## What is separate and what is shared

| Separate for each space | Shared by all spaces |
|---|---|
| Logins and cookies | Bookmarks |
| Data that websites store | History |
| Open tabs | Settings and shortcuts |
| Name and colour | |

Because history is shared, the address box can suggest a page you visited in another space.

## Move a tab to another space

<kbd>Alt</kbd> <kbd>s</kbd> <kbd>m</kbd>, then the digit of the space.

You stay where you are; the tab is waiting in the other space.

The page is loaded again in the new space, as that space's user. A tab never carries a login from one space into another. If the other space is not signed in to that site, the moved tab will be signed out.

## Sign a space out

To sign a space out of every website at once:

1. Go to the space.
2. Press <kbd>Mod</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> to open the command list, type `sign`, and choose "sign this space out".
3. Type the word `clear` and press <kbd>Enter</kbd>. Typing anything else cancels.

This removes that space's cookies and website data, then loads its open pages again. The bar confirms with a message such as "space 2 signed out". Other spaces are not touched, and the space keeps its tabs, name and colour.

There is no default key for this, on purpose. To give it one, the command is `space.clear`; see [Change keys](Change-keys).

## Private browsing

Start null with `--incognito` for a window that saves nothing. See [Install](Install).

## Requirements

Separate logins per space need macOS 14 or later. Windows and Linux have no extra requirement.
