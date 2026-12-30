// The build loop's offline tests of a story's pull request (D-026): push squashes it and opens it, ci follows its checks,
// land merges it. `scripts/dev test .claude/skills/pinax/test/land.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's; its gh's pull request lives on the world's remote.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, landStory, reviewBy, nextOf, specDir, reportOf, tallied } from './harness.mjs'
import { nextIn, stepNext } from './harness-next.mjs'
import { fast, remoteRev } from './harness-ci.mjs'

// The story's own last commit, which push squashed into HEAD (D-030), as its record names it.
const builtOf = (w) => JSON.parse(fs.readFileSync(path.join(w.records, 'push.json'), 'utf8')).built
const ghCalls = (w) => fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8')

test('land refuses before the checks passed, and a branch behind the base is rebased by GitHub, its checks followed again, then merged', () => {
  const w = world('land-behind', { ...fast, at: 'pushed' })
  const tip = builtOf(w)
  const refused = w.loop('land')
  assert.equal(refused.status, 2, refused.out + refused.err)
  assert.match(refused.err, /have not passed .*run ci/)
  assert.equal(w.loop('ci').status, 0)
  // Another story merges first: this pull request is behind main.
  w.land({ 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): another lane')
  const lane = remoteRev(w, 'main')
  const first = w.loop('land')
  assert.equal(first.status, 0, first.out + first.err)
  assert.match(first.out, /was behind origin\/main: GitHub rebased it, its head now [0-9a-f]{12}: its checks are followed/)
  assert.match(ghCalls(w), /^pr update-branch 5 --rebase$/m)
  assert.doesNotMatch(ghCalls(w), /^pr merge /m, 'the loop itself merges nothing that is behind the base')
  assert.equal(remoteRev(w, 'main'), lane, 'nothing merged while behind')
  const rebased = remoteRev(w, 'refs/heads/story/ST01')
  assert.equal(remoteRev(w, `${rebased}^`), lane)
  let next = nextIn(first.out)
  assert.equal(next.step, 'ci', next.why)
  next = stepNext(w, 0, 'ci')
  assert.equal(JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8')).checked, rebased, "the rebased head's checks")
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
  const w = world('land-conflict', { ...fast, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  w.land({ 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): another lane')
  w.answers({ 'pr-update.exit': '1' })
  const land = w.loop('land')
  assert.equal(land.status, 1, land.out + land.err)
  assert.match(land.out, /GitHub could not rebase it .*git rebase origin\/main\), gate again, and send/)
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
  const id = nextIn(reviewBy(w, specDir(w), 'spec', 'sp1')).story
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
  assert.equal(nextIn(report.out).step, 'done')
})

test('ac254a: a change to the specs alone is merged as Merge #n: its number, and its title without its type, with no scope to take out and a colon of its own kept', () => {
  const w = world('ac254a-spec', fast)
  w.answers({ 'pr-number': '270' })
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs: a clearer line: it says why', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  assert.equal(w.loop('push').status, 0)
  landStory(w)
  const said = (rev, format) => w.sh(['git', 'log', '-1', `--format=${format}`, rev], w.remote)
  assert.match(said('main', '%B'), /^Merge #270: a clearer line: it says why\n\nA change to the specs alone \(spec-[0-9a-f]{12}\)\.\n\nWhat changed, by area:\n\n- [a-z]+: a clearer line: it says why\n*$/)
  assert.equal(said('main^2', '%s'), 'docs: a clearer line: it says why')
  assert.match(ghCalls(w), /^pr create .* --title docs: a clearer line: it says why --body-file/m)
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

test("ci never follows a head pushed to the story's branch by other hands, a fix pushed there with no gate among them", () => {
  const w = world('ci-foreign-head', { ...fast, at: 'pushed' })
  const pushedAt = remoteRev(w, 'refs/heads/story/ST01')
  const other = path.join(path.dirname(w.work), 'other-head')
  w.sh(['git', 'clone', '-q', '-b', 'story/ST01', w.remote, other], path.dirname(w.work))
  fs.writeFileSync(path.join(other, 'crates/pinax-new/src/lib.rs'), 'pub fn new() -> u8 {\n    1\n}\n')
  w.sh(['git', 'commit', '-q', '-am', 'fix(new): pushed by hand, never gated'], other)
  w.sh(['git', 'push', '-q', 'origin', 'story/ST01'], other)
  const ci = w.loop('ci')
  assert.equal(ci.status, 2, ci.out + ci.err)
  assert.match(ci.err, /story\/ST01 holds [0-9a-f]{12}, which is neither the commit push made .* nor GitHub's rebase of it/)
  const pushed = JSON.parse(fs.readFileSync(path.join(w.records, 'push.json'), 'utf8'))
  assert.equal(pushed.pr_head, pushedAt, 'the push record keeps the head the loop pushed')
  assert.equal(w.loop('land').status, 2, 'and land merges nothing')
})

test("a merged story's own commits stay in the clone under refs/pinax/landed, and its report reads them from its land record once they are gone", () => {
  const w = world('land-kept', { ...fast, at: 'pushed', code: { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'scripts/check.d/more': '#!/bin/sh\n' } })
  const tip = builtOf(w)
  landStory(w)
  assert.equal(w.sh(['git', 'rev-parse', 'refs/pinax/landed/ST01']), tip)
  // Another clone, or a gc after the ref was dropped: the commits are no longer here to read.
  w.sh(['git', 'update-ref', '-d', 'refs/pinax/landed/ST01'])
  w.sh(['git', 'update-ref', '-d', 'ORIG_HEAD'])
  w.sh(['git', 'reflog', 'expire', '--expire=now', '--all'])
  w.sh(['git', 'gc', '-q', '--prune=now'])
  assert.throws(() => w.sh(['git', 'cat-file', '-e', `${tip}^{commit}`]), 'the commits are gone')
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(r.pull_request.commits.length, 2)
  assert.equal(r.forecast.risk.actual.level, 'medium', "the risk counted from the paths the land record keeps (a dev command's)")
})
