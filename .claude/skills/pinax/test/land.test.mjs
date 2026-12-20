// The build loop's offline tests of a story's pull request (D-026): push squashes it and opens it, ci follows its checks,
// land merges it. `scripts/dev test .claude/skills/pinax/test/land.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's; its gh's pull request lives on the world's remote.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, pushStory, landStory, reviewBy, nextOf, specDir, reportOf, tallied } from './harness.mjs'

const fast = { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) }
const remoteRev = (w, rev) => w.sh(['git', 'rev-parse', rev], w.remote)
const ghCalls = (w) => fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8')

test('push refuses a HEAD the base has moved past, sending the build to rebase and gate; then it squashes onto the new tip', () => {
  const w = world('push-moved', fast)
  pushStory(w, { push: false })
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  const refused = w.loop('push')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out, /origin\/main has moved past where HEAD left it .*git rebase origin\/main\), gate again, then ready and push/)
  assert.throws(() => remoteRev(w, 'refs/heads/story/ST01'), 'nothing pushed')
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  assert.equal(nextOf(w).step, 'gate')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('ready').status, 0)
  assert.equal(w.loop('push').status, 0)
  assert.equal(remoteRev(w, 'refs/heads/story/ST01^'), remoteRev(w, 'main'), "squashed onto the base's new tip")
})

test("a later push replaces the story's branch only with a lease on the head the loop last knew", () => {
  const w = world('push-lease', fast)
  pushStory(w)
  const first = remoteRev(w, 'refs/heads/story/ST01')
  // Pushed again from the same HEAD: the same squashed commit, nothing sent.
  const again = w.loop('push')
  assert.equal(again.status, 0, again.out + again.err)
  assert.equal(remoteRev(w, 'refs/heads/story/ST01'), first, 'the same HEAD on the same base squashes to the same commit')
  // Someone else moves the branch: the lease refuses to replace what the loop never saw.
  const other = path.join(path.dirname(w.work), 'other-lease')
  w.sh(['git', 'clone', '-q', '-b', 'story/ST01', w.remote, other], path.dirname(w.work))
  w.sh(['git', 'commit', '-q', '--allow-empty', '-m', 'chore: not the loop'], other)
  w.sh(['git', 'push', '-q', 'origin', 'story/ST01'], other)
  const moved = remoteRev(w, 'refs/heads/story/ST01')
  w.sh(['git', 'commit', '-q', '--amend', '--no-edit', '--date=2026-12-20T01:00:00Z'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g2')
  assert.equal(w.loop('ready').status, 0)
  const refused = w.loop('push')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out, /to story\/ST01 was refused/)
  assert.equal(remoteRev(w, 'refs/heads/story/ST01'), moved, 'the branch is left as it was')
  assert.equal(remoteRev(w, 'main'), w.sh(['git', 'rev-parse', 'origin/main']), 'main untouched')
})

test('land refuses before the checks passed, and a branch behind the base is rebased by GitHub, its checks followed again, then merged', () => {
  const w = world('land-behind', fast)
  pushStory(w)
  const tip = w.sh(['git', 'rev-parse', 'HEAD'])
  const refused = w.loop('land')
  assert.equal(refused.status, 2, refused.out + refused.err)
  assert.match(refused.err, /have not passed .*run ci/)
  assert.equal(w.loop('ci').status, 0)
  // Another story merges first: this pull request is behind main.
  w.land({ 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): another lane')
  const lane = remoteRev(w, 'main')
  const first = w.loop('land')
  assert.equal(first.status, 0, first.out + first.err)
  assert.match(first.out, /was behind origin\/main: GitHub rebased it, its head now [0-9a-f]{12}: run ci, then land again/)
  assert.match(ghCalls(w), /^pr update-branch 5 --rebase$/m)
  assert.doesNotMatch(ghCalls(w), /^pr merge /m, 'the loop itself merges nothing that is behind the base')
  assert.equal(remoteRev(w, 'main'), lane, 'nothing merged while behind')
  const rebased = remoteRev(w, 'refs/heads/story/ST01')
  assert.equal(remoteRev(w, `${rebased}^`), lane)
  let next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  assert.equal(w.loop('ci').status, 0)
  assert.equal(JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8')).checked, rebased, "the rebased head's checks")
  next = nextOf(w)
  assert.equal(next.step, 'land', next.why)
  assert.equal(w.loop('land').status, 0)
  const merge = remoteRev(w, 'main')
  assert.deepEqual(remoteRev(w, `${merge}^@`).split('\n'), [lane, rebased])
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD']), merge)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(r.pull_request.squash, rebased, 'the squashed commit that merged')
  assert.equal(r.pull_request.head, tip)
  assert.equal(r.pull_request.commits.length, 2)
})

test('a pull request GitHub cannot rebase (a conflict) is sent back to rebase here, gate and push again', () => {
  const w = world('land-conflict', fast)
  pushStory(w)
  assert.equal(w.loop('ci').status, 0)
  w.land({ 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): another lane')
  w.answers({ 'pr-update.exit': '1' })
  const land = w.loop('land')
  assert.equal(land.status, 1, land.out + land.err)
  assert.match(land.out, /GitHub could not rebase it .*git rebase origin\/main\), gate again, then ready and push/)
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  assert.equal(nextOf(w).step, 'gate')
})

test('a change to the specs alone goes through its own pull request, with no Story: trailer, and lands', () => {
  const w = world('land-spec', fast)
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  const id = nextOf(w).story
  assert.equal(w.loop('ready').status, 0)
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  const squash = remoteRev(w, `refs/heads/story/${id}`)
  assert.doesNotMatch(w.sh(['git', 'log', '-1', '--format=%B', squash], w.remote), /Story:/)
  assert.match(fs.readFileSync(path.join(w.fake, 'pr-body'), 'utf8'), /A change to the specs alone/)
  landStory(w)
  const next = nextOf(w)
  assert.equal(next.story, id, next.why)
  assert.equal(next.step, 'report', next.why)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /^specs spec-[0-9a-f]{12} landed/m)
  assert.equal(nextOf(w).step, 'done')
})

test('the tally reads a report from before pull requests beside one that names its pull request', () => {
  const w = world('land-tally')
  const at = (h) => `2026-12-20T0${h}:00:00Z`
  const past = reportOf('ST90', { at: at(1), start: at(1), end: at(1) })
  const merged = { ...reportOf('ST91', { at: at(2), start: at(2), end: at(2) }), pull_request: { number: 5, url: 'https://github.test/o/r/pull/5', branch: 'story/ST91', head: 'a'.repeat(40), squash: 'b'.repeat(40), merge: 'c'.repeat(40), commits: [{ sha: 'a'.repeat(40), subject: 'feat(x): y' }] } }
  w.report('ST90', past)
  w.report('ST91', merged)
  const { out } = tallied(w)
  assert.equal(out.landed, 2, 'both counted as landed builds')
  assert.deepEqual(out.passed_over, [], 'neither passed over')
})
