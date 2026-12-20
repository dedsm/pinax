// The build loop's offline tests of a red CI run's fix and of a run stacked on another's red push:
// `scripts/dev test .claude/skills/pinax/test/ci-fix.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world, pushStory, briefOf, nextOf, landChange, tallied, reviewBy } from './harness.mjs'

const fast = { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) }
const runOf = (id, conclusion) => [{ databaseId: id, name: 'CI', status: 'completed', conclusion, url: `https://ci/${id}` }]
const jobsOf = (name, conclusion) => ({ jobs: [{ name, status: 'completed', conclusion, steps: [{ name: 'step 1', number: 1, status: 'completed', conclusion }] }] })
const headOf = (w) => w.sh(['git', 'rev-parse', 'HEAD'])
const ciOf = (w) => JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8'))
// A commit of the story's with the trailers given: a fix of its own landed code carries Fixes-story: beside Story:.
const commitWith = (w, files, subject, trailers) => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.', '-m', trailers])
  return headOf(w)
}
const FIXED = { 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }

test("after a red CI run on its pushed head, the story's fix goes through gate, the fix reviewer, ready, push and ci, and the story lands at its newest head", () => {
  const w = world('red-then-fix', fast)
  pushStory(w)
  const red = headOf(w)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  let next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, new RegExp(`CI failed at ${red.slice(0, 12)}`))
  for (const word of [/Story: ST01/, /Fixes-story: ST01/, /gate/, /fix reviewer/, /ready/, /push/]) assert.match(next.why, word)

  // A fix with no Fixes-story: trailer is named before it is gated.
  commitWith(w, FIXED, 'fix(new): CI is green again', 'Story: ST01')
  next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, /Fixes-story: ST01/)
  w.sh(['git', 'commit', '--amend', '-q', '-m', 'fix(new): CI is green again', '-m', 'Why.', '-m', 'Story: ST01\nFixes-story: ST01'])
  const fix = headOf(w)
  next = nextOf(w)
  assert.equal(next.step, 'gate', next.why)
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)

  // The fix reviewer reads the commits since the red head.
  next = nextOf(w)
  assert.equal(next.step, 'review-fix', next.why)
  assert.match(next.why, new RegExp(red.slice(0, 12)))
  assert.equal(w.loop('ready').status, 1, 'not ready before the fix reviewer')
  const made = w.loop('review', 'brief', 'fix')
  assert.equal(made.status, 0, made.out + made.err)
  const brief = briefOf(w.records, 'fix')
  assert.ok(fs.readFileSync(brief, 'utf8').includes(`${red}..${fix}`), 'the fix reviewer reads the commits since the red head')
  w.reviewer('f1', brief, [])
  assert.equal(w.loop('review', 'record', 'fix', 'f1').status, 0)
  // The fix came after the audit: the trail is read again (D-030).
  assert.match(nextOf(w).why, /the audit read the trail up to/)
  reviewBy(w, w.records, 'audit', 'au2')

  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
  assert.equal(w.loop('ready').status, 0)
  const first = w.sh(['git', 'rev-parse', 'refs/heads/story/ST01'], w.remote)
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  // The story squashed again replaces its branch: one commit on the base, the fix's trailer on it, the pull request's
  // text brought up to date.
  const squash = w.sh(['git', 'rev-parse', 'refs/heads/story/ST01'], w.remote)
  assert.notEqual(squash, first)
  assert.equal(w.sh(['git', 'rev-parse', `${squash}^`], w.remote), w.sh(['git', 'rev-parse', 'origin/main']))
  assert.match(w.sh(['git', 'log', '-1', '--format=%B', squash], w.remote), /\n\nStory: ST01\nFixes-story: ST01$/)
  assert.match(fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8'), /^pr edit 5 --title feat\(new\): A thing --body-file -$/m)
  assert.equal(nextOf(w).step, 'ci')
  w.answers({ 'runs.json': runOf(9, 'success') })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  // Push squashed the fix with the story's commits into HEAD again (D-030): ci follows that head.
  assert.equal(headOf(w), squash, 'HEAD is the squash pushed')
  assert.equal(ciOf(w).head, squash, "ci follows the squash of the fix's head")
  assert.deepEqual(ciOf(w).red, [red], 'the red head is kept')

  next = nextOf(w)
  assert.equal(next.step, 'land', next.why)
  assert.equal(w.loop('land').status, 0)
  assert.equal(nextOf(w).step, 'report')
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /feat ST01 landed/)
  const written = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(written.pull_request.head, fix, 'it landed from its newest head')
  assert.equal(written.pull_request.squash, squash)
  assert.equal(written.head, w.sh(['git', 'rev-parse', 'main'], w.remote))
  assert.equal(written.pull_request.commits.length, 3, 'its tests, its code and its fix')
  assert.equal(written.ci.red, 1)
  assert.deepEqual(written.ci.red_heads, [red])
  // Counted as any landed build: the tally's CI builds hold it.
  assert.ok(tallied(w).out.ci.builds.some((b) => b.story === 'ST01'), 'the landed build is counted')
  assert.equal(nextOf(w).step, 'done')
})

