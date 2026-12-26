// The build loop's offline tests of code written while the tests reviewer reads: when its findings are owed an answer,
// and which corrected test red proves again: `scripts/dev test
// .claude/skills/pinax/test/tests-beside-code.test.mjs`, and every file of the folder in scripts/check.d/loop. The world
// each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, RED, junit, nextOf, reviewBy, world } from './harness.mjs'
import { nextIn, stepNext } from './harness-next.mjs'
import { FIXED, begun, fast, started } from './harness-ci.mjs'

const CODE = { ...FIXED, 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }
const TEST = (n) => ({ 'tests/tests/a.rs': `#[test]\nfn ac1_works() { assert_eq!(1, ${n}) }\n` })
const finding = (severity) => ({ severity, title: 'a wrong one passes', where: 'tests/tests/a.rs:2', why: 'y' })
// A story whose tests red proved, no reviewer of them started.
const proven = (name) => {
  const w = world(name, { ...fast, at: 'proven' })
  w.answers({ 'junit.xml': junit([['ac1_works', null]]), 'test.exit': '0' })
  return w
}
const pushed = (w) => fs.existsSync(path.join(w.fake, 'pr-branch'))
const passed = (w, step) => {
  const done = w.loop(step)
  assert.equal(done.status, 0, done.out + done.err)
  return done.out
}
const answered = (w, id, sha) => {
  const done = w.loop('review', 'answer', id, '--fixed', sha)
  assert.equal(done.status, 0, done.out + done.err)
  return nextIn(done.out)
}

test('AC159j: once red is proved the code is written while the tests reviewer reads, and is sent only once it has read', async () => {
  const w = proven('ac159j-beside')
  const due = nextOf(w)
  assert.equal(due.step, 'review-tests', due.why)
  assert.match(due.why, /code/, 'it says the code is written meanwhile')
  const hold = path.join(w.fake, 'hold-tests')
  fs.writeFileSync(hold, '')
  const reading = begun(w, 'review', 'run')
  await reading.until(() => started(w).includes('tests'), 'the tests reviewer started')
  assert.equal(nextOf(w).step, 'build')
  w.commit(CODE, 'feat(new): the thing')
  assert.equal(nextOf(w).step, 'gate')
  passed(w, 'gate')
  const waited = passed(w, 'send')
  assert.match(waited, /tests reviewer/)
  assert.ok(!pushed(w), 'nothing is sent while it reads')
  assert.deepEqual(started(w), ['tests'], 'and no reviewer of the change starts')
  fs.rmSync(hold)
  assert.equal((await reading.ended).status, 0)
  passed(w, 'send')
  assert.ok(pushed(w))
  assert.deepEqual(started(w).filter((k) => k === 'tests'), ['tests'], 'its read stands for the tests it was given')
})

test('AC159j: a finding of the tests reviewer is answered before the change is gated and sent, a rejected critical or high one stopping for the person', () => {
  for (const severity of ['medium', 'low']) {
    const v = proven(`ac159j-${severity}-open`)
    v.commit(CODE, 'feat(new): the thing')
    passed(v, 'gate')
    assert.equal(nextIn(reviewBy(v, v.records, 'tests', 't1', [finding(severity)])).step, 'fix', severity)
    assert.notEqual(v.loop('send').status, 0, `${severity}: open`)
    assert.ok(!pushed(v), severity)
  }
  const w = proven('ac159j-answered')
  w.commit(CODE, 'feat(new): the thing')
  const open = nextIn(reviewBy(w, w.records, 'tests', 't1', [finding('high')]))
  assert.equal(open.step, 'fix', open.why)
  assert.match(open.why, /R1/)
  assert.notEqual(w.loop('send').status, 0)
  const stopped = stepNext(w, 0, 'review', 'answer', 'R1', '--reject', 'it is proven')
  assert.equal(stopped.step, 'stop', stopped.why)
  assert.match(stopped.why, /R1/)
  assert.notEqual(w.loop('send').status, 0)
  assert.ok(!pushed(w))
})

