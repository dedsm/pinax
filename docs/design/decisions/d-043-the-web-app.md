---
status: accepted, amended by D-067, D-071 and D-075, by D-090 (its colours), and by D-108 (the page that asked for an update goes on in the next run)
date: 2026-12-24
---

# D-043: The web app is a second face, on a ready-made design system

## Context

EP18 adds an app in the browser. Pinax's rules sit in pure contexts, a command computes its change as a plan and the
command line applies it, and Views holds what is shown. An app that ranked, worded or wrote anything itself would be a second
Pinax. Its screens will be built by agents, which restyle and reinvent components unless something stops them.

## Decision

The declaration gains each context, port and read in the story that first needs it:

- the day's story: **Web** (interface; reads Kernel and Views; its port Secrets gives an unguessable value), **Web server
  adapter** (reads Web, and the built app, which it holds; implements Secrets from the system's random source) and **Web
  app (the browser's side)** (`web/`, no crate; reads the types of Web's answers);
- the page's story: Links gives, for a link to a page, the line of the body that holds it or the field that does, and a
  body's links resolved; Capture gives the log's lines for a page, as it does now; Views gives the fields a page's kind
  has, which Pages declares, with their values; Meetings gives the name of a page that may leave the store, its neutral
  id. The composition root hands them to Web, which reads Links' public surface to ask it for a text's links and never
  looks for one itself;
- the live changes' story: Web's port StoreChanges, which the file system adapter implements, so it reads Web's ports; and
  Web reads the kernel's sequence matcher (`difflib`), to find what differs between two readings of a screen;
- the sessions' story: Web's port Sessions, and **hc adapter** (reads Web's ports and the process toolkit), which
  implements it. The page a session was started from is one of the store lines `pinax where --hook` prints: Attention
  words it, and the composition root reads `PINAX_PAGE` and hands it over, so it shows whatever `contexts.workspaces` says.

1. **Web** is a pure context: which request is which view, who may ask, what changed and how a screen differs from what it showed, which
   sessions are the app's. It holds the ports for what it asks of the outside.
2. **The web server adapter** holds the socket and the random source: of the product's crates, axum, and the asynchronous
   runtime it needs, live there alone. The tests' part has a runtime and a loopback socket too, for its browser's library
   and its own requests (D-058). **The hc adapter** starts and streams sessions. The file system adapter watches the store.
3. The app is TypeScript and React in `web/`, built into the binary. It computes nothing Pinax could: no rank, no date,
   no wording of a refusal. The clock, storage and the network are each used in one file of it. An answer is a contract
   Views has already, or a type of Web's own for what no contract holds, whose words Views gives for the day, and Web
   and the app for the rest, each naming the files that hold them in its published output; the TypeScript types are
   generated from both. Neither Web's types nor the app's addresses are published language: both sides are one binary,
   and an address holds a port and a key that end with the run. The command, its flags, what it prints, its config keys,
   `PINAX_HC`, `PINAX_PAGE` and the labels `pinax.store` and `pinax.page` (D-057) are.
4. **Security.** Loopback only. A key that works once, carried after the address's `#` so it is in no request or log, is
   exchanged for a token that ends with the run, which the page keeps for its tab's life and sends itself; never a cookie,
   since a browser sends one to every server on the same machine whatever its port. `Host` and `Origin` are checked on every
   request, a stream's opening included; a content policy allows the served origin alone. A store's text is never markup.
   Pinax prints the address and starts no browser: an opener would put the key in a process's arguments, which any
   user of the machine can list. The port is a free one each run unless `--port` fixes it, and a fixed one gives something
   up: on a computer other people use too, one of them can serve the same port first and leave a page in the browser,
   which has the app's origin and takes the next run's key. No check of the server's can tell that page from the app, so
   `--port`'s help says it and advises the default.
5. **Primer** (`@primer/react`, `@primer/primitives`) is the design system. An agent looks a component up before writing
   markup, uses it as it is, and changes the design when nothing fits; a component of our own comes last, from Primer's
   tokens, with a decision record.
6. Checks hold it: Primer's own lint of its components and of styles, both with nothing switched off; no plain control or
   inline style in a screen; no deprecated component, and an experimental one only with a record. Primer is imported in `web/src/ui/`
   alone, which passes its components on under the app's names and holds no design of its own, so changing the system
   is that folder and a look at each screen.
7. A session is found by a label of Pinax's own. Any other label is the machine's setting, passed on unread: Pinax knows
   hc and not the terminal app over it, so where a session is shown is that app's business (but for the one space it finds or makes there: D-071).
8. A session runs in **hc** (herdr-core, Apache-2.0), protocol generation 1, reached through `hc connect` and found as
   every program Pinax runs is, by its variable (`PINAX_HC`, published) and then the PATH, but never baked in: the person's terminals must reach the same hc. Without it the app only
   loses sessions.
9. xterm.js draws a session's screen: the bytes are the terminal's, and nothing in Pinax reads them but
   the hc adapter, which looks for the end of the opening alone (D-042). It styles its rows with
   `<style>` elements and `style` attributes, which the content policy refuses, so the app gives it both through the
   style sheet's own interface (`web/src/features/sessions/policy.ts`, D-031) and the policy stays as it is.
10. D-041 holds for the TypeScript too.
11. A body's markdown is read by pulldown-cmark in Web, into pieces the app lays out with its own components; no HTML is
    made of it on either side. Links says which wikilinks a text holds (its verbatim spans are not CommonMark's, D-031), so
    each is put into the text as a mark markdown reads as a word, and taken out of what the parser gives.
12. Whether an address names a page is told only to a request with the token: a page's address itself
    answers the app, whatever it names.
13. An open screen hears of a change by a request the server holds until there is one, answered with the changed pages'
    paths, or with none while the store is locked or being unlocked. The app then sends the screen as it showed it and is answered with the screen now and the same one marked, so
    Web alone compares, and the server keeps no screen. A change is one of bytes: Web compares digests of the store's
    files, so an event that changed nothing is not told. D-067 has the last commit and what was seen, which are told as well.
    However much is written while the store is being read, one more reading follows.
    A window draws its own change once and passes over the news of it. The answer to a change, and to a page seen, says when
    the store changed by it, unless anything else changed in that moment: the composition root notes what each file the app
    writes held and was given, and Web compares that with the store. The window takes nothing for its own when it is not
    told, when it had not heard of all that came before, or when the store changed again before it drew. It then marks all
    that differs, its own change beside the other program's, so none is lost.
14. A session's stream and the list of sessions are each a WebSocket, whose opening carries the token as a subprotocol (a
    browser lets a page set no header there), so it is in no address, and passes the checks of any request. What the
    browser has drawn, it says, and hc is told, so a program that prints without end waits for the page. An empty
    message to the browser says that the opening screen is whole. Each stream is an `hc
    connect` of its own, which ends with the socket; the session does not. The list of
    sessions goes one way, as the changes do (13), and is a stream because hc tells of a change only on a connection that is
    subscribed: one subscription lives as long as the page, and none is missed. A held request would subscribe again
    each time, and lose what changed between two of them. The list itself is asked for again at each notice either way (D-042).
15. A screen asked for while another command is unlocking the store is answered at once, saying so, since requests are
    answered one at a time and a wait there holds back the app's own files. The browser then asks for the unlock's end,
    a second request the server holds, waited for on a thread of its own, up to the bound a command waits. The changes
    (13) cannot tell it: an unlock that ends changes no byte of the store, and a store that is not watched has none.

## Rejected

- **A stream of events** (`EventSource`, a WebSocket) for the changes. Neither can send the token as a header
  (a WebSocket can carry it as a subprotocol, 14), and a held request says as much with nothing left open to parse or to
  resume.
- **The app comparing two screens itself.** It would need a second matcher and its own rule of what a block and a
  sentence are, which the browser's side does not compute.
- **The server keeping what each open screen showed.** It would hold decrypted text for tabs it cannot know are closed.
  Of a page's own text it notes a digest of the last eight versions shown (D-067), never the text.
- **notify's debouncer** for the wait until a burst of writes ends. It passes on the reads its watcher hears, Pinax's own
  among them, so each reading would ask for the next.

- **Carbon.** As complete, with a side panel and a date picker Primer lacks. Its help for agents is a hosted service that asks
  for an account, and it has no lint of its components that we found.
- **Mantine, Radix Themes, Fluent, Cloudscape.** No official lint of both components and styles that we know of.
- **shadcn/ui.** It copies components into the project to be edited, the opposite of point 5.
- **Server-sent events and requests** for a session's bytes. One way only, so each key would be a request, and text only.
- **A nonce or `unsafe-inline`** for xterm.js's styles: a policy looser everywhere for one component.
- **xterm.js's WebGL renderer.** It draws on a canvas, so the screen's text would be in no element that a reader or the
  browser's search finds.
- **tmux** for the sessions. It keeps a terminal alive as well, but it draws its own screen, so a browser would show tmux's
  rendering or parse its control mode, and it cannot tell whether an agent works or waits.
- **A terminal process of Pinax's own.** The session would end with `pinax web`.
- **react-markdown** for a page's body. It reads markdown as well, for a tree of packages more in the browser's side,
  and would still need the wikilinks' marks.
- **A router (React Router, TanStack Router, Wouter).** Each takes a screen it leaves off the page and restores at most the
  scroll. Back must find the day as it was left, its groups open and the keyboard where it stood, with nothing
  read again unless the store changed, so each screen left stays mounted in React's own `Activity`; what a router would add is a table of two addresses.
  The history is reached in one file, `web/src/history.ts`. A third kind of address, or one with parameters, is when to
  look again.
- **The server runs `pinax` and parses its output.** One source of behaviour, at a process a click and a second parser of
  Pinax's own text.
- **Agent answers built into the app.** A session is the whole agent, already allowed what the person allows it.
- **Always running, as a service.** A port open on a decrypted store all day, for a start of a moment.

## Costs

A second language with its own packages, built under Nix. The first asynchronous code. Browser tests, kept to what only
a browser shows. The app looks like GitHub.

## Reversal

Three records in one epic for components of our own say the system does not fit. A session stream that cannot be drawn
faithfully sends ST123 back to `hc attach` in a terminal, the app linking to it.
