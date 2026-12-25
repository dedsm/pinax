---
status: accepted
date: 2026-12-25
---

# D-053: The web app reads the browser's clock

## Context

A screen no longer followed says since when, and a screen's shape waits 300 ms before it shows. D-043 lets
one file of the app reach the clock, which its lint names `web/src/clock.ts`; nothing had needed it, so the declaration did
not say the app uses one.

## Decision

1. **The declaration's `uses` for the web app names the browser's clock**, in `web/src/clock.ts` alone, which gives the
   time of day and a wait, and nothing else.
2. **Only the app's own state is told by it**: when a screen was read, until when it was up to date, how long a
   screen has been awaited. Every date and count of the store stays the server's, by its clock port.

## Rejected

- **The time from the server**: it is the server's going that is told, so it cannot be asked, and a time sent with each
  answer would date a quiet hour from the last change.
- **A CSS delay for the shape**: a fixed clock cannot hold it, so a test could not prove the 300 ms without waiting.

## Costs

The time is the browser's, which a test sets apart from `PINAX_NOW`.

## Reversal

A server that outlives its run, which could say when it stopped.
