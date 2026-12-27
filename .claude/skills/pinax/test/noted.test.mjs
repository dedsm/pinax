// The build loop's offline tests of the closing reviewer's low findings, which are noted and hold nothing: `scripts/dev test
// .claude/skills/pinax/test/noted.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { answering } from './harness-claude.mjs'
import { RERATING, lineOf, nextOf, world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { FIXED, reportOf } from './harness-ci.mjs'

const round = { config: (c) => Object.assign(c.ci, { timeout: 60, poll: 1 }), at: 'gated' }
const finding = (severity, title) => ({ severity, title, where: 'crates/pinax-new/src/lib.rs:1', why: 'y' })
const finds = (w, kind, ...findings) => answering(w.fake, kind, [{ output: { findings, ...(kind === 'general' ? RERATING : {}) } }])
const merged = (w) => fs.existsSync(path.join(w.fake, 'pr-merged'))
const body = (w) => fs.readFileSync(path.join(w.fake, 'pr-body'), 'utf8')
const sent = (w, status) => {
  const done = w.loop('send')
  assert.equal(done.status, status, done.out + done.err)
  return done.out
}

test("AC201e: a low finding of the closing reviewer asks for no answer and holds nothing, and the report, the pull request's text and the retro's brief have it as noted", () => {
  const w = world('ac201e-low', round)
  finds(w, 'closing', finding('low', 'a loose word'), finding('low', 'a longer way'))
  const out = sent(w, 0)
  assert.match(out, /R1 \(low\) a loose word/, 'it is said all the same')
  assert.ok(merged(w))
  for (const [id, title] of [['R1', 'a loose word'], ['R2', 'a longer way']]) lineOf(body(w), `${id} (closing, low) ${title}: noted`)
  const done = w.loop('report', '--status', 'landed')
  assert.equal(done.status, 0, done.err)
  const { review } = reportOf(w)
  assert.deepEqual(review.noted.map((f) => [f.id, f.title, f.where, f.why]), [['R1', 'a loose word', 'crates/pinax-new/src/lib.rs:1', 'y'], ['R2', 'a longer way', 'crates/pinax-new/src/lib.rs:1', 'y']])
  assert.deepEqual([review.findings, review.fixed, review.rejected], [2, 0, 0])
  lineOf(done.out, 'noted', 'R1', 'a loose word')
  const brief = w.loop('retro', 'brief', '--json')
  assert.equal(brief.status, 0, brief.err)
  lineOf(fs.readFileSync(JSON.parse(brief.out).path, 'utf8'), 'ST01', 'a loose word')
})

test('AC201e: beside a medium finding of the same read it may be fixed in that round, and the change lands with it noted when it is not', () => {
  for (const mends of [false, true]) {
    const w = world(`ac201e-beside-${mends}`, round)
    finds(w, 'closing', finding('medium', 'a claim never run'), finding('low', 'a loose word'))
    const out = sent(w, 1)
    const list = out.slice(out.indexOf('to answer'))
    assert.match(list, /R1 \(medium\) a claim never run/)
    assert.match(list, /R2 \(low\) a loose word/)
    assert.match(nextOf(w).why, /findings open: R1:/, 'the medium one alone is owed an answer')
    const fix = w.commit(FIXED, 'fix(new): the claim')
    for (const id of ['R1', ...(mends ? ['R2'] : [])]) assert.equal(w.loop('review', 'answer', id, '--fixed', fix).status, 0)
    gateNext(w)
    sent(w, 0)
    assert.ok(merged(w))
    lineOf(body(w), `R2 (closing, low) a loose word: ${mends ? 'fixed in' : 'noted'}`)
    assert.equal(w.loop('report', '--status', 'landed').status, 0)
    assert.deepEqual(reportOf(w).review.noted.map((f) => f.id), mends ? [] : ['R2'])
  }
})

test("AC201e: another reviewer's low finding still waits for its answer", () => {
  const w = world('ac201e-other', round)
  finds(w, 'general', finding('low', 'a nit'))
  sent(w, 1)
  assert.ok(!merged(w))
  assert.match(nextOf(w).why, /findings open: R1/)
})