test("a fix after a red run, rebased and pushed by hand, is followed where the base holds its patches", () => {
  const w = world('red-fix-by-hand', fast)
  pushStory(w)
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

test("a red run whose failing jobs failed at the head it was stacked on, another story's, is that run's, and waits for the base's CI to pass again", () => {
  const w = world('stacked-red', fast)
  const other = landChange(w, 'ST09', 'crates/pinax-kernel/src/other.rs')
  w.sh(['git', 'merge', '-q', '--ff-only', 'origin/main'])
  pushStory(w)
  const mine = headOf(w)
  w.answers({
    [`runs-${other.head}.json`]: runOf(5, 'failure'),
    'jobs-5.json': jobsOf('check (linux)', 'failure'),
    'runs.json': runOf(6, 'failure'),
    'jobs-6.json': jobsOf('check (linux)', 'failure'),
  })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, `no verdict against this run: ${ci.out}${ci.err}`)
  assert.match(ci.out, /ST09/)
  let next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  assert.match(next.why, /ST09's/)
  assert.match(next.why, new RegExp(other.head.slice(0, 12)))
  assert.doesNotMatch(next.why, /fix it/)
  // Still red at the base: still waiting.
  assert.equal(w.loop('ci').status, 0)
  assert.equal(nextOf(w).step, 'ci')

  // ST09's fix lands on the base and its CI passes: no pass for this pull request, whose own head never ran on the fixed
  // base; land has GitHub rebase it there, and its checks are followed again.
  w.land({ 'crates/pinax-kernel/src/again.rs': 'fixed by ST09\n' }, 'fix(kernel): ST09 is green again')
  w.sh(['git', 'fetch', '-q', 'origin'])
  const fixed = w.sh(['git', 'rev-parse', 'origin/main'])
  w.answers({ [`runs-${fixed}.json`]: runOf(7, 'success') })
  const again = w.loop('ci')
  assert.equal(again.status, 0, again.out + again.err)
  assert.match(again.out, /passed since at .*run land, which has GitHub rebase pull request #5 onto it/)
  assert.equal(ciOf(w).ok, null, 'no verdict of passed')
  assert.equal(ciOf(w).head, mine, 'the record follows its own head')
  next = nextOf(w)
  assert.equal(next.step, 'land', next.why)
  const updated = w.loop('land')
  assert.equal(updated.status, 0, updated.out + updated.err)
  assert.match(updated.out, /its red was fixed on origin\/main: GitHub rebased it/)
  assert.equal(w.sh(['git', 'rev-parse', 'main'], w.remote), fixed, 'nothing merged')
  assert.equal(nextOf(w).step, 'ci')
  // The rebased head fails the same job on the fixed base: its own red now, a verdict.
  const red = w.loop('ci')
  assert.equal(red.status, 1, red.out + red.err)
  next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
})

test('a red run stacked on another story whose failing job did not fail there is its own to fix', () => {
  const w = world('stacked-own-red', fast)
  const other = landChange(w, 'ST09', 'crates/pinax-kernel/src/other.rs')
  w.sh(['git', 'merge', '-q', '--ff-only', 'origin/main'])
  pushStory(w)
  w.answers({
    [`runs-${other.head}.json`]: runOf(5, 'failure'),
    'jobs-5.json': jobsOf('check (linux)', 'failure'),
    'runs.json': runOf(6, 'failure'),
    'jobs-6.json': jobsOf('check (macos)', 'failure'),
  })
  assert.equal(w.loop('ci').status, 1)
  const next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, /CI failed/)
})

test("a fix after a red run rebased onto a base another lane moved is its own commits alone: in its size, in the fix reviewer's range, and its review stands through a second rebase", () => {
  const w = world('red-fix-rebased', fast)
  pushStory(w)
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

test('a fix pushed by hand after a red run with no gate is named, with the way to bring it through the gate, and then followed', () => {
  const w = world('red-fix-ungated', fast)
  pushStory(w)
  const red = headOf(w)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  const fix = commitWith(w, FIXED, 'fix(new): CI is green again', 'Story: ST01\nFixes-story: ST01')
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  let next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, new RegExp(`${fix.slice(0, 12)}.*no gate saw|no gate saw.*${fix.slice(0, 12)}`))
  assert.match(next.why, new RegExp(`git reset --hard ${red.slice(0, 12)} && git cherry-pick ${fix.slice(0, 12)}`))
  w.sh(['git', 'reset', '-q', '--hard', red])
  w.sh(['git', 'cherry-pick', fix])
  // Built again later than the hand push, as a session does: another commit with the same patch.
  w.sh(['git', 'commit', '--amend', '-q', '--no-edit', '--date=2026-12-20T00:00:00Z'])
  assert.equal(nextOf(w).step, 'gate')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'fix').status, 0)
  w.reviewer('f1', briefOf(w.records, 'fix'), [])
  assert.equal(w.loop('review', 'record', 'fix', 'f1').status, 0)
  reviewBy(w, w.records, 'audit', 'au2')
  next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  w.answers({ 'runs.json': runOf(9, 'success') })
  assert.equal(w.loop('ci').status, 0)
  assert.equal(ciOf(w).head, fix, 'followed at the commit the base holds')
  assert.equal(nextOf(w).step, 'report')
})

// A story pushed and run red in CI, and a change to the specs committed after it with no story: what `next` takes the
// change for. Its red head is on the base, as a push left it before D-026 (or one by hand): a pull request's red head
// stays off the base, its commits the change's still.
const redThenSpec = (name) => {
  const w = world(name, fast)
  pushStory(w)
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  const red = headOf(w)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  return { w, red }
}
const specAfter = (w) => {
  w.write('docs/design/epics/ep01-a.md', `${fs.readFileSync(path.join(w.work, 'docs/design/epics/ep01-a.md'), 'utf8')}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  return headOf(w)
}

test("a stopped run's red push, or one a later CI run of the base passed past, claims none of the commits after it", () => {
  // Stopped: its report written, the red head left; the next change is the specs' own, not the stopped story's.
  const { w: stopped } = redThenSpec('red-stopped')
  assert.equal(stopped.loop('report', '--status', 'stopped').status, 0)
  specAfter(stopped)
  let next = nextOf(stopped)
  assert.match(String(next.story), /^spec-/, `the change after a stopped run's red push is its own: ${JSON.stringify(next)}`)

  // Not reported, but a later CI run passed at a commit holding its red head (another change's, recorded in its own
  // folder): the red is past, and the change after it is its own.
  const { w: passed } = redThenSpec('red-passed-past')
  const later = specAfter(passed)
  fs.mkdirSync(path.join(passed.work, 'tmp/loop/ST02'), { recursive: true })
  fs.writeFileSync(path.join(passed.work, 'tmp/loop/ST02/ci.json'), JSON.stringify({ head: later, ok: true, red: [], at: new Date().toISOString() }))
  next = nextOf(passed)
  assert.match(String(next.story), /^spec-/, `the change after a red push a later run passed is its own: ${JSON.stringify(next)}`)

  // Neither: the red push still claims what follows it, its fix (AC93).
  const { w: open, red } = redThenSpec('red-still-open')
  specAfter(open)
  next = nextOf(open)
  assert.equal(next.story, 'ST01', `a red push with no report and nothing passed past it still claims its fix: ${JSON.stringify(next)}`)
  assert.ok(red)
})

test("a pull request's red head stays off the base: a change committed after it is the story's, stopped or not, until the branch starts again from the base", () => {
  const w = world('red-pr-then-spec', fast)
  pushStory(w)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  specAfter(w)
  let next = nextOf(w)
  assert.equal(next.story, 'ST01', `none of ST01 left the branch, so what follows it is its change: ${JSON.stringify(next)}`)
  // Started again from the base: the change after it is its own.
  w.sh(['git', 'reset', '-q', '--hard', 'origin/main'])
  specAfter(w)
  next = nextOf(w)
  assert.match(String(next.story), /^spec-/, JSON.stringify(next))
})
