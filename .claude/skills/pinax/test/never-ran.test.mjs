// The build loop's offline tests of a CI job that ended before a step of ours ran, which is GitHub's failure and none of the
// change's: `scripts/dev test .claude/skills/pinax/test/never-ran.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { answering } from './harness-claude.mjs'
import { RERATING, nextOf, world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { FIXED, begun, ghCalls, jobOf, reportOf, runOf, running } from './harness-ci.mjs'

const SHARE = 'check (linux, 2/6)'
const GATHERS = 'check (linux, nix)'
const LOOP = ['loop tests (linux, 1/2)', 'loop tests (linux, 1/1)']
const PACKAGE = 'package (nix)'
const round = { config: (c) => Object.assign(c.ci, { timeout: 60, poll: 1 }) }
const step = (name, conclusion, status = 'completed') => ({ name, number: 1, status, conclusion })
const SKIPPED = step('Run actions/checkout@v4', 'skipped')
// How GitHub ends a job before a step of ours: as it sets it up, given up on or cancelled, or with no runner at all.
const ended = {
  'given up on as it was set up': { ...jobOf(SHARE, 'failure'), steps: [step('Set up job', 'failure'), SKIPPED] },
  'cancelled as it was set up': { ...jobOf(SHARE, 'cancelled'), steps: [step('Set up job', 'cancelled'), SKIPPED] },
  'cancelled, its set-up never ended': { ...jobOf(SHARE, 'cancelled'), steps: [step('Set up job', null, 'in_progress'), step('Run actions/checkout@v4', null, 'pending')] },
  'cancelled between its set-up and its first step': { ...jobOf(SHARE, 'cancelled'), steps: [step('Set up job', 'success'), SKIPPED, step('Complete job', 'success')] },
  'given up on with no step': { ...jobOf(SHARE, 'failure'), steps: [] },
  'with no runner': { ...jobOf(SHARE, 'cancelled'), steps: [] },
}
const reruns = (w) => ghCalls(w).filter((c) => c.startsWith('run rerun'))
const attempt = (runs, n) => runs.map((r) => ({ ...r, attempt: n }))
const merged = (w) => fs.existsSync(path.join(w.fake, 'pr-merged'))
// The job that says whether every share passed runs a step of ours, and fails because one of them never ran.
const jobs = (one, ...more) => ({ jobs: [one, jobOf(GATHERS, 'failure'), jobOf(PACKAGE), ...more] })
const looped = { jobs: [{ ...ended['given up on as it was set up'], name: LOOP[0] }, jobOf(LOOP[1], 'failure'), jobOf(GATHERS), jobOf(PACKAGE)] }
const never = (w, n, one = ended['given up on as it was set up']) => w.answers({ 'runs.json': attempt(runOf(8, 'failure'), n), 'jobs-8.json': jobs(one) })

test('AC201c: a job that ended before a step of ours ran, however GitHub ended it, is no red run, and one of whose own steps failed beside it is', () => {
  for (const [how, one] of Object.entries(ended)) {
    const w = world(`ac201c-${Object.keys(ended).indexOf(how)}`, { ...round, at: 'pushed' })
    never(w, 1, one)
    const ci = w.loop('ci')
    assert.equal(ci.status, 0, `${how}: ${ci.out}${ci.err}`)
    assert.doesNotMatch(ci.out, /: failed/, how)
    assert.ok(ci.out.includes(SHARE), how)
    assert.deepEqual(reruns(w), ['run rerun 8 --failed'], how)
    assert.equal(nextOf(w).step, 'ci', how)
  }
  const inLoop = world('ac201c-loop', { ...round, at: 'pushed' })
  inLoop.answers({ 'runs.json': attempt(runOf(8, 'failure'), 1), 'jobs-8.json': looped })
  const done = inLoop.loop('ci')
  assert.equal(done.status, 0, done.out + done.err)
  assert.deepEqual(reruns(inLoop), ['run rerun 8 --failed'], "one of the loop's tests' jobs")

  const w = world('ac201c-ours', { ...round, at: 'pushed' })
  const others = (...js) => w.answers({ 'runs.json': attempt(runOf(8, 'failure'), 1), 'jobs-8.json': jobs(...js) })
  others(ended['given up on as it was set up'], jobOf('check (linux, 3/6)', 'failure'))
  let ci = w.loop('ci')
  assert.equal(ci.status, 1, ci.out + ci.err)
  const why = nextOf(w).why
  assert.match(why, /check \(linux, 3\/6\) failed/)
  assert.ok(!why.includes(SHARE), `the change answers for its own alone: ${why}`)
  others({ ...jobOf(SHARE, 'cancelled'), steps: [step('Set up job', 'success'), step('Run actions/checkout@v4', 'cancelled')] })
  ci = w.loop('ci')
  assert.equal(ci.status, 1, `a step of ours had begun: ${ci.out}`)
  assert.deepEqual(reruns(w), [])
})

test('AC201c: one that never ran is none to answer while its run goes on, nor when the fixes replace that run', async () => {
  const w = world('ac201c-going', { ...round, at: 'gated' })
  answering(w.fake, 'general', [{ output: { findings: [{ severity: 'medium', title: 'a claim', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }], ...RERATING } }])
  w.answers({ 'runs.json': running(8), 'jobs-8.json': { jobs: [ended['given up on as it was set up'], jobOf(PACKAGE, null)] } })
  const first = w.loop('send')
  assert.equal(first.status, 1, first.out + first.err)
  assert.match(first.out, /R1 \(medium\)/)
  assert.ok(!first.out.includes(`${SHARE} failed`), first.out)
  assert.ok(!nextOf(w).why.includes(SHARE))
  const fix = w.commit(FIXED, 'fix(new): the claim')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  gateNext(w)
  w.answers({ 'jobs-8.json': { jobs: [ended['given up on as it was set up'], { ...ended['cancelled as it was set up'], name: 'check (linux, 3/6)' }, jobOf(PACKAGE, null)] } })
  const second = begun(w, 'send')
  await second.until(() => /^(pushed|nothing is pushed)/m.test(second.said()), 'the fixes sent, or held')
  w.answers({ 'runs.json': runOf(8, 'success'), 'jobs-8.json': { jobs: [jobOf(SHARE), jobOf(PACKAGE)] } })
  const { status, out } = await second.ended
  assert.equal(status, 0, out)
  assert.doesNotMatch(out, /nothing is pushed|check \(linux, [23]\/6\) failed/)
})

test('AC201c: send asks for it again once, waits for the new answer, and lands the change on it', async () => {
  const w = world('ac201c-again', { ...round, at: 'gated' })
  never(w, 1)
  const going = begun(w, 'send')
  await going.until(() => reruns(w).length === 1, 'asked for again')
  w.answers({ 'runs.json': attempt(running(8), 2), 'jobs-8.json': { jobs: [jobOf(SHARE, null), jobOf(PACKAGE)] } })
  const looks = () => ghCalls(w).filter((c) => c.startsWith('run list')).length
  const before = looks()
  await going.until(() => looks() > before + 1 && /general reviewer found nothing/.test(going.said()), 'the new answer waited for')
  w.answers({ 'runs.json': attempt(runOf(8, 'success'), 2), 'jobs-8.json': { jobs: [jobOf(SHARE), jobOf(GATHERS), jobOf(PACKAGE)] } })
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  assert.ok(merged(w))
  assert.doesNotMatch(out, /failed/)
  assert.equal(reruns(w).length, 1)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.deepEqual([reportOf(w).ci.red, reportOf(w).rounds.length], [0, 1], 'no red run, and no round of its own')
})

test('AC201c: the second time send stops and says so, and a run asked for again by hand is looked at again', async () => {
  const w = world('ac201c-twice', { ...round, at: 'gated' })
  never(w, 1)
  const going = begun(w, 'send')
  await going.until(() => reruns(w).length === 1, 'asked for again')
  never(w, 2)
  const { status, out } = await going.ended
  assert.equal(status, 1, out)
  assert.ok(out.includes(SHARE), out)
  assert.match(out, /gh run rerun 8 --failed/)
  assert.doesNotMatch(out, /CI failed/)
  assert.deepEqual([reruns(w).length, merged(w)], [1, false])
  const again = w.loop('send')
  assert.equal(again.status, 1, `nothing asked for by hand yet: ${again.out}`)
  assert.equal(reruns(w).length, 1, 'never twice by itself')
  never(w, 3)
  assert.equal(w.loop('send').status, 1, 'and it never ran again')
  w.answers({ 'runs.json': attempt(runOf(8, 'success'), 4), 'jobs-8.json': { jobs: [jobOf(SHARE), jobOf(GATHERS), jobOf(PACKAGE)] } })
  const landed = w.loop('send')
  assert.equal(landed.status, 0, landed.out + landed.err)
  assert.ok(merged(w))
  assert.equal(reruns(w).length, 1)
})
