---
status: accepted
date: 2026-12-25
---

# D-058: The browser tests drive Playwright through its Rust bindings

## Context

The web app's tests are written in Rust, over the harness that builds their stores, and Playwright drives their browser. Between the two
stood a link of our own: a Node program of 307 lines and the messages it is sent, written with the first screen, with no look for a
library and no record of why (AGENTS.md rule 10). Playwright has one for Rust: `playwright-rs`, which talks to Playwright's own driver as its bindings for Python and Java do.

A trial on 2026-12-25 put `playwright-rs` 0.22.0 under the harness, no test changed: all 278 tests of the twelve web test files passed.
With one browser shared by the whole run 276 did; the two others were the clipboard, which belongs to the whole browser, and a
clock set twice. Medians of six, in CPU seconds, for one simple test:

| | CPU s | Wall s |
|---|---|---|
| Our own link, a browser for each test | 2.26 | 1.66 |
| `playwright-rs`, a browser for each test | 2.31 | 1.59 |
| `playwright-rs`, one shared browser, Playwright's driver for each test | 1.54 | 1.03 |
| The same, no driver for each test, by parts of the library it does not publish | 1.12 | 0.65 |

Loading Playwright's driver costs about 0.4 CPU s, and starting the browser, measured apart, about as much. Sharing it saves more than its start, 0.8: with it go the browser's end and its first page, which is
slower than those after it (inferred: neither was measured apart).

## Decision

1. **The harness reaches Playwright through `playwright-rs`, by what the library publishes alone.** The Node program and its messages go. What a test asks for keeps its name, so no test changes.
2. **The browser and Playwright's driver are the ones the flake and the web app's lock already pin.** The library downloads nothing. Its own Playwright is 1.65.2 beside our 1.64.1, which broke nothing in the trial; the two move together from now on where a release allows it.
3. **Its default features are taken but `native-tls`**, which needs OpenSSL and a tool to find it. No test speaks TLS.
4. **The tests' part of the declaration may use an async runtime and a loopback socket**, which the generated bans refuse now, for the library and for the requests a test makes with no browser. D-043 keeps both in the web server adapter
   alone: that stays so for the product's crates, and the reason the bans print says it of them.
5. **The faults the trial met are held by tests of the harness**: a text to evaluate that is a function's name, the last answer missing from what was
   heard, and a clock let run past a timer that is due more than once.

## Rejected

- **Our own link**: a wheel made again, which each new action had to be added to twice.
- **Playwright's own test framework, in TypeScript**: the usual choice. The stores, git, encryption and tasks the tests need are built by the Rust harness, so it needs a second link to it, and about 10,900 lines of tests written again.
- **`chromiumoxide`, `headless_chrome`, `thirtyfour`, `fantoccini`**: maintained, but none is Playwright: its waiting, its clock and its reading of roles would be written by us.
- **`playwright`**: the older bindings, with no release since 2022.
- **A page simulated in Node**: no layout, no contrast, and none of the browser's own rules.
- **The library's unpublished parts, to save the driver of each test**: 0.4 CPU s a test, for something any release may break.

## Costs

The library is a year old, before its 1.0, and mostly one person's; it changed its API in its last two releases. In the trial our Rust grew by
about 580 lines for the 351 that go, `Cargo.lock` from 256 packages to 346, and a clean build of the tests' library from 30 s to 93 s. By itself it makes no test faster: the shared browser does.
Two of its faults are mended with no release yet: a result nested past 41 levels stops every later call, and a page closed is never freed.

## Reversal

If the library is abandoned or a release we need breaks it, the tests move to Playwright's own framework, never back to a link of our own.
