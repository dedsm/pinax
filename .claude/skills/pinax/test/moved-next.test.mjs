// The build loop's offline tests of what next names around a push: a base that moved before it, the commit a story landed
// at, and a tests commit made after red's last proof: `scripts/dev test .claude/skills/pinax/test/moved-next.test.mjs`,
// and every file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { EPIC, RED, nextOf, reviewBy, world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { LANE, fast, pushedOf, rebaseHere, remoteRev } from './harness-ci.mjs'

test('AC150d: after a push refused because main moved, next names the rebase and the gate, not the push', () => {
  const w = world('ac150d-moved', { at: 'ready' })
  w.land(LANE, 'feat(kernel): another lane')
  assert.equal(w.loop('push').status, 1, 'main moved')
  const next = nextOf(w)
  assert.equal(next.step, 'rebase', next.why)
  assert.equal(next.run, 'git rebase origin/main')
  assert.match(next.why, /gate/)
  rebaseHere(w)
  assert.equal(nextOf(w).step, 'gate')
  assert.equal(gateNext(w).step, 'push')
})

test('AC150j: the commit next says a story landed at is on main, when GitHub rebased the pull request after the push', () => {
  const w = world('ac150j-landed', { ...fast, at: 'pushed' })
  const before = pushedOf(w).pr_head
  assert.equal(w.loop('ci').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  assert.equal(w.loop('land').status, 0, 'rebased by GitHub')
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('land').status, 0)
  const landed = remoteRev(w, 'main^2')
  assert.notEqual(landed, before)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const next = nextOf(w, '--story', 'ST01')
  assert.ok(next.why.includes(`landed at ${landed.slice(0, 12)}`), next.why)
  assert.ok(!next.why.includes(before.slice(0, 12)), next.why)
})

test("AC150i: a tests commit made after red's last proof and before the first code commit is owed its red when code is committed over it", () => {
  const w = world('ac150i-owed', { at: 'tested' })
  const second = w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 3) }\n' }, 'test(kernel): the right number')
  const third = w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 4) }\n' }, 'test(kernel): the number again')
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  const next = nextOf(w)
  assert.equal(next.step, 'red', next.why)
  assert.ok(next.why.includes(third.slice(0, 12)) && !next.why.includes(second.slice(0, 12)), `the last of them: ${next.why}`)
  const refused = w.loop('gate')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.ok((refused.out + refused.err).includes(third.slice(0, 12)))
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  // A test changed after the first code commit stays as it was: listed for the reviewers, owed no red.
  w.commit({ 'tests/tests/b.rs': '#[test]\nfn more() {}\n' }, 'test(new): a case')
  assert.notEqual(nextOf(w).step, 'red')
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.match(gate.out, /changed since the red commit: tests\/tests\/b\.rs/)
})
