// The build loop's offline tests of the re-reads a round of fixes owes, each made once:
// `scripts/dev test .claude/skills/pinax/test/review-fixes-once.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { EPIC, world, RED, reviewBy, nextOf, specDir, declaring, builtToGate } from './harness.mjs'

test('a fixed critical or high finding owes one spec re-read: a round of lower fixes after it calls no other', () => {
  const w = world('spec-reread-once')
  const specFix = (text, subject) => {
    w.write('docs/design/epics/ep01-a.md', `${EPIC}\n${text}\n`)
    w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
    w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.'])
    return w.sh(['git', 'rev-parse', 'HEAD'])
  }
  specFix('A clearer line.', 'docs(epics): a clearer line')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1', [{ severity: 'high', title: 'a gap', where: 'docs/design/epics/ep01-a.md:1', why: 'y' }])
  const severe = specFix('A clearer line, the gap closed.', 'docs(epics): the gap closed')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', severe).status, 0)
  assert.equal(w.loop('gate').status, 0)
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /critical or high finding was fixed/)
  reviewBy(w, specDir(w), 'spec', 'sp2', [{ severity: 'low', title: 'a word', where: 'docs/design/epics/ep01-a.md:1', why: 'y' }])
  const low = specFix('A clearer line, the gap closed, the word right.', 'docs(epics): the word')
  assert.equal(w.loop('review', 'answer', 'R2', '--fixed', low).status, 0)
  assert.equal(w.loop('gate').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', `the re-read was made after the high finding's fix: ${next.why}`)
})

test("the reviewer of the fixes reads them once: a commit after its review that fixes no finding calls it not again", () => {
  const w = world('fix-read-once', { at: 'gated' })
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  assert.equal(nextOf(w).step, 'review-fix')
  reviewBy(w, w.records, 'fix', 'f1')
  reviewBy(w, w.records, 'audit', 'au1')
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    2\n}\n' }, 'refactor(new): a tidier value')
  assert.equal(w.loop('gate').status, 0)
  // Not the reviewer of the fixes again: the audit, which reads the trail since its last read (D-030).
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /the audit read the trail up to/)
  reviewBy(w, w.records, 'audit', 'au2')
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
})

test('a fix reverted back to a tree reviewed before is reviewed there once, and the reviewer of the fixes is not asked again', () => {
  const w = world('revert-to-reviewed', { story: { ...declaring('high: it changes the gate'), contexts: ['Gate'] } })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  reviewBy(w, w.records, 'tests', 't1')
  const done = EPIC.replace('**Risk**: low: it adds one function and publishes nothing', '**Risk**: high: it changes the gate').replace('**Status**: open', '**Status**: done')
  w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', 'docs/design/epics/ep01-a.md': done }, 'feat(gate): the thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'low', title: 'a nit', where: 'x:1', why: 'y' }])
  reviewBy(w, w.records, 'security', 's1')
  const fix = w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() { }\n' }, 'fix(gate): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'fix', 'f1')
  // The fix taken back: the tree the general reviewer read, at a new commit.
  w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n' }, 'revert(gate): the nit was right')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(nextOf(w).step, 'review-fix', 'at high risk the reviewer of the fixes reads the revert')
  reviewBy(w, w.records, 'fix', 'f2')
  const next = nextOf(w)
  assert.notEqual(next.step, 'review-fix', `read once: ${next.why}`)
})
