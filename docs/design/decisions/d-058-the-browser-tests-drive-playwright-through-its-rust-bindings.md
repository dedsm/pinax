---
status: accepted, point 1 amended for a shared browser (2026-12-25, below)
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

1. **The harness reaches Playwright through `playwright-rs`, by what the library publishes alone** (but for a shared browser, as amended below). The Node program and its messages go. What a test asks for keeps its name, so no test changes.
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
  the driver reads, with no home, and the `cli.js` of the driver the lock pins. A browser of a test's own has the variables of the test's sandbox, the shared one a home and a temporary folder that go with it, and UTC.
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
- It says nothing when a shared browser ends: Playwright's server tells only the program that launched it, and a call left without its answer when the connection closed waits for ever.
  So a test keeps its connection to the program that started the browser (`scripts/run-browser.mjs`), which says why it ended, and each call is raced against that. A call that failed asks the
  browser for a window before it blames the page, and when that fails too waits for that program's word: a browser that is ending refuses a window before anyone is told that it ended.
- A window outlives the handle that is dropped, until the test's process ends, so the harness closes it.
- Its clock runs between its start and its stop, and stopping it where it was started is stopping it in the past once a millisecond has gone by. It is started a minute earlier.

What a browser's CPU is measured by: Chromium's zygote starts the processes that draw and waits for them, and nobody waits for the zygote, so bash's `time` missed them. On
2026-12-25 one full check spent 3,720 CPU s by the kernel's own count of it, and its record held about 2,600. Every browser of the tests is started with `--no-zygote`, which
`tests/driver/browser.json` says once for them all, so it waits for each of its processes itself and all are counted, for about 0.03 CPU s more a window. With one browser for the run, the same check spent 2,601 by the
kernel's count. The browser waits for a
page's process when its window closes, but not always when it is itself closed with the window open, so a test closes its window as it ends and only a killed one's last page may go uncounted. Neither figure holds the loop's own tests, which the check runs only on a change to the loop, about 1,000 to 1,200 CPU s more, and which use no browser.
The same file turns Chromium's smooth scrolling off: a key pressed on a machine busy past its cores began a scroll whose animation was lost, about once in a few hundred, and the page stood still. Without it a key scrolls at once.

The shared browser is started and held by the tooling context (`scripts/run-browser.mjs`), not by the tests' part, so the declaration names node, headless Chromium and the loopback socket for it too.
Its server is Playwright's driver as well, and runs on the same `node` of `tests/driver`, with the same few variables and no home.

## Rejected

- **Our own link**: a wheel made again, which each new action had to be added to twice.
- **Playwright's own test framework, in TypeScript**: the usual choice. The stores, git, encryption and tasks the tests need are built by the Rust harness, so it needs a second link to it, and about 10,900 lines of tests written again.
- **`chromiumoxide`, `headless_chrome`, `thirtyfour`, `fantoccini`**: maintained, but none is Playwright: its waiting, its clock and its reading of roles would be written by us.
- **Playwright's own `launch-server` command, for the shared browser**: it starts the browser at once, where a run that needs none is to start none; it tells nobody why a browser ended early; and it ends by a
  signal, which a killed run never sends. `scripts/with-browser` and `scripts/run-browser.mjs` call the same function of Playwright's and add those three.
