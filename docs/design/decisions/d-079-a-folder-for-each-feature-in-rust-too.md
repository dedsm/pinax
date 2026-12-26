---
status: accepted
date: 2026-12-26
---

# D-079: The commands and the web app's server have a folder for each feature too

Follows D-075, which did it for the browser's side.

## Context

The domains are each a crate, and stay. What stands over them is laid out by kind: one file declares the options of every command, one decides what each request of the web app does, one puts every screen together. So a
story about tasks changes files that every other story changes. Of 154 stories, 110 changed the binary's crate.

## Decision

1. **A command's options are declared in the file of the command.** The file that held them all stays, with the list of the commands and the options all of them take.
2. **`crates/pinax-web` has a folder for each thing a person does, named as in `web/src/features/`**, where the server does something for it: its requests, its answers and what they are made from. What several use, the
   door, a body read as markdown and the headers of an answer among them, is in a shared place that uses no feature.
3. **The binary's web command is split by the same names**: each feature's file reads the store and puts its screens together. The composition root still builds every adapter, and alone does.
4. **One file lists the features**, and a request is looked up in what they offer.
5. **Rust's own privacy holds a folder shut.** A feature's modules are private and its root names what it offers, so reaching past it does not compile. That the shared place uses no feature, that one file alone names them all, and that
   features use each other one way and never in a circle, privacy does not hold: the general reviewer does. A page, a meeting, a review, a person's talks and privacy do so today. What they share goes to the shared place, with the question of whether an answer may be shown while a
   screen is shared, which each answer then replies to in its own feature (D-076). Privacy keeps the switch. No tool is added.
6. **The declaration's `surface` and `published` rows follow the files**, and so do the names of Web's parts in the `reads` of who uses them. No context gains or loses a read, a use or a port, and what a feature may use of another is not declared: the browser's rows (D-075) stay the browser's.

## What was not taken

- **A crate for each feature**: a dozen more crates to declare and to build, for a boundary that a module's privacy holds.
- **Changing the domains**: they are what keeps a fact in one place, and a feature often uses several.
