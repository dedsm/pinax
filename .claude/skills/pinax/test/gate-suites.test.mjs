// The build loop's offline tests of which gate runs the whole suites and what the others run, and of the names a failing
// gate gives: `scripts/dev test .claude/skills/pinax/test/gate-suites.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's, the planted tree of the real scripts/dev
// harness-check.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { gatesOf } from '../loop/lib.mjs'
import { EPIC, junit, nextOf, reviewsBy, world } from './harness.mjs'
import { changeTree } from './harness-check.mjs'
import { FIXED, gateAt } from './harness-ci.mjs'

const callsOf = (w) => {
  const file = path.join(w.fake, 'calls')
  const calls = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter((c) => /^(check|test)\b/.test(c)) : []
  fs.rmSync(file, { force: true })
  return calls
}
const whole = (calls) => calls.filter((c) => /^check\b/.test(c) && !/--no-tests/.test(c))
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

test('AC150m: the whole suites run at the first gate and at the one ready asks for, a gate between them only the tests of the story', () => {
  const w = world('ac150m-two', { at: 'gated' })
  assert.equal(whole(callsOf(w)).length, 1, 'the first gate')
  assert.equal(gateAt(w).full, true)
  reviewsBy(w, { general: [{ severity: 'low', title: 'a nit', where: 'x:1', why: 'y' }] })
  const fix = w.commit(FIXED, 'fix(new): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  const said = passed(w)
  const between = callsOf(w)
  assert.equal(whole(between).length, 0, `no whole suite: ${between}`)
  assert.ok(between.some((c) => /^check --no-tests\b/.test(c)), `formatting, clippy and the conformance checks: ${between}`)
  assert.ok(between.some((c) => /^test .*tests\/tests\/a\.rs$/.test(c)), `the story's own test file: ${between}`)
  assert.equal(gateAt(w).full, false)
  assert.deepEqual(gateAt(w).tests, ['tests/tests/a.rs'], 'its record says what it ran')
  assert.match(said, /not the whole suites[^\n]*tests\/tests\/a\.rs/)
  reviewsBy(w, { closing: [] })
  // Everything is read: what is left is the suites, on this tree.
  const next = nextOf(w)
  assert.equal(next.step, 'gate', next.why)
  assert.match(next.why, /whole suites/)
  const early = w.loop('ready')
  assert.equal(early.status, 1, 'never ready on a gate that ran a part')
  assert.match(early.out + early.err, /whole suites/)
  callsOf(w)
  passed(w)
  assert.equal(whole(callsOf(w)).length, 1, 'the second and last')
  assert.equal(gateAt(w).full, true)
  assert.equal(w.loop('ready').status, 0)
})

test('AC150m: a gate between runs the loop tests a story changes and none it deletes, and asks no suite of a change to the loop', () => {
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
  assert.match(said, /not the whole suites/)
})

test('AC150m: a gate between runs the tests that failed last, and one whose tests fail is a failed gate', () => {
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
  assert.ok(calls.some((c) => /^test\b.*tests\/tests\/prose\.rs::the_checkout_passes/.test(c)), String(calls))
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    2\n}\n' }, 'fix(new): the comment')
  passed(w)
  calls = callsOf(w)
  assert.ok(calls.some((c) => /^test\b.*prose\.rs::the_checkout_passes/.test(c)), `what failed last: ${calls}`)
  assert.equal(nextOf(w).step, 'review', 'passed: the reviews read it')
})

test('AC150m: a first gate a failing suite ended before the other wrote its report is no whole one, and the next runs both', () => {
  const w = world('ac150m-ended', { at: 'tested' })
  plantReports(w, { 'loop.xml': junit([['a loop test', 'left: 1']]) })
  w.answers({ 'check.exit': '1' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', '.claude/skills/pinax/loop/new.mjs': '// one\n', ...DONE }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 1)
  assert.equal(gateAt(w).full, false)
  callsOf(w)
  // The other suite's test fails now, and ends the check before the loop's report.
  fs.rmSync(path.join(w.fake, 'check-junit'), { recursive: true })
  plantReports(w, { 'cargo.xml': junit([['a::ac1_works', 'left: 1']]) })
  w.commit({ 'crates/pinax-new/src/two.rs': 'pub fn two() {}\n' }, 'fix(new): two')
  assert.equal(w.loop('gate').status, 1)
  assert.equal(whole(callsOf(w)).length, 1)
  assert.deepEqual(gateAt(w).failed, ['tests/tests/a.rs::ac1_works'], 'what it saw fail is kept for the next')
  plantReports(w, { 'cargo.xml': junit([['a::ac1_works', null]]), 'loop.xml': junit([['a loop test', null]]) })
  w.answers({ 'check.exit': '0' })
  w.commit(FIXED, 'fix(build): the loop')
  passed(w)
  assert.equal(whole(callsOf(w)).length, 1, 'the whole suites, which none has run')
  assert.equal(gateAt(w).full, true)
})

test('AC150m: a gate run again on the tree the first ran whole keeps its whole run, its record and its figures', () => {
  const w = world('ac150m-again', { at: 'gated' })
  callsOf(w)
  for (const commit of [null, FIXED]) {
    if (commit) w.commit(commit, 'fix(new): another')
    passed(w)
    if (!commit) {
      reviewsBy(w, { general: [] })
      reviewsBy(w, { closing: [] })
      assert.equal(w.loop('ready').status, 0, 'the whole suites passed on this tree')
    }
    assert.equal(whole(callsOf(w)).length, 0, 'the first gate ran them')
    const [first] = gatesOf(w.records)
    assert.equal(first.full, true, 'kept when the gate ran again')
    assert.ok(first.suite.wall_seconds >= 0, 'with what it measured')
  }
})

test('AC150m: scripts/dev check --no-tests runs the formatting, clippy and the conformance checks, and none of the suites', () => {
  const t = changeTree('no-tests')
  t.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() -> u8 {\n    1\n}\n', '.claude/skills/pinax/test/one.test.mjs': "throw new Error('run')\n" }, 'feat(kernel): one')
  const done = t.check('--no-tests')
  assert.equal(done.status, 0, done.all)
  assert.deepEqual([done.tests, done.loop], [[], []], 'no test of the workspace, none of the loop')
  for (const phase of ['formatting', 'clippy']) assert.ok(done.phases.includes(phase), `${phase}: ${done.phases}`)
  assert.deepEqual(done.checks, ['archcheck', 'tools'])
  assert.ok(!done.cargo.some((c) => /^nextest|--doc\b/.test(c)), String(done.cargo))
  assert.match(done.all, /--no-tests/, 'and says what it left out')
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
