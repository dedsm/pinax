// The build loop's offline tests of a red CI run's fix, brought through the gate:
// `scripts/dev test .claude/skills/pinax/test/ci-fix.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world, pushStory, briefOf, nextOf, tallied, reviewBy } from './harness.mjs'
import { fast, runOf, headOf, ciOf, commitWith, FIXED } from './harness-ci.mjs'

test("after a red CI run on its pushed head, the story's fix goes through gate, the fix reviewer, ready, push and ci, and the story lands at its newest head", () => {
  const w = world('red-then-fix', { ...fast, at: 'pushed' })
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

test('a fix pushed by hand after a red run with no gate is named, with the way to bring it through the gate, and then followed', () => {
  const w = world('red-fix-ungated', { ...fast, at: 'pushed' })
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
