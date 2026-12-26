// The build loop's offline tests of what a story's records say once `main` moved under it: red's proof through a rebase
// after push, a pull request merged outside the loop, and the landed loop's own measures run by the report. `scripts/dev
// test .claude/skills/pinax/test/moved-report.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP, world, pushStory, nextOf, reportOf as plantedReport } from './harness.mjs'
import { LANE, byOtherHands, ciOf, fast, gateAt, otherCode, rebaseHere, remoteRev, reportOf } from './harness-ci.mjs'

const assertNext = (w, how, step) => {
  const next = nextOf(w)
  assert[how](next.step, step, next.why)
}

test("ac110c: red's proof survives a rebase after push, and main's newer commits are never counted in it", () => {
  const w = world('ac110c-red', { ...fast, at: 'ready' })
  // main moves before the push: the story's commits are rebased, red's proof standing by their patch.
  w.land(LANE, 'feat(kernel): another lane')
  rebaseHere(w)
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('push').status, 0)
  const before = gateAt(w)
  assert.ok(before.red, 'the gate before the push names the proven tests commit')
  // main moves again, with a test of another lane's: the squash is rebased onto it.
  w.land({ 'crates/pinax-kernel/src/third.rs': 'pub fn third() {}\n', 'tests/tests/third.rs': '#[test]\nfn third() {}\n' }, 'feat(kernel): a third lane')
  rebaseHere(w)
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  const after = gateAt(w)
  assert.equal(after.red, before.red, 'proven by the same red, against the code as it stood before the build')
  assert.deepEqual(after.tests_changed, before.tests_changed, "main's test files are none of the story's")
  assert.equal(after.size.lines, before.size.lines, "main's newer lines are not the story's")
  assertNext(w, 'equal', 'push')
})

test("ac110c: a test changed after push and rebased with the squash is listed against red's proof, never hidden by it", () => {
  const w = world('ac110c-changed', { ...fast, at: 'pushed' })
  // The story's test changed after the push, in a commit of its own, then main moves and the story is rebased onto it.
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 1) }\n' }, 'test(kernel): the thing works, weakened')
  w.land({ 'crates/pinax-kernel/src/third.rs': 'pub fn third() {}\n' }, 'feat(kernel): a third lane')
  rebaseHere(w)
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.ok(gateAt(w).red, 'the proof found, against the code before the build')
  assert.deepEqual(gateAt(w).tests_changed, ['tests/tests/a.rs'], 'the test changed since red, listed for the reviewer')
  assert.match(gate.out, /test paths changed since the red commit: tests\/tests\/a\.rs/)
})

test('ac110d: a pull request merged outside the loop, its CI passed, is reported landed, naming how, and never stays stopped', () => {
  const w = world('ac110d-by-hand', { ...fast, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  // The run stops first, its pull request green; then someone merges it on GitHub after main moved.
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  w.sh(['gh', 'pr', 'update-branch', '5', '--rebase'])
  w.answers({ 'runs.json': JSON.stringify([{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/8' }]) })
  w.sh(['gh', 'pr', 'ready', '5'])
  w.sh(['gh', 'pr', 'merge', '5', '--merge', '--subject', 'merged by hand', '--body', 'Story: ST01'])
  const merge = remoteRev(w, 'main')
  const next = nextOf(w)
  assert.notEqual(next.step, 'land', next.why)
  // Its CI followed at the head that merged, then the report.
  for (let i = 0; i < 3 && nextOf(w).step === 'ci'; i++) assert.equal(w.loop('ci').status, 0)
  assertNext(w, 'equal', 'report')
  const stopped = w.loop('report', '--status', 'stopped')
  assert.equal(stopped.status, 0, stopped.err)
  assert.equal(reportOf(w).status, 'landed', 'a story merged by hand is never left stopped')
  const landed = w.loop('report', '--status', 'landed')
  assert.equal(landed.status, 0, landed.err)
  const r = reportOf(w)
  assert.equal(r.status, 'landed')
  assert.equal(r.pull_request.merge, merge)
  assert.equal(r.pull_request.number, 5)
  assert.match(r.pull_request.merged_by, /outside the loop/)
  assert.equal(Date.parse(r.landed_at), Date.parse(w.sh(['git', '-C', w.remote, 'show', '-s', '--format=%cI', merge])), 'it landed when it was merged, not when it was pushed')
  assert.equal(nextOf(w).step, 'done')
})

test('ac110d: a pull request merged outside the loop is not landed while CI is red on the head that merged', () => {
  const w = world('ac110d-red', { ...fast, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  w.sh(['gh', 'pr', 'update-branch', '5', '--rebase'])
  const merged = remoteRev(w, 'refs/heads/story/ST01')
  w.answers({ [`runs-${merged}.json`]: JSON.stringify([{ databaseId: 9, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/9' }]) })
  w.sh(['gh', 'pr', 'ready', '5'])
  w.sh(['gh', 'pr', 'merge', '5', '--merge', '--subject', 'merged by hand', '--body', 'Story: ST01'])
  for (let i = 0; i < 3 && nextOf(w).step === 'ci'; i++) w.loop('ci')
  assert.equal(ciOf(w).checked, merged, 'CI asked of the head that merged')
  assertNext(w, 'notEqual', 'report')
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 2, report.out + report.err)
})

test("ac110d: a pull request whose merged head is neither the story's commit nor GitHub's rebase of it has not landed", () => {
  const w = world('ac110d-foreign', { ...fast, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  w.sh(['gh', 'pr', 'update-branch', '5', '--rebase'])
  // The squash amended by hand on the moved main, another patch, then merged on GitHub.
  byOtherHands(w, 'other-merged', otherCode(1), { amend: true })
  w.sh(['gh', 'pr', 'ready', '5'])
  w.sh(['gh', 'pr', 'merge', '5', '--merge', '--subject', 'merged by hand', '--body', 'Story: ST01'])
  assertNext(w, 'notEqual', 'report')
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 2, report.out + report.err)
})

test("ac110e: after landing, the report runs the landed loop's own measures over the story's records, so a measure the story adds shows on its own build", () => {
  // The story adds a measure to the loop: its line in the tally, its decision in the config.
  const tally = fs.readFileSync(path.join(LOOP, 'tally.mjs'), 'utf8')
  const at = 'export const PRINTED = Object.keys(LINES)'
  assert.ok(tally.includes(at))
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  cfg.measures.list.push({ key: 'planted', measure: 'a planted measure', decision: 'a planted decision', from: 'a test' })
  const extra = {
    '.claude/skills/pinax/loop/tally.mjs': tally.replace(at, `LINES.planted = (t) => [\`planted over \${t.landed} landed builds\`]\n${at}`),
    '.claude/skills/pinax/loop/config.json': `${JSON.stringify(cfg, null, 2)}\n`,
  }
  // Run as origin/main's copy: the story changes the loop, which the branch's own may not judge.
  const w = world('ac110e-measure', { ...fast, copy: true })
  // Another story's landed report in the records: the report's measures are its own build's, never every build's.
  w.report('ST90', plantedReport('ST90', { at: '2026-12-20T01:00:00Z', start: '2026-12-20T01:00:00Z', end: '2026-12-20T01:00:00Z' }))
  pushStory(w, { extra })
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('land').status, 0)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const r = reportOf(w)
  assert.equal(r.measures?.loop, remoteRev(w, 'main'), 'run by the landed loop')
  assert.deepEqual(r.measures.lines.planted, ['planted over 1 landed builds'], "the story's own measure, over its own records")
})
