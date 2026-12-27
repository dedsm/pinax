// The build loop's offline tests of a test that failed and then passed on the same code: kept in the report by name, listed
// by the tally with the builds it failed in, and asked of the retro until it is put right: `scripts/dev test
// .claude/skills/pinax/test/now-and-then.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { junit, lineOf, reportOf as reported, tallied, world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { CHECK, FIXED, artifact, ghCalls, jobOf, reportOf, runOf } from './harness-ci.mjs'

const OTHER = 'tests/tests/b.rs'
const TEST = `${OTHER}::ac9_other`
const fn = (body = 'let day = 1;', beside = '') => `#[test]\nfn ac9_other() {\n    ${body}\n}\n${beside}`
const round = { config: (c) => Object.assign(c.ci, { timeout: 60, poll: 1 }), base: { [OTHER]: fn() } }
const devCalls = (w) => fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').split('\n').filter((c) => /^(check|test) /.test(c))
const checks = (w, failure) => w.answers({ 'check-junit/cargo.xml': junit([['b::ac9_other', failure]]), 'check.exit': failure ? '1' : '0' })
const ciAnswers = (w, id, attempt, conclusion) => {
  w.answers({ 'runs.json': runOf(id, conclusion).map((r) => ({ ...r, attempt })), [`jobs-${id}.json`]: { jobs: [jobOf(CHECK, conclusion)] } })
  artifact(w, id, CHECK, { 'cargo.xml': junit([['b::ac9_other', conclusion === 'failure' ? 'left: 1' : null], ['a::ac1_works', null]]) })
}
const landed = (w) => {
  const done = w.loop('send')
  assert.equal(done.status, 0, done.out + done.err)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  return report.out
}
const retroOf = (w) => {
  const brief = w.loop('retro', 'brief', '--json')
  assert.equal(brief.status, 0, brief.err)
  return fs.readFileSync(JSON.parse(brief.out).path, 'utf8')
}

test('AC201b: a test that failed in a gate and passed in the next one on the same code is kept in the report by name, and one a commit mended is not', () => {
  const w = world('ac201b-gate', { ...round, at: 'gated' })
  w.commit(FIXED, 'feat(new): more')
  checks(w, 'left: 1')
  const before = devCalls(w).length
  assert.equal(w.loop('gate').status, 1)
  assert.equal(devCalls(w).slice(before).filter((c) => c.startsWith('check')).length, 1, 'nothing runs it again by itself')
  checks(w, null)
  gateNext(w)
  assert.match(landed(w), new RegExp(`fails now and then: ${TEST}`))
  assert.deepEqual(reportOf(w).now_and_then.map((x) => [x.test, x.where]), [[TEST, 'a gate']])

  // Mended in the code it checks, its own file as it was: once after a gate, once after CI.
  const mended = world('ac201b-mended', { ...round, at: 'gated' })
  mended.commit(FIXED, 'feat(new): more')
  checks(mended, 'left: 1')
  assert.equal(mended.loop('gate').status, 1)
  mended.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn mended() {}\n' }, 'fix(new): mended')
  checks(mended, null)
  gateNext(mended)
  ciAnswers(mended, 8, 1, 'failure')
  assert.equal(mended.loop('send').status, 1)
  mended.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn mended() {}\npub fn again() {}\n' }, 'fix(new): mended again')
  gateNext(mended)
  ciAnswers(mended, 9, 1, 'success')
  assert.doesNotMatch(landed(mended), /now and then/)
  assert.deepEqual(reportOf(mended).now_and_then, [])
})

test('AC201b, AC201c: a job of the change that failed is asked for again by hand alone, is looked at again then, and its test is kept, listed by the tally, and asked of the retro until it is put right', () => {
  const w = world('ac201b-ci', { ...round, at: 'gated' })
  ciAnswers(w, 8, 1, 'failure')
  const red = w.loop('send')
  assert.equal(red.status, 1, red.out + red.err)
  assert.match(red.out, /ac9_other/)
  ciAnswers(w, 8, 2, 'success')
  landed(w)
  assert.ok(!ghCalls(w).some((c) => c.startsWith('run rerun')), 'nothing asks for a job of the change again by itself')
  assert.deepEqual(reportOf(w).now_and_then.map((x) => [x.test, x.where]), [[TEST, 'CI']])

  const at = '2026-12-01T10:00:00Z'
  w.report('ST10', { ...reported('ST10', { start: at, end: at, at }), now_and_then: reportOf(w).now_and_then })
  const { text } = tallied(w)
  lineOf(text, 'fails now and then', TEST, 'ST01', 'ST10')
  const asked = new RegExp(`^- \`${TEST}\`[^\\n]*ST01`, 'm')
  assert.match(retroOf(w), asked)
  w.land({ [OTHER]: fn('let day = 1;', '\nfn helper() {}\n\n/// A word.\n#[test]\nfn ac8_beside() {}\n') }, 'test(new): one beside it')
  w.sh(['git', 'fetch', '-q', 'origin'])
  assert.match(retroOf(w), asked, 'its file changed, and not the test')
  // One mended elsewhere is told by the builds it did not fail in since.
  assert.match(retroOf(w), new RegExp(`^- \`${TEST}\`[^\\n]*0 builds since`, 'm'))
  const later = '2026-12-31T10:00:00Z'
  w.report('ST11', { ...reported('ST11', { start: later, end: later, at: later }), now_and_then: [] })
  assert.match(retroOf(w), new RegExp(`^- \`${TEST}\`[^\\n]*1 build since`, 'm'))
  w.land({ [OTHER]: fn('let waited = 1;') }, 'test(new): it waits')
  w.sh(['git', 'fetch', '-q', 'origin'])
  assert.doesNotMatch(retroOf(w), new RegExp(`^- \`${TEST}\``, 'm'), 'put right since')
})

test('AC201b: one that failed again after its words changed is asked of the retro by the words it failed with last', () => {
  const w = world('ac201b-again', { ...round, at: 'gated' })
  const unsteady = (body) => {
    w.commit({ [OTHER]: fn(body) }, 'test(new): it waits')
    checks(w, 'left: 1')
    assert.equal(w.loop('gate').status, 1)
    checks(w, null)
    gateNext(w)
  }
  unsteady('let day = 2;')
  unsteady('let day = 3;')
  landed(w)
  assert.equal(reportOf(w).now_and_then.length, 1)
  w.sh(['git', 'fetch', '-q', 'origin'])
  assert.match(retroOf(w), new RegExp(`^- \`${TEST}\`[^\\n]*ST01`, 'm'))
})
