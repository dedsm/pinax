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
   alone: that stays so for the product's crates, and the reason the bans print says it of them. The declaration names the runtime apart from the
   socket, so it names it for the web server adapter as well, which already had it under the socket's name.
5. **The faults the trial met are held by tests of the harness**: a text to evaluate that is a function's name, the last answer missing from what was
   heard, and a clock let run past a timer that is due more than once.
6. **The requests a test makes with no browser go through `hyper`'s client**, which axum's server already brings: it sends any method and any header as
   given, `Host` and an upgrade among them, which these tests are about and a client of a higher level sets itself.

What the library makes the harness do, for a line that cites this record:

- It looks for a driver at each start of a browser, and asks npm twice unless a folder that holds one is named, whatever the variables that name its two files say. It
  also starts the driver with all of the caller's variables, and takes none for it. So it is given `tests/driver`: a `node` that keeps the few variables
  the driver reads, with no home, and the `cli.js` of the driver the lock pins. The browser itself has the variables of the test's sandbox.
  The driver's temporary folder stays the test process's, not the sandbox's, because the launch we use takes no folder for the browser's profile. The library's
  `launch_persistent_context` takes one and gives a single context, where a test opens several on one browser, each with its scheme and its size. Setting the variable in
  our own process is `unsafe`, which the workspace forbids. The artifacts alone could go elsewhere (`artifacts_dir`), and stay beside the profile. The driver removes
  both when the browser closes, and when the test is killed.
- It sends the harness every answer's body as JSON and base64, which a debug build reads slowly: 0.2 to 0.4 CPU s of a test. The crates that read it are
  built optimised in the `dev` profile, which halves that. A clean build of the tests compiles those four crates for 47 s in place of 29 s, and ends 10 s later (88 s, was 78 s, 24 cores).
- It calls a text that turns out to be a function. A text to read is therefore handed to a function of ours as its argument, and that function evaluates it.
- It tells of each event in a task of its own, and only while the harness asks something of it. Before what was heard is read, the page is asked
  for nothing and an empty task is waited for: the runtime has one thread and runs its tasks in the order they were made, so every event sent before the page's reply is told by then.
- An answer it tells of does not say which request it answers; a request says which answer it had. So each answer is matched to the first request that had one of its address and status.
- Its clock has no `runFor`, and its `fast_forward` fires a timer once however often it was due. The harness calls the `runFor` that Playwright's own clock has in the page,
  the function Playwright calls for the same action, then tells the library's clock where it stands, for the pages loaded after. A release of
  Playwright that renames it fails the test of point 5.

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
