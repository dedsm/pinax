---
status: accepted
date: 2026-12-28
---

# D-085: A session goes by its own name, and can be opened large

## Context

Since D-057 the menu of sessions calls each by its page's title, and an open one says `Claude Code`. Two sessions on one page, or two on the day, look the same there, though a person may have named them: Claude Code's `/rename` sets the title of its terminal, and hc hands that title on. This was seen on 2026-12-28 on a session in use: the title hc gives is the name `/rename` was given. Without one, it is the title the program wrote itself.

A session beside the page is 600 px wide, which is narrow for a long answer or a table.

The screen sent Enter and Shift+Enter alike, so a message of two lines could not be typed the usual way. And a key that means something to the browser and nothing to the terminal, as Ctrl+Shift+letter, did the browser's thing in the middle of typing.

## Decision

1. **A session goes by the title its program set**, and its page stands under it. This replaces points 2 and 8 of D-057 where they choose the name; how the titles of pages are asked for stays.
2. **The title a program set is not shown, in the menu that stands on every screen or in the session's bar, for a session on a review, an evidence page, or a page whose path holds a neutral id**: a program may title itself by the person the page is about. `More sessions of this page` goes on naming them by it, on those pages too: it opens on that page alone, which already says whom it is about, and there the page's name would tell none from another. In the menu such a session goes by what it does today, on one line: `n-abc202` for a review, the page's title for a regular meeting. Its bar says the program's name, as today. Nor is that title shown while the answer that tells the pages' titles is awaited or did not come: the session is then listed as it is today.
3. **A large view is a dialog over the page**, not the whole window and not the browser's full screen: the page is still seen around it. The session's program is not started again and its screen keeps what it shows.
4. **Escape is the program's while its screen has the focus**, in the dialog too, since agents use it to stop what they do. So the dialog is left by its button, by a click outside it, or by Escape from elsewhere in it.
5. **Shift+Enter is sent as Alt+Enter is** (Escape, then a carriage return). Tried on Claude Code on 2026-12-28, with and without the terminal's newer keyboard protocol: a new line each time, and nothing sent.
6. **While the screen has the focus, the browser gets none of the keys a page can keep from it**, but those that copy or paste (Ctrl+Insert among them) or zoom, and those with Cmd, which no terminal program is sent. Ctrl+Shift+C becomes a shortcut of the app that copies what is selected on the screen, as terminals have it: left alone it opens the browser's tools for developers, in Firefox and in Chrome, and stopped it would do nothing where a hand expects a copy.

## Rejected

- **hc's own name for a terminal**: it is given at the start alone, in 32 small letters, digits and dashes, and `/rename` does not change it.
- **The browser's full screen with its keyboard lock**, which in Chrome would hand over Ctrl+W, Ctrl+T and Ctrl+N too: turned down on 2026-12-28 (`don't do full screen on chrome, fine if we can't disable the keys then`). Those three stay the browser's.
- **A view that fills the window**: turned down the same day, for a dialog, under which the page is still seen.
- **The newer keyboard protocol for Shift+Enter**: the xterm.js in use has none, and Alt+Enter's bytes do the same for the agents.

## Costs

The menu is wider and each session takes two lines. A program that never sets a title is called by its own name, so two of those on one page still look the same.

## Reversal

If agents come to title themselves by people on pages that are not neutral, the page's title leads again.
