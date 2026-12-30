---
status: accepted, point 1 amended for a shared browser (2026-12-25, below), point 5 and the late answers for the tests that went, and what a browser's CPU is counted by (2026-12-26, both below), how a test says what the page has (2026-12-27, below), and which libraries are built optimised (2026-12-29, below)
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
2. **The browser and Playwright's driver are the ones the flake and the web app's lock already pin.** The library downloads nothing. Its own Playwright is 1.65.2, and ours is the same since 2026-12-27 (1.64.1 beside it broke nothing in the trial); the two move together where a release allows it.
3. **Its default features are taken but `native-tls`**, which needs OpenSSL and a tool to find it. No test speaks TLS.
4. **The tests' part of the declaration may use an async runtime and a loopback socket**, which the generated bans refuse now, for the library and for the requests a test makes with no browser. D-043 keeps both in the web server adapter
   alone: that stays so for the product's crates, and the reason the bans print says it of them. The declaration names the runtime apart from the
   socket, so it names it for the web server adapter as well, which already had it under the socket's name.
5. **The faults the trial met are held by tests of the harness** (one of the three alone since 2026-12-26, below): a text to evaluate that is a function's name, the last answer missing from what was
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
- It sends the harness the body of an answer as JSON and base64 (every answer's but those of the app's script and stylesheet, which the harness asks for only when a test does), which a debug build reads slowly: 0.2 to 0.4 CPU s of a test. The crates that read it were
  built optimised in the `dev` profile first, which halves that. Since 2026-12-29 every library the tests are built with is (`[profile.dev.package."*"]`, `opt-level = 2`), the workspace's own crates as before: the whole suite took 1,558 CPU s
  where it took 1,713 with those four alone (9% less, two runs each) and the check ended 10 s sooner, on 24 cores. A compile from nothing takes 474 s of CPU in place of 271, paid when the lock file, a manifest's profile or the toolchain changes, which one CI run in 24 and
  almost no build here meets. A lighter level gave 7% for 386 s, and is not used. It stays because the tests take less on CI's machines too. The change's first run there, stopped at the check's limit in three of its six shares, ran 1,332 to 1,336 tests in the other
  three that the runs before it ran as well: 835 to 840 s of wall in all, where the seven full runs before it took 1,012 to 1,182 s for the same tests, and 437 to 441 CPU s where they took 546 to 655. A check job with no compile cache takes 10 to more than 15 minutes, so its limit is
  40 where it was 15. rust-cache reads the crates' manifests for its key and never the root's, which holds the profiles, so the workflows put a digest of these in it: without that the old cache came back as an exact hit, and `main` would have saved no other.
- It calls a text that turns out to be a function. A text to read is therefore handed to a function of ours as its argument, and that function evaluates it.
- It tells of each event in a task of its own, and only while the harness asks something of it. Before what was heard is read, the page is asked
  for nothing and an empty task is waited for: the runtime has one thread and runs its tasks in the order they were made, so every event sent before the page's reply is told by then.
- An answer it tells of does not say which request it answers; a request says which answer it had. So each answer is matched to the first request that had one of its address and status.
- Its clock has no `runFor`, and its `fast_forward` fires a timer once however often it was due. The harness calls the `runFor` that Playwright's own clock has in the page,
  the function Playwright calls for the same action, then tells the library's clock where it stands, for the pages loaded after. A release of
  Playwright that renames it fails the tests that let time pass.
- It says nothing when a shared browser ends: Playwright's server tells only the program that launched it, and a call left without its answer when the connection closed waits for ever.
  So a test keeps its connection to the program that started the browser (`scripts/run-browser.mjs`), which says why it ended, and each call is raced against that. A call that failed asks the
  browser for a window before it blames the page, and when that fails too waits for that program's word: a browser that is ending refuses a window before anyone is told that it ended.
- A window outlives the handle that is dropped, until the test's process ends, so the harness closes it.
- Its clock runs between its start and its stop, and stopping it where it was started is stopping it in the past once a millisecond has gone by. It is started a minute earlier.

