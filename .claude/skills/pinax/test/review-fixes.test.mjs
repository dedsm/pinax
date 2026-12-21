// The build loop's offline tests of review-fixes: `scripts/dev test .claude/skills/pinax/test/review-fixes.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { EPIC, world, RED, briefOf, reviewBy, nextOf, declaring, builtToGate, briefText } from './harness.mjs'

const doneEpic = (epic = EPIC) => epic.replace('**Status**: open', '**Status**: done')

test('a review first due after the fixes never stands in for the reviewer of the fixes', () => {
  // A fix raises the risk to high: the security reviewer, first due then, reads HEAD, and the reviewer of the fixes is
  // still called.
  const w = world('fix-not-stood-in', { at: 'gated' })
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  const fix = w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n' }, 'fix(gate): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)
  reviewBy(w, w.records, 'security', 's1')
  next = nextOf(w)
  assert.equal(next.step, 'review-fix', next.why)
  assert.equal(w.loop('ready').status, 1, 'not ready before the reviewer of the fixes')
  assert.equal(w.loop('review', 'brief', 'fix').status, 0)
  const said = briefText(w.records, 'fix')
  assert.match(said, /^diff --git a\/crates\/pinax-gate\/src\/lib\.rs/m, "the fix's diff")
  assert.doesNotMatch(said, /^diff --git a\/tests\/tests\/a\.rs/m, 'nothing before the review it fixes')
  w.reviewer('f1', briefOf(w.records, 'fix'), [])
  assert.equal(w.loop('review', 'record', 'fix', 'f1').status, 0)
  reviewBy(w, w.records, 'audit', 'au1')
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)

  // A high finding fixed in a fix that touches the docs: the docs reviewer, first due then, reads HEAD and finds
  // nothing, and the reviewer of the fixes is still called.
  const d = world('fix-not-stood-in-docs')
  builtToGate(d)
  reviewBy(d, d.records, 'general', 'g1', [{ severity: 'high', title: 'a fault', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  const fixed = d.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n', 'docs/guide.md': '# Guide\n' }, 'fix(new): the fault')
  assert.equal(d.loop('review', 'answer', 'R1', '--fixed', fixed).status, 0)
  assert.equal(d.loop('gate').status, 0)
  next = nextOf(d)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /docs/)
  reviewBy(d, d.records, 'docs', 'd1')
  next = nextOf(d)
  assert.equal(next.step, 'review-fix', next.why)
})

test("a critical or high finding fixed in any record, the tests reviewer's included, calls the reviewer of the fixes", () => {
  // Below high risk, the fixed high finding is the only ground: the general reviewer's, re-rated low.
  const low = world('fix-high-finding-low')
  builtToGate(low)
  assert.equal(low.loop('review', 'brief', 'general').status, 0)
  low.reviewer('g1', briefOf(low.records, 'general'), [{ severity: 'high', title: 'a bug', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  assert.equal(low.loop('review', 'record', 'general', 'g1').status, 0)
  const fixed = low.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the bug')
  assert.equal(low.loop('review', 'answer', 'R1', '--fixed', fixed).status, 0)
  assert.equal(low.loop('gate').status, 0)
  const due = nextOf(low)
  assert.equal(due.step, 'review-fix', due.why)
  assert.match(due.why, /critical or high/)

  // The tests reviewer's, at the declared high that called it: due on either ground, the declared risk being a floor.
  const w = world('fix-tests-finding', { story: declaring('high: it might touch the commit path') })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(nextOf(w).step, 'review-tests')
  reviewBy(w, w.records, 'tests', 't1', [{ severity: 'high', title: 'a case unproven', where: 'tests/tests/a.rs:2', why: 'y' }])
  const fix = w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n#[test]\nfn more() { assert_eq!(1, 3) }\n' }, 'test(kernel): the case')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': doneEpic() }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  // Re-rated low, held at the declared high (ST80): the security reviewer too, and the tests reviewer's fixed finding
  // still calls the reviewer of the fixes.
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  w.reviewer('g1', briefOf(w.records, 'general'), [])
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 0)
  reviewBy(w, w.records, 'security', 's1')
  const next = nextOf(w)
  // The declared high holds the risk there, so the reviewer of the fixes is due on either ground.
  assert.equal(next.step, 'review-fix', next.why)
  assert.match(next.why, /critical or high|at high risk/)
})

test("after a rebase, next and the briefs name each fix by the commit that holds it now, and an answer the branch no longer holds is refused as stale before ready", () => {
  const w = world('answers-rebased', { at: 'gated' })
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'high', title: 'a bug', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the bug')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  // Another lane lands; the branch is rebased onto it, the fix's patch kept under a new commit.
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  const moved = w.sh(['git', 'rev-parse', 'HEAD'])
  assert.notEqual(moved, fix)
  assert.equal(w.loop('gate').status, 0)
  const said = nextOf(w)
  assert.equal(said.step, 'review-fix', said.why)
  assert.match(w.loop('next').out, new RegExp(`R1 .*${moved.slice(0, 12)}`), 'next names the fix by the commit that holds it now')
  assert.equal(w.loop('review', 'brief', 'fix').status, 0)
  const text = briefText(w.records, 'fix')
  assert.ok(text.includes(`fixed in ${moved}`), 'the brief names the fix by the commit that holds it now')
  assert.ok(!text.includes(`fixed in ${fix}`), 'never by the commit the rebase left behind')
  w.reviewer('f1', briefOf(w.records, 'fix'), [])
  assert.equal(w.loop('review', 'record', 'fix', 'f1').status, 0)
  reviewBy(w, w.records, 'audit', 'au1')
  assert.equal(nextOf(w).step, 'push')

  // The fix dropped and done another way: R1's answer names a commit the branch holds neither by hash nor by patch.
  w.sh(['git', 'reset', '-q', '--hard', 'HEAD~1'])
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    2\n}\n' }, 'fix(new): the bug, another way')
  assert.equal(w.loop('gate').status, 0)
  const stale = nextOf(w)
  assert.equal(stale.step, 'fix', stale.why)
  assert.match(stale.why, /R1/)
  assert.match(stale.why, /stale/)
  const ready = w.loop('ready')
  assert.equal(ready.status, 1, ready.out + ready.err)
  assert.match(ready.out, /R1/)
  // Ready itself refuses an answer whose fix vanished, whatever the state says (D-030).
  assert.match(ready.out, /R1's fix [0-9a-f]{12} is no longer on the branch/)
})
