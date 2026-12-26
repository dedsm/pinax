// The build loop's offline tests of a story's pull request when `main` moves under it: GitHub's rebase answered late,
// waited for or followed on a later land, a head another hand pushed refused, and push replacing GitHub's own rebase.
// `scripts/dev test .claude/skills/pinax/test/moved-land.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world, pushStory, nextOf } from './harness.mjs'
import { nextIn } from './harness-next.mjs'
import { LANE, byOtherHands, ciOf, fast, otherCode, pushedOf, rebaseHere, remoteRev } from './harness-ci.mjs'

// The ci step's bounds, and how long land waits for GitHub to show the head its rebase made: two looks, a second apart.
const late = { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1, update: 1 }) }
const ghCalls = (w) => fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8')

test('ac110a: land waits for the head GitHub reports to change, records it as the pushed one, follows its CI, and the build lands with no rebase here', () => {
  const w = world('ac110a-late', { ...late, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  const lane = remoteRev(w, 'main')
  // GitHub takes the update, and shows its new head only at the second look.
  w.answers({ 'pr-update-late': '2' })
  const first = w.loop('land')
  assert.equal(first.status, 0, first.out + first.err)
  assert.match(first.out, /GitHub rebased it, its head now [0-9a-f]{12}: its checks are followed/)
  assert.doesNotMatch(first.out, /git rebase/, 'nothing sends the builder to rebase')
  const rebased = remoteRev(w, 'refs/heads/story/ST01')
  assert.equal(remoteRev(w, `${rebased}^`), lane, "GitHub's rebase, on the moved main")
  assert.equal(pushedOf(w).pr_head, rebased, 'the new head recorded as the pushed one')
  assert.equal(nextOf(w).step, 'ci')
  assert.equal(w.loop('ci').status, 0)
  assert.equal(ciOf(w).checked, rebased, "the rebased head's checks followed")
  const land = w.loop('land')
  assert.equal(land.status, 0, land.out + land.err)
  assert.deepEqual(remoteRev(w, `${remoteRev(w, 'main')}^@`).split('\n'), [lane, rebased])
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
})

test('ac110a: land that gives up on GitHub showing its rebase says why, sends no one to rebase, and lands once GitHub shows it', () => {
  const w = world('ac110a-gave-up', { ...late, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  w.answers({ 'pr-update-late': '99' })
  const gave = w.loop('land')
  assert.equal(gave.status, 1, gave.out + gave.err)
  assert.match(gave.out, /no new head within 1 s/, 'why it gave up')
  assert.match(gave.out, /send follows the head once GitHub shows it/)
  assert.doesNotMatch(gave.out, /git rebase|gate again/, 'nothing sends the builder to rebase')
  assert.equal(nextIn(gave.out).step, 'land')
  // A head someone else pushed meanwhile is never taken for GitHub's rebase.
  const pushedAt = pushedOf(w).pr_head
  byOtherHands(w, 'other-late', otherCode(1))
  const foreign = w.loop('land')
  assert.equal(foreign.status, 2, foreign.out + foreign.err)
  assert.match(foreign.err, /neither the commit push made .* nor GitHub's rebase of it/)
  assert.equal(pushedOf(w).pr_head, pushedAt, 'the pushed head stays the one the loop pushed')
  // GitHub shows its rebase now: land follows it, asking GitHub for no second update.
  w.answers({ 'pr-update-late': '1' })
  const again = w.loop('land')
  assert.equal(again.status, 0, again.out + again.err)
  assert.match(again.out, /its head now [0-9a-f]{12}: its checks are followed/)
  const rebased = remoteRev(w, 'refs/heads/story/ST01')
  assert.equal(pushedOf(w).pr_head, rebased)
  assert.equal(ghCalls(w).match(/^pr update-branch /gm).length, 1)
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('land').status, 0)
  assert.equal(remoteRev(w, `${remoteRev(w, 'main')}^2`), rebased)
})

test("ac110b: push replaces the head GitHub's own rebase made, and still refuses a head anyone else pushed", () => {
  const w = world('ac110b-lease', { ...fast, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  // GitHub rebases the branch, and the loop never hears of it.
  w.sh(['gh', 'pr', 'update-branch', '5', '--rebase'])
  const github = remoteRev(w, 'refs/heads/story/ST01')
  assert.notEqual(github, pushedOf(w).pr_head)
  rebaseHere(w)
  assert.equal(w.loop('gate').status, 0)
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  const head = w.sh(['git', 'rev-parse', 'HEAD'])
  assert.equal(remoteRev(w, 'refs/heads/story/ST01'), head, "GitHub's rebase replaced")
  assert.equal(pushedOf(w).pr_head, head)
  // Anyone else's head on the branch is never replaced: the squash amended by hand on the moved main (one commit, its
  // message the squash's, its patch another), and a commit stacked on the pushed head.
  for (const [name, amend, value] of [['other-amended', true, 1], ['other-stacked', false, 2]]) {
    const theirs = byOtherHands(w, name, otherCode(value), { amend })
    if (amend) assert.equal(remoteRev(w, `${theirs}^`), remoteRev(w, 'main'), 'one commit on the moved main')
    const refused = w.loop('push')
    assert.equal(refused.status, 1, refused.out + refused.err)
    assert.match(refused.out, /was refused/)
    assert.equal(remoteRev(w, 'refs/heads/story/ST01'), theirs, `the other's head stays (${name})`)
  }
})

test("ac110a: a head another hand pushed while GitHub's rebase was awaited is refused, never followed or signed", () => {
  const w = world('ac110a-foreign', { ...late, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  // Another hand's commit (the squash amended, another patch) is what the branch shows after the update.
  const pushedAt = pushedOf(w).pr_head
  const theirs = byOtherHands(w, 'other-update', otherCode(3), { amend: true })
  w.sh(['git', 'push', '-q', '-f', 'origin', `${pushedAt}:refs/heads/story/ST01`], w.work)
  w.answers({ 'pr-update-head': theirs })
  const land = w.loop('land')
  assert.equal(land.status, 2, land.out + land.err)
  assert.match(land.err, /neither the commit push made .* nor GitHub's rebase of it/)
  assert.equal(pushedOf(w).pr_head, pushedAt, 'the pushed head stays the one the loop pushed')
  assert.equal(remoteRev(w, 'refs/heads/story/ST01'), theirs, 'nothing signed or sent in its place')
})