What a browser's CPU is measured by: Chromium's zygote starts the processes that draw and waits for them, and nobody waits for the zygote, so bash's `time` missed them. On
2026-12-25 one full check spent 3,720 CPU s by the kernel's own count of it, and its record held about 2,600. Every browser of the tests is started with `--no-zygote`, which
`tests/driver/browser.json` says once for them all, so it waits for each of its processes itself and all are counted, for about 0.03 CPU s more a window. With one browser for the run, the same check spent 2,601 by the
kernel's count. The browser waits for a
page's process when its window closes, but not always for those left when it ends itself: tini waits for these since 2026-12-26 (below). Neither figure holds the loop's own tests, which the check runs only on a change to the loop, about 1,000 to 1,200 CPU s more, and which use no browser.
The same file turns Chromium's smooth scrolling off: a key pressed on a machine busy past its cores began a scroll whose animation was lost, about once in a few hundred, and the page stood still. Without it a key scrolls at once.
And it has Chromium paint whole each tile of the page that changed, not the changed part of it over what was there (`--disable-partial-raster`): painted in parts, the edge of a rounded corner or an icon came out up to 5 of 255 levels lighter or darker by what had been painted
when, so two drawings of one screen differed (2026-12-30). It costs no CPU that shows: over three rounds of the 23 tests of `web_page`, `web_tasks` and `web_lists`, run in turn with it and without, the browser took 83, 67 and 59 CPU s with it and 81, 75 and 62 without, on a machine others used too.
The tests have it as well as the drawings, so that one list says how every browser starts.
And it has V8, which runs the pages' scripts, leave out its optimising compilers (`--no-maglev --no-turbofan`) and note where each piece of code stands as it compiles it, not by reading the whole script again when an error asks
(`--no-enable-lazy-source-positions`). What they compile pays for itself in a page that stays open, and a test's lives a second or two: without them `web_page`'s tests took 6% less CPU over five rounds (2026-12-26). What a page does, shows and says is the same; how fast its scripts run once it has been open for long is not what these tests can tell.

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

## Amended on 2026-12-26

**No run gives the browser its answers late.** For a day the check ran the browser tests of each file a change edits a second time, each answer
1,500 ms late, through a SOCKS proxy of ours in the test's own process; then such a run was made by hand alone. It took up to 162 s of a share of CI
and found one test of 379 that hung on how fast the app answers. The proxy, its library (`fast-socks5`), its scripts and
the flag are gone. What is given up: a test that hangs on the pace of an answer is met when it fails, on a slower machine, and not before it lands. Beside it a second proof went, of the
loop's: a test corrected once the code has begun is judged by the reviewer, and not proved to fail again, which took 6 to 8 minutes.

The generated bans keep every test from reading the real clock and from sleeping by it, by the asynchronous runtime's names for both as well. They leave the runtime's
`timeout` and `interval`, which take the same clock: the harness waits with them, the one as a wait's limit and the other between two looks at the page. Of the product's crates the web server adapter alone may run them.

**The tests of the harness hold the faults a run meets, and no more.** Of the three of point 5, the last answer missing from what was heard keeps its test, since what a
test says was sent rests on it. Two are given up: a text that is a function's name, and a clock let run past a timer that repeats. The harness
still guards against both, no test has such a text or such a timer, and a release that brought either back would be met only by one that did.
Gone too are the tests of the line that counts the browsers' CPU (its figure has one again, below), of a run without the pinned fonts, which the harness still
refuses, and of the programs a test in a shared browser starts, which are still none.

**Every process of a run's browsers is counted.** A browser that ends does not wait for all its processes, and one that is killed for none. They then went to the sandbox's first process, and their CPU was in no figure: ten runs of
one file read from 5 to 21 s. On Linux the browsers' server now runs under `tini -s` (`scripts/with-browser`), which such processes go to and which waits for them, so bash's `time` counts them, in the browsers' own line and in the tests' phase. The flake's
shell has it, and the declaration names it among the tooling context's outside programs. Ten runs of the Inbox's tests, held to four cores, read 11.6 to 12.0 s for the browser, and up to 15.2 s beside other builds. A test of the harness sets the line against what the kernel says of two browsers, one of them killed. Reading `/proc` before the end was the other way: it misses a browser that ended earlier, and the phase would still leave out what it
found. macOS has nothing a process can be handed to in this way, so its figure may still fall short. A browser a test has for itself is counted with that test, as before.

**A look at a screen waits until it stands still.** `Window::audit` first waits until nothing drawn moves, at three looks with a drawn frame between each two, so a movement that another's end sets off is waited for too; what never ends moving is left out. The frame is told by an
`IntersectionObserver`: `requestAnimationFrame` is one of the things a test's stopped clock stops.

**Screens are tested in walks, those there were and each new one, but for a file where walks save less than a quarter of the CPU.** A walk is one test that goes through a screen in named steps, on one store and in one window, and a table asks the server, with no browser, what the server decides. Two trials of 2026-12-26, and what landed, each held to four cores and in turns with the tests it replaces:

| | CPU of the Inbox's tests that were | Planted faults caught, of ten | Runs that failed, of ten |
|---|---|---|---|
| The tests that were | 100% | 7 | |
| The trial: three walks, one of 26 steps, and a table | 52% | 10 | 0 |
| What landed: five walks of at most 9 steps, and a table | 52% (23.4 s where they took 45.0, medians of five) | 10 | 0 |