test('AC159j: a test changed for a high finding once code has begun is proved red again on the tree red was proved on, holding none of the code', () => {
  const w = proven('ac159j-again')
  w.commit(CODE, 'feat(new): the thing')
  reviewBy(w, w.records, 'tests', 't1', [finding('high')])
  const fix = w.commit(TEST(3), 'test(kernel): the right number')
  const owed = answered(w, 'R1', fix)
  assert.equal(owed.step, 'red', owed.why)
  assert.ok(owed.why.includes(fix.slice(0, 12)), owed.why)
  assert.equal(w.loop('gate').status, 1, 'the gate refuses it until then')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  passed(w, 'red')
  const ran = fs.readFileSync(path.join(w.fake, 'tested'), 'utf8')
  assert.match(ran, /assert_eq!\(1, 3\)/, 'the test as the fix has it')
  assert.doesNotMatch(ran, /pinax-new/, 'and none of the code')
  assert.match(ran, /source crates\/pinax-kernel/)
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD']), fix, 'the checkout is left where it was')
  w.answers({ 'junit.xml': junit([['ac1_works', null]]), 'test.exit': '0' })
  assert.equal(nextOf(w).step, 'gate')
  passed(w, 'gate')
})

test('AC159j: a corrected test that passes on that tree is not red, and is owed its proof still', () => {
  const w = proven('ac159j-passes')
  w.commit(CODE, 'feat(new): the thing')
  reviewBy(w, w.records, 'tests', 't1', [finding('critical')])
  const fix = w.commit(TEST(1), 'test(kernel): one is one')
  answered(w, 'R1', fix)
  const owed = stepNext(w, 1, 'red')
  assert.equal(owed.step, 'red', owed.why)
  assert.ok(owed.why.includes(fix.slice(0, 12)), owed.why)
})

test('AC159j: a test corrected for a medium finding once code has begun keeps the proof there is, listed for the reviewers', () => {
  const w = proven('ac159j-medium')
  w.commit(CODE, 'feat(new): the thing')
  reviewBy(w, w.records, 'tests', 't1', [finding('medium')])
  assert.equal(answered(w, 'R1', w.commit(TEST(3), 'test(kernel): the right number')).step, 'gate')
  assert.match(passed(w, 'gate'), /changed since the red commit: tests\/tests\/a\.rs/)
})

test('AC159j: a high finding is answered by the commit that corrects its test, which alone is proved red again', () => {
  const w = proven('ac159j-named')
  // A test written with the code, and one corrected by the builder's own eye: neither is what the finding asks.
  w.commit({ ...CODE, 'crates/pinax-new/tests/api.rs': '#[test]\nfn other() {}\n' }, 'feat(new): the thing')
  reviewBy(w, w.records, 'tests', 't1', [finding('high')])
  w.commit({ 'crates/pinax-new/tests/api.rs': '#[test]\nfn another() {}\n' }, 'test(new): another')
  const code = w.commit({ 'crates/pinax-new/src/more.rs': 'pub fn more() {}\n' }, 'feat(new): more')
  const refused = w.loop('review', 'answer', 'R1', '--fixed', code)
  assert.notEqual(refused.status, 0)
  assert.match(refused.out + refused.err, /changes no test/)
  const owed = answered(w, 'R1', w.commit(TEST(3), 'test(kernel): the right number'))
  assert.equal(owed.step, 'red', owed.why)
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  fs.rmSync(path.join(w.fake, 'calls'), { force: true })
  assert.equal(stepNext(w, 0, 'red').step, 'gate')
  assert.doesNotMatch(fs.readFileSync(path.join(w.fake, 'calls'), 'utf8'), /pinax-new/)
})

test('AC159j: a correction that takes away the test of a criterion red proved is not red', () => {
  const w = proven('ac159j-gone')
  w.commit(CODE, 'feat(new): the thing')
  reviewBy(w, w.records, 'tests', 't1', [finding('high')])
  answered(w, 'R1', w.commit({ 'tests/tests/a.rs': '#[test]\nfn other() { assert_eq!(1, 3) }\n' }, 'test(kernel): another'))
  w.answers({ 'junit.xml': RED.replaceAll('ac1_works', 'other'), 'test.exit': '100' })
  const done = w.loop('red')
  assert.equal(done.status, 1, done.out)
  assert.match(done.out, /AC1/)
})