- **`playwright`**: the older bindings, with no release since 2022.
- **A page simulated in Node**: no layout, no contrast, and none of the browser's own rules.
- **Vitest with a simulated page, against the real server, for the tests that need no drawing**: tried on 2026-12-25 with ten tests. In the usual set-up it did as much work as Chromium (1.03, in instructions, Chromium's own included). With a jsdom window for each load and the test framework's isolation off it did 0.43 of it, 0.55 beside a harness
  that starts no driver for a test, and all ran at once. 169 of 307 tests could move, for about 670 CPU s a full check, and about 6,600 lines would be written again. A simulated page also passes what a browser fails: hidden text reads as shown, and every box has no size. The web tests stay in Rust. Code of a store's own in the app would be another matter.

## Amended on 2026-12-25

The driver of each test in a shared browser goes: it is started and never used, since the library joins the browser by a connection of its own. That takes a part the library does not publish, which point 1 refused, since any release may break it. The version is pinned, so a break
comes only with a change of it, and shows in the tests of the harness.
So a test in a shared browser starts no program to reach it (`tests/src/browser.rs`, `reached`): it opens the connection the library's own `connect` does, over
the parts it marks as hidden, and asks it for the browser that Playwright's server launched.

**A run shares several browsers.** All of a run's tests shared one, whose main process fills one core while others are idle. A run has one for every `cores` cores
of the machine, and at least one (`tests/driver/browser.json`, the one place that says it). Each test is given the one with the fewest tests in it. The number comes from the web tests' own time, the
fewest browsers within 5% of the fastest at a desk of 24 cores, provided CI's machine of 4 gets no number slower for it by more than 5%, each number in turns with the others:

| | One | Two | Three |
|---|---|---|---|
| Desk, 24 cores, 357 tests, six or seven runs each: wall s, CPU s | 109.2, 1,767 | 107.4, 2,020 | 114.7, 2,083 |
| CI, 4 cores, 379 tests, eight runs each: wall s, CPU s | 479, 1,763 | 490, 1,813 | |

So one browser is for 24 cores, and a machine of 48 has two. That is not what the trial before had shown (91 s with two where one took 145), when each test still started a driver. The desk was never quiet: other builds
ran beside every run, so the numbers were taken in turns, and set against each other where the others had used as much. Each browser's server has a thread of its own: with one thread for them all
that thread was the limit, whatever the number of browsers.

**They draw with the fonts the flake pins**, and no others: Noto Sans for text and Liberation Mono for code, the first a Linux machine can have of the list the web app's design system names, through a
fontconfig file that names their folder alone. Two builds had failed in CI for the width of a line. macOS's Chromium reads no such file and draws with the machine's.

**Late answers are made by hand alone.** For a day the check ran the browser tests of each file a change edits a second time, each answer 1,500 ms
late, here and in CI. That took up to 162 s of a share of CI and found one test of 379 that hung on how fast the app answers, so every build waited for a run that nearly always
told it nothing new. Neither the check nor CI makes one now; `scripts/dev test --late` stays, to look into a test. What is given up: a test that hangs on the pace of an answer is met when it fails, on a slower
machine, and not before it lands. Beside it a second proof went the same day, of the loop's: a test corrected once the code has begun is judged by the reviewer, and not proved to fail again, which took 6 to 8 minutes.

**Late answers are a proxy of our own** (`tests/src/late.rs`): a run may have each answer the app gives a browser come later (`scripts/dev test --late`), to show the test that hangs on how fast the
app answers. Each window goes to the app through a SOCKS proxy in the test's own process, which hands on what the app sent each time it is due, so an answer that goes on and a socket's messages come late as well,
in their order. Nothing in use does that. Playwright's routes hold a whole answer, read its end before giving any of it, and reach no message a socket's server sends without taking the socket's place. Chromium's own emulated latency holds back the head of an answer and
neither what follows it nor a socket. toxiproxy, the usual tool, delays bytes as we need, but by standing at another address, and the app refuses a request whose `Host` and `Origin` are not its own.
What the browser asks of a SOCKS proxy is read and answered by a maintained library, `fast-socks5`: the delay alone is ours. An answer is late by the real clock. The generated bans keep every test from reading it and from sleeping by it, by the
asynchronous runtime's names for both as well, and excuse that one function by name (`comes_late`): it sleeps in the proxy, in no test, and no assertion reads its clock. They leave the runtime's
`timeout` and `interval`, which take the same clock: the harness waits with them, the one as a wait's limit and the other between two looks at the page. Of the product's crates the web server adapter alone may run them.


## Costs

The library is a year old, before its 1.0, and mostly one person's; it changed its API in its last two releases. In the trial our Rust grew by
about 580 lines for the 351 that go, `Cargo.lock` from 256 packages to 346, and a clean build of the tests' library from 30 s to 93 s. By itself it makes no test faster: the shared browser does.
Two of its faults are mended with no release yet: a result nested past 41 levels stops every later call, and a page closed is never freed.

## Reversal

If the library is abandoned or a release we need breaks it, the tests move to Playwright's own framework, never back to a link of our own.