A walk of 26 steps hides all that come after the one that fails, so it was split; each more walk costs a store, a server and a window. Split, they took 61% on `main` as it was by then, and 52% once the store they all start from was built once a run, as the harness's other starting stores are, which the tests that were did not do. The tests of the other screens were to be written again only had the walks taken under 35% of the CPU; on 2026-12-26 it was asked for all the same, half the CPU being worth it, file by file, each file keeping its tests where walks take more than 75%. New screens are tested in walks (AGENTS.md, rule 9).

What came of the other twelve files, on the same day: none kept its old tests, and 376 tests became 197. Old and new ran in turns on the same four cores, three times each or more, beside other builds, the browser's processes counted. The CPU is the middle of the runs, in seconds, and the share is of those (by the means of their three runs, which their story gives, `web_change` took 56% and `web_changed` 55%); five faults were planted in each file's part of the app, one at a time.

| File | Tests, old and new | CPU s, old and new | New of old | Faults caught of five, old and new |
|---|---|---|---|---|
| `web_change` | 56, 32 | 179, 95 | 53% | 3, 5 |
| `web_changed` | 42, 24 | 74, 42 | 57% | 4, 5 |
| `web_page` | 35, 21 | 195.9, 125.3 | 64% | 5, 5 |
| `web_person` | 27, 20 | 123.2, 54.5 | 44% | 5, 5 |
| `web_lists` | 26, 11 | 129.3, 76.8 | 59% | 5, 5 |
| `web_meeting` | 28, 17 | 96.5, 48.3 | 50% | 5, 5 |
| `web_reviews` | 23, 20 | 54.6, 21.7 | 40% | 5, 5 |
| `web_session` | 35, 14 | 102.3, 57.3 | 56% | 5, 5 |
| `web_live` | 33, 9 | 105.1, 58.4 | 56% | 4, 5 |
| `web_day` | 30, 11 | 63.5, 21.6 | 34% | 4, 5 |
| `web_find` | 16, 8 | 46.5, 30.7 | 66% | 3, 5 |
| `web` | 25, 10 | 101.4, 62.0 | 61% | 3, 5 |

The new tests caught all sixty faults and the old 51, none of which the new missed in the end: three got past the new tests at first, two of `web_change` and `web_changed` and one of `web_live`, and those tests were mended. Each file's new tests then passed five runs of five.
The machine was busy, so single turns vary: one of `web_lists` (79%), one of `web_find` (92%) and two of `web` (100% and 83%) were past 75% by themselves, and `web` was given five turns more after the first of its two. `web_live` was first measured with ten walks, past 75% in two turns of four (126% and 81%); two of its walks were then made one, and its figures above are of that.
Two things were met on the way and left as they are. A commit made by another program while a screen is drawn can leave the app holding a page's new text as that of the version before it. And Back, after a reload, to a page left lower down is tested by nothing.

The other trial had CI compile the tests once for its four Linux shares. A run took 95 s longer, since the shares wait for the one job that compiles. The compiler's shorter debug lines, tried beside it, took 7.5 s off the longest job. Neither is taken: CI compiles in each share.

## Amended on 2026-12-27

**A test waits for what it checks.** At least seven browser tests failed now and then in one day, most on a busy machine: they read the page at one instant, or sent a key to whatever had the focus. What a test says of the page now looks again
until it holds or 20 s pass (`tests/src/waiting.rs`), and a key names the part it is for and is sent once that has the focus. The generated bans refuse the harness's reads of the page at one instant and its keys that name nothing, by the lint that refuses a sleep.
What was heard of the browser (`traffic`, `cookies`, `complaints`) is not the page and is not banned. What did not happen is looked for once, after a sign the check itself waits for (`has_by_then`, `never_says`). The places that mean one instant are the allowances themselves, each with its reason: `git grep -n -A3 "clippy::disallowed_methods" -- tests` lists them.

What is the library's is taken from it: the focus, a field's value, a count, a part's text, the address and the title are its `expect` and `expect_page`. The rest is one loop of the harness's own (`Window::comes_to`), since most of what these tests
say is a list or a place a script reads, for which the library has no check, or a colour by its name, where its own check (`to_have_css`) takes the value alone, which the design system may change: Playwright's `expect.poll` is not in its Rust bindings, and their `wait_for_function` tells neither the value the page had last nor, by
default, looks again while a test's clock stands still, being called by the page's `requestAnimationFrame`. Where a release brings `expect.poll`, the loop goes.

