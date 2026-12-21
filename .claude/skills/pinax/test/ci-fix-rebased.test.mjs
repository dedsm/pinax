// The build loop's offline tests of a red CI run's fix rebased onto a base that moved:
// `scripts/dev test .claude/skills/pinax/test/ci-fix-rebased.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { test } from 'node:test'
import { world, pushStory, briefOf, nextOf, reviewBy } from './harness.mjs'
import { fast, runOf, headOf, ciOf, commitWith, FIXED } from './harness-ci.mjs'

test("a fix after a red run, rebased and pushed by hand, is followed where the base holds its patches", () => {
  const w = world('red-fix-by-hand', { ...fast, at: 'pushed' })
  const red = headOf(w)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  commitWith(w, FIXED, 'fix(new): CI is green again', 'Story: ST01\nFixes-story: ST01')
  assert.equal(w.loop('gate').status, 0)
  w.loop('review', 'brief', 'fix')
  w.reviewer('f1', briefOf(w.records, 'fix'), [])
  assert.equal(w.loop('review', 'record', 'fix', 'f1').status, 0)
  reviewBy(w, w.records, 'audit', 'au2')
  assert.equal(w.loop('ready').status, 0)
  // Another lane lands first; the fix is rebased onto it and pushed by hand.
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  const landedAt = headOf(w)
  let next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  w.answers({ 'runs.json': runOf(9, 'success') })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.equal(ciOf(w).head, landedAt, 'the commit that landed, not the red head')
  assert.deepEqual(ciOf(w).red, [red])
  next = nextOf(w)
  assert.equal(next.step, 'report', next.why)
})

test("a fix after a red run rebased onto a base another lane moved is its own commits alone: in its size, in the fix reviewer's range, and its review stands through a second rebase", () => {
  const w = world('red-fix-rebased', { ...fast, at: 'pushed' })
  const red = headOf(w)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  commitWith(w, FIXED, 'fix(new): CI is green again', 'Story: ST01\nFixes-story: ST01')
  const lane = 'crates/pinax-kernel/src/lane.rs'
  w.land({ [lane]: Array.from({ length: 40 }, (_, i) => `pub fn lane${i}() {}\n`).join('') }, 'feat(kernel): another lane')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, 0, gate.out + gate.err)
  const size = JSON.parse(gate.out).size
  assert.ok(size.code < 40, `the other lane's 40 lines are not the story's: ${JSON.stringify(size)}`)
  assert.equal(nextOf(w).step, 'review-fix')
  assert.equal(w.loop('review', 'brief', 'fix').status, 0)
  const brief = fs.readFileSync(briefOf(w.records, 'fix'), 'utf8')
  assert.ok(brief.includes(`origin/main`) || brief.includes(`..${headOf(w)}`), 'a range ending at HEAD')
  assert.ok(!brief.includes(lane), `the other lane's file is not in the fix's range`)
  assert.ok(!brief.includes(`${red}..`), 'the range begins past the other lane, not at the red head')
  w.reviewer('f1', briefOf(w.records, 'fix'), [])
  assert.equal(w.loop('review', 'record', 'fix', 'f1').status, 0)
  reviewBy(w, w.records, 'audit', 'au2')
  assert.equal(nextOf(w).step, 'push')
  // A second lane lands; the fix is rebased again: its review stands, by the fix's own patch.
  w.land({ 'crates/pinax-kernel/src/lane2.rs': 'pub fn lane2() {}\n' }, 'feat(kernel): a second lane')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  assert.equal(w.loop('gate').status, 0)
  const next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
})
