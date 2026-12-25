// The build loop's offline tests of an answer's fix through a rebase: `scripts/dev test
// .claude/skills/pinax/test/review-fixes.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { world, reviewBy, briefText } from './harness.mjs'
import { gateNext } from './harness-next.mjs'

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
  const said = gateNext(w)
  assert.deepEqual(said.kinds, ['closing'], said.why)
  assert.match(w.loop('next').out, new RegExp(`R1 .*${moved.slice(0, 12)}`), 'next names the fix by the commit that holds it now')
  reviewBy(w, w.records, 'closing', 'c1')
  const text = briefText(w.records, 'closing')
  assert.ok(text.includes(`fixed in ${moved}`), 'the brief names the fix by the commit that holds it now')
  assert.ok(!text.includes(`fixed in ${fix}`), 'never by the commit the rebase left behind')
  assert.equal(gateNext(w).step, 'push')

  // The fix dropped and done another way: R1's answer names a commit the branch holds neither by hash nor by patch.
  w.sh(['git', 'reset', '-q', '--hard', 'HEAD~1'])
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    2\n}\n' }, 'fix(new): the bug, another way')
  const stale = gateNext(w)
  assert.equal(stale.step, 'fix', stale.why)
  assert.match(stale.why, /R1/)
  assert.match(stale.why, /stale/)
  const ready = w.loop('ready')
  assert.equal(ready.status, 1, ready.out + ready.err)
  assert.match(ready.out, /R1/)
  // Ready itself refuses an answer whose fix vanished, whatever the state says (D-030).
  assert.match(ready.out, /R1's fix [0-9a-f]{12} is no longer on the branch/)
})
