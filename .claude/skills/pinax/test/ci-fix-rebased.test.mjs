// The build loop's offline tests of a red CI run's fix rebased onto a base that moved:
// `scripts/dev test .claude/skills/pinax/test/ci-fix-rebased.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { test } from 'node:test'
import { world, pushStory, briefText, nextOf, reviewBy } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { fast, runOf, headOf, ciOf, commitWith, FIXED } from './harness-ci.mjs'

test("a fix after a red run, rebased and pushed by hand, is followed where the base holds its patches", () => {
  const w = world('red-fix-by-hand', { ...fast, at: 'pushed' })
  const red = headOf(w)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  commitWith(w, FIXED, 'fix(new): CI is green again', 'Story: ST01\nFixes-story: ST01')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'closing', 'c2')
  assert.equal(w.loop('gate').status, 0)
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

test("a fix after a red run rebased onto a base another lane moved is its own commits alone: in its size, in what the closing reviewer reads, and its review stands through a second rebase", () => {
  const w = world('red-fix-rebased', { ...fast, at: 'pushed' })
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
  assert.deepEqual(nextOf(w).kinds, ['closing'])
  reviewBy(w, w.records, 'closing', 'c2')
  const brief = briefText(w.records, 'closing')
  assert.match(brief, /^\+pub fn new\(\) -> u8 \{$/m, "the fix's diff")
  assert.ok(!brief.includes(lane), "the other lane's file is not in what it reads")
  assert.equal(w.loop('gate').status, 0)
  assert.equal(nextOf(w).step, 'push')
  // A second lane lands; the fix is rebased again: its review stands, by the fix's own patch.
  w.land({ 'crates/pinax-kernel/src/lane2.rs': 'pub fn lane2() {}\n' }, 'feat(kernel): a second lane')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  const next = gateNext(w)
  assert.equal(next.step, 'push', next.why)
})
