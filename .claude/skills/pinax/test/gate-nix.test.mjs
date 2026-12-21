// The build loop's offline tests of a done check that names `scripts/dev check --nix`:
// `scripts/dev test .claude/skills/pinax/test/gate-nix.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's, its scripts/dev the stand-in of harness-fakes.mjs.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, RED, world } from './harness.mjs'

const NIX = 'scripts/dev check --nix'
const PLAIN = 'scripts/dev check'

// The story built to its gate with a done check of `done`, the stand-in's answers as given, the gate's record and the
// calls scripts/dev logged during the gate alone.
const gated = (name, done, answers = {}) => {
  const w = world(name, { story: { done_when: done.map((c) => `\`${c}\``).join(' && '), done_commands: done } })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0', ...answers })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  fs.rmSync(path.join(w.fake, 'calls'), { force: true })
  const gate = w.loop('gate', '--json')
  const calls = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').trim().split('\n')
  return { gate, record: JSON.parse(gate.out), calls: calls.filter((c) => /^check\b/.test(c)) }
}

test('ac112a: a done check of scripts/dev check --nix is counted from the gate\'s one full check, which runs the flake\'s checks', () => {
  const { gate, record, calls } = gated('nix-once', [NIX])
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.equal(calls.length, 1, `the full check and the flake's checks ran once, as one command: ${calls}`)
  assert.ok(calls[0].split(' ').includes('--nix'), `the one run carries the flake's checks: ${calls[0]}`)
  assert.ok(calls[0].split(' ').includes('--junit'), `and writes the JUnit reports the gate reads: ${calls[0]}`)
  assert.deepEqual(record.done, [{ command: NIX, exit: 0, reused: true }])
  assert.equal(record.ok, true)
  assert.equal(record.check.flake, true, 'the record says the run carried the flake\'s checks')
  assert.match(gate.err, /^ {2}the full check with the flake's checks: [\d.]+ s wall$/m, 'and so does the line a reader sees its wall on')
})

test('ac112a: the same story\'s plain full check among the done commands is counted from that one run too', () => {
  const { gate, record, calls } = gated('nix-and-plain', [PLAIN, NIX])
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.equal(calls.length, 1, `one run for both: ${calls}`)
  assert.ok(calls[0].split(' ').includes('--nix'), calls[0])
  assert.deepEqual(record.done, [
    { command: PLAIN, exit: 0, reused: true },
    { command: NIX, exit: 0, reused: true },
  ])
})

test('ac112b: a failing flake check in that run fails the gate, naming the done command and its exit', () => {
  // The full check's own phases pass (a plain run of it exits 0); only the flake's checks fail.
  const { gate, record, calls } = gated('nix-fails', [NIX], { 'check.exit': '0', 'nix.exit': '3' })
  assert.equal(gate.status, 1, gate.out + gate.err)
  assert.equal(record.ok, false)
  assert.equal(calls.length, 1, `no second run to pass in its place: ${calls}`)
  assert.deepEqual(record.done, [{ command: NIX, exit: 3, reused: true }])
  assert.match(record.why.join('\n'), /`scripts\/dev check --nix`[^\n]*\b3\b/, `the done command and its exit are named: ${record.why}`)
})

test('ac112b: a failing phase of the full check in that run fails the gate the same way, naming the done command and its exit', () => {
  // The command stops at the failing phase, before the flake's checks: the exit is the phase's.
  const { gate, record, calls } = gated('nix-phase-fails', [NIX], { 'check.exit': '1', 'nix.exit': '0' })
  assert.equal(gate.status, 1, gate.out + gate.err)
  assert.equal(record.ok, false)
  assert.equal(calls.length, 1, `${calls}`)
  assert.deepEqual(record.done, [{ command: NIX, exit: 1, reused: true }])
  assert.match(record.why.join('\n'), /`scripts\/dev check --nix`[^\n]*\b1\b/, `the done command and its exit are named: ${record.why}`)
})

test('ac112c: a done check without --nix runs no flake check in the gate', () => {
  const { gate, record, calls } = gated('plain-only', [PLAIN], { 'nix.exit': '3' })
  assert.equal(gate.status, 0, `the failing flake check was never run: ${gate.out}${gate.err}`)
  assert.equal(calls.length, 1, `${calls}`)
  assert.match(calls[0], /^check --junit \S+$/, 'the full check alone')
  assert.doesNotMatch(calls.join('\n'), /--nix/)
  assert.deepEqual(record.done, [{ command: PLAIN, exit: 0, reused: true }])
  assert.equal(record.check.flake, false)
  assert.match(gate.err, /^ {2}the full check: [\d.]+ s wall$/m)
})
