// The build loop's offline tests of which tests a gate runs, and of the names a failing gate gives: `scripts/dev test .claude/skills/pinax/test/gate-suites.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's, the planted tree of the real scripts/dev
// harness-check.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, junit, nextOf, world } from './harness.mjs'
import { changeTree } from './harness-check.mjs'
import { FIXED, gateAt } from './harness-ci.mjs'

const callsOf = (w) => {
  const file = path.join(w.fake, 'calls')
  const calls = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter((c) => /^(check|test)\b/.test(c)) : []
  fs.rmSync(file, { force: true })
  return calls
}
const whole = (calls) => calls.filter((c) => /^check\b/.test(c) && !/--no-browser/.test(c))
const passed = (w) => {
  const done = w.loop('gate')
  assert.equal(done.status, 0, done.out + done.err)
  return done.out
}
const DONE = { 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }
// The conformance checks as their folder names them, the names the gate knows their lines by.
const CHECKS = Object.fromEntries(['archcheck', 'prose'].map((name) => [`scripts/check.d/${name}`, '#!/bin/sh\n']))
const plantReports = (w, files) => {
  fs.mkdirSync(path.join(w.fake, 'check-junit'), { recursive: true })
  w.answers(Object.fromEntries(Object.entries(files).map(([name, text]) => [`check-junit/${name}`, text])))
}

test('AC150m: a gate runs the loop tests a story changes and none it deletes, and asks no suite of a change to the loop', () => {
  const kept = '.claude/skills/pinax/test/kept.test.mjs'
  const gone = '.claude/skills/pinax/test/gone.test.mjs'
  const crate = 'crates/pinax-kernel/tests/one.rs'
  const w = world('ac150m-loop', { at: 'gated', base: { [gone]: '// one\n' } })
  w.write(kept, '// two\n')
  w.sh(['git', 'rm', '-q', gone])
  w.sh(['git', 'add', kept])
  w.commit({ [crate]: '#[test]\nfn one() {}\n' }, 'feat(build): the loop')
  callsOf(w)
  const said = passed(w)
  const ran = callsOf(w).filter((c) => /^test\b/.test(c)).join('\n')
  for (const f of [kept, crate, 'tests/tests/a.rs']) assert.ok(ran.includes(f), `${f}: ${ran}`)
  assert.ok(!ran.includes(gone), `a deleted file is no test to run: ${ran}`)
  assert.match(said, /whole suites[^\n]*CI/)
})

test('AC150m: a gate runs the tests that failed last, and one whose tests fail is a failed gate', () => {
  const w = world('ac150m-failed', { at: 'tested' })
  plantReports(w, { 'cargo.xml': junit([['prose::the_checkout_passes', 'a comment'], ['a::ac1_works', null]]) })
  w.answers({ 'check.exit': '1' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'tests/tests/prose.rs': '#[test]\nfn the_checkout_passes() {}\n', ...DONE }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 1)
  callsOf(w)
  fs.rmSync(path.join(w.fake, 'check-junit'), { recursive: true })
  // The conformance checks pass; the test that failed last fails again.
  w.answers({ 'check.exit': '0', 'test.exit': '100', 'junit.xml': junit([['prose::the_checkout_passes', 'a comment']]) })
  w.commit(FIXED, 'fix(new): another')
  const again = w.loop('gate')
  assert.equal(again.status, 1)
  assert.match(again.out, /prose::the_checkout_passes/)
  let calls = callsOf(w)
  assert.equal(whole(calls).length, 0, String(calls))
  assert.ok(calls.some((c) => /^test\b.*tests\/tests\/prose\.rs/.test(c)), String(calls))
  w.answers({ 'test.exit': '0', 'junit.xml': junit([['prose::the_checkout_passes', null], ['a::ac1_works', null]]) })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    2\n}\n' }, 'fix(new): the comment')
  passed(w)
  calls = callsOf(w)
  assert.ok(calls.some((c) => /^test\b.*prose\.rs/.test(c)), `what failed last: ${calls}`)
  assert.equal(nextOf(w).step, 'review', 'passed: the reviews read it')
})

test('AC150c: a failing gate names each check and each test that failed, a conformance check\'s own line beside the test that ran it', () => {
  const w = world('ac150c-names', { at: 'tested', base: CHECKS })
  const line = 'prose: a comment in Rust code: crates/pinax-new/src/work.rs:7: // why'
  const lost = Array.from({ length: 9 }, (_, i) => [`day::case_${i}`, `left: ${i}\nright: 0\nmore\nmore`])
  plantReports(w, { 'cargo.xml': junit([...lost, ['prose::ac119i_the_checkout_passes', `assertion failed: the check exited 1\nstdout:\n${line}`]]) })
  w.answers({ 'check.exit': '100' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', ...DONE }, 'feat(new): the thing')
  const gate = w.loop('gate')
  assert.equal(gate.status, 1)
  const record = gateAt(w).why.join('\n')
  for (const said of [gate.out, record]) {
    for (const [name] of lost) assert.ok(said.includes(name), `${name}: ${said}`)
    const beside = said.split('\n').find((l) => l.includes('prose::ac119i_the_checkout_passes'))
    assert.ok(beside?.includes(line), `the check's line beside the test's name: ${said}`)
  }
})

test("AC150c: any conformance check's line stands beside the test whose output holds it, and a failing phase of the check is named", () => {
  const w = world('ac150c-phase', { at: 'tested', base: CHECKS })
  const line = 'archcheck: A1: crates/pinax-new reads pinax-views'
  plantReports(w, { 'cargo.xml': junit([['archcheck::the_declaration_holds', `left: 1\nright: 0\n${line}`]]) })
  w.answers({ 'check.exit': '100' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', ...DONE }, 'feat(new): the thing')
  const beside = w.loop('gate').out.split('\n').find((l) => l.includes('archcheck::the_declaration_holds'))
  assert.ok(beside?.includes(line), beside)
  // The line scripts/dev check itself ends a failing phase with.
  const t = changeTree('phase-fails')
  t.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): a change')
  fs.writeFileSync(path.join(t.dir, 'clippy-fails'), '')
  const done = t.check()
  assert.notEqual(done.status, 0)
  fs.rmSync(path.join(w.fake, 'check-junit'), { recursive: true })
  w.answers({ 'check.exit': '101', 'check.out': done.all })
  w.commit(FIXED, 'fix(new): the word')
  const gate = w.loop('gate')
  assert.equal(gate.status, 1)
  assert.match(gate.out, /^ {2}- .*\bclippy\b/m)
  assert.match(gateAt(w).why.join('\n'), /\bclippy\b/)
})

test('AC150c: a failing conformance check is named, with the line it gave', () => {
  const w = world('ac150c-check', { at: 'tested' })
  const line = 'archcheck: A1: crates/pinax-new reads pinax-views, which its reads does not hold'
  w.answers({ 'check.exit': '1', 'check.out': `== scripts/check.d/loop\nfine\n== scripts/check.d/archcheck\n${line}\n` })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', ...DONE }, 'feat(new): the thing')
  const gate = w.loop('gate')
  assert.equal(gate.status, 1)
  for (const said of [gate.out, gateAt(w).why.join('\n')]) {
    assert.match(said, /scripts\/check\.d\/archcheck[^\n]*which its reads does not hold/)
    assert.doesNotMatch(said, /check\.d\/loop/)
  }
})
