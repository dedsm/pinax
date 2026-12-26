// The harness's helpers for the gate a test runs and what a step says is next (not a test file itself); beside
// harness.mjs, which holds the brief's per-file bound.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'

// The gate as the story's first, which runs the whole suites whatever was gated before it.
export const wholeGate = (w) => {
  for (const n of fs.readdirSync(w.records).filter((x) => /^gate-[0-9a-f]{40}\.json$/.test(x))) fs.rmSync(path.join(w.records, n))
  return w.loop('gate')
}
// What a step ended by saying is next, as a build reads it: the step, why, and the reviewers a gate's briefs are for. A
// test that only asks what follows a step takes it from there, and runs no `next` beside it.
export const nextIn = (out) => {
  const [, story, step, why, run] = [...out.matchAll(/^(ST\d+[a-z]?|spec-[0-9a-f]+): ([\w-]+): (.*)$(?:\nrun: (.*)$)?/gm)].pop() || []
  assert.ok(step, `no next step in: ${out}`)
  const kinds = [...out.matchAll(/^ *the ([\w-]+) reviewer's brief: /gm)].map((m) => m[1])
  return { story, step, why, run: run || null, ...(kinds.length ? { kinds } : {}) }
}
// A step, ended as `status` says, and what it says is next.
export const stepNext = (w, status, ...args) => {
  const done = w.loop(...args)
  assert.equal(done.status, status, done.out + done.err)
  return nextIn(done.out)
}
// The gate, passed, and what it says is next.
export const gateNext = (w) => {
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  return nextIn(gate.out)
}