Rejected: a ban of the library's own reads, since no test holds the library's page, only the harness; and a wait in every read, by which a test that says something did not happen, or is so at once, would hide the fault it is there for.

What failed now and then was found by fifty runs of every browser test with every core at work, and by reading what each test waits for. Each was seen in one of the runs below:

| Test | Failed | Cause | Now |
|---|---|---|---|
| `web_live`: a change by an editor, another Pinax or git reaches the open page | 3 of 50 | git takes a commit back by removing the page and writing it again, and the page asked for in between is truly not there | that step alone may meet a 404 |
| `site`: a recording shows the pointer go to what is pressed | 2 of 50, and 7 and 1 of 50 in later runs | a film is real time: with every core at work it lacks frames, and the press comes late after its mark | the page times each press and each frame it draws, and another film is taken, five at most, only where it measured the machine slow; any other fault fails at the first film |
| `site`: the same recording | 1 of 50 | the test drew a frame of the film before the browser had one to give, and read an empty canvas as black: some 200 of 7200 readings under load, and no film was black | the frame is drawn again until there is one |
| `web_session`: a session moves to the page beside it by one message | 1 of 50 | the stream of the sessions tells of the move before the request that made it is answered | the harness's `hears` waits until a request is among those answered |
| `site`: the same recording | 1 of 50 | the harness brought the pointer to the page's middle with the marks already on, so a film begun on a busy machine opened with that move's own mark | the marks are on once the pointer is there |

Which tests ran fifty times, with every core of the 24 at work, on which version of the change:

| Version | Tests | Time | One-minute load | Passed 50 of 50 |
|---|---|---|---|---|
| 17952d89 | all 350 of the browser's test files | 4187 s | 19 to 99 | 347 |
| d8f9d3f2, rebased and those three put right | all 353 | 4499 s | 19 to 100 | 351: not the recording's, nor one of `web_page` |
| ccd9ce33, what the first review found put right | 41 of 354, those of the fifth row but three | 650 s | 74 to 116 | 40: not the recording's |
| f262f665 | the recording's | 487 s | 57 to 108 | 1 |
| f549fa49, what the second review found put right | 44 of 354: those changed since the second whole set, and those that call a function of the harness that does something else since (`never_says`, `has_by_then`, the start of a recording) | 678 s | 52 to 109 | 43: not the recording's |
| 541249c8 | the recording's | 421 s | 67 to 103 | 1 |
| ca3adb61, what the third review found put right | the recording's | 424 s | 51 to 108 | none: 49 of 50 |
| 5a3152de, the last that changed a test | the recording's, the one it changed | 426 s | 66 to 108 | 1 |

The whole set was not run on the last version: whoever drove the build chose so on 2026-12-27, two whole sets having run on versions close to it. The other 310 tests ran fifty times on d8f9d3f2 and not since.
Two functions many of them call were written anew after it to do the same, `tab_to` (its allowance moved to each statement) and `Window::comes_to` (its one look given a name), and those tests were not repeated for it.
The one of `web_page` opens no browser: it counts the programs the server starts, and once found four where two are usual. Its cause was not found; 720 more runs of what it counts, and its fifty of the third row and of the fifth, did not show it again, and it now names the programs when it fails.

The rest were put right by reading, none of them seen to fail in these runs for that cause:

- **What was waited for was on the page being left**, or on a page visited before and hidden: `web_page` (a link followed, a page beside gone to), `web_person`, `web_change` (its header), `web_meeting` and `web_reviews` (the notes' box, a mark, a link), `web_session` (a page still hidden).
- **A link, a button or a mark was pressed or measured before it was there**: `web_page` (left by keyboard), `web_session`, `web_live`, `web_lists`, `web_changed`, `web_tasks` (a row moved up before the second press).
- **An answer still on its way was taken for the one asked**: `web_meeting` (a live update could satisfy the check before the held request was answered), `web_privacy` (the eye's own answer), `web_session` (a width read right after each key).
- **A check that proved nothing, or not always**: `web_privacy` compared names that were empty and looked for a button only when one look found it; `web_meeting` said nothing was written with no sign that it would have been.

## Costs

The library is a year old, before its 1.0, and mostly one person's; it changed its API in its last two releases. In the trial our Rust grew by
about 580 lines for the 351 that go, `Cargo.lock` from 256 packages to 346, and a clean build of the tests' library from 30 s to 93 s. By itself it makes no test faster: the shared browser does.
Two of its faults are mended with no release yet: a result nested past 41 levels stops every later call, and a page closed is never freed.

## Reversal

If the library is abandoned or a release we need breaks it, the tests move to Playwright's own framework, never back to a link of our own.
