// The build loop's offline tests of a round that ends before CI does: findings given while the run goes on, what the older
// head's run answered taken up before the fixes replace it, and the closing reviewer beside the fixes' own run:
// `scripts/dev test .claude/skills/pinax/test/send-fixes.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { answering } from './harness-claude.mjs'
import { RERATING, briefText, junit, nextOf, reviewsBy, world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { CHECK, artifact, begun, ghCalls, jobOf, remoteRev, reportOf, runOf, running, started } from './harness-ci.mjs'

const LIB = 'crates/pinax-new/src/lib.rs'
const OTHER = { 'tests/tests/b.rs': '#[test]\nfn ac9_other() {}\n' }
const PACKAGE = 'package (nix)'
// A round that never ends by itself ends here: long enough for a loaded machine, short enough to fail soon.
const round = { config: (c) => Object.assign(c.ci, { timeout: 20, poll: 1 }), at: 'gated', base: OTHER }
const code = (n) => ({ [LIB]: `pub fn new() -> u8 {\n    ${n}\n}\n` })
const GAP = { severity: 'medium', title: 'a gap', where: `${LIB}:1`, why: 'y' }
const finds = (w) => answering(w.fake, 'general', [{ output: { findings: [GAP], ...RERATING } }])
const hold = (w, kind, seconds = 20) => {
  const file = path.join(w.fake, `hold-${kind}`)
  fs.writeFileSync(file, `${seconds}`)
  return () => fs.rmSync(file)
}
const branch = (w) => remoteRev(w, 'refs/heads/story/ST01')
const merged = (w) => fs.existsSync(path.join(w.fake, 'pr-merged'))
const sent = (w, status) => {
  const done = w.loop('send')
  assert.equal(done.status, status, done.out + done.err)
  return done.out
}
const listOf = (out) => out.slice(out.indexOf('to answer'))
const fixed = (w, id, n) => {
  assert.equal(w.loop('review', 'answer', id, '--fixed', w.commit(code(n), `fix(new): ${id}`)).status, 0)
  gateNext(w)
}
// The older head's run, still going, one job of it failed with the tests it saw fail.
const failsIn = (w, run, ...names) => {
  w.answers({ [`jobs-${run}.json`]: { jobs: [jobOf(CHECK, 'failure'), jobOf(PACKAGE, null)] } })
  artifact(w, run, CHECK, { 'cargo.xml': junit(names.map((name) => [name, 'left: 1'])) })
}
// What GitHub answers once the branch is pushed again: the push ends the run of the head it replaces, whose jobs still
// going read as ended then, cancelled, with a time.
const endedByPush = (w, answers) => {
  const then = path.join(w.fake, 'on-push')
  fs.mkdirSync(then, { recursive: true })
  for (const [name, value] of Object.entries(answers)) fs.writeFileSync(path.join(then, name), JSON.stringify(value))
  fs.writeFileSync(path.join(w.remote, 'hooks', 'post-receive'), `#!/bin/sh\ncp '${then}'/* '${w.fake}'/\n`, { mode: 0o755 })
}
// A change whose reviewer found something while its run 8 goes on, the finding fixed and gated and nothing sent since,
// reached by the steps send takes, each run alone. The next push ends run 8; run 9 answers for every later head.
const mended = (name, { ran = runOf(9, 'success'), planted = {} } = {}) => {
  const w = world(name, round)
  w.answers({ 'runs.json': running(8), ...planted })
  assert.equal(w.loop('push').status, 0)
  reviewsBy(w, { general: [GAP] })
  const first = branch(w)
  w.answers({ [`runs-${first}.json`]: running(8), 'runs.json': ran })
  endedByPush(w, { [`runs-${first}.json`]: runOf(8, 'cancelled'), 'jobs-8.json': { jobs: [jobOf(CHECK, 'success', { seconds: 150 }), jobOf(PACKAGE, 'cancelled')] } })
  fixed(w, 'R1', 2)
  return { w, first }
}

test('AC179a: the round ends once every reviewer has answered with a finding open, its list the findings and the jobs that failed so far, CI said to run on', async () => {
  const w = world('ac179a-ends', { ...round, code: { ...code(1), 'docs/guide.md': '# Guide\n' } })
  w.answers({ 'runs.json': running(8) })
  failsIn(w, 8, 'b::ac9_other')
  finds(w)
  const release = hold(w, 'docs')
  const going = begun(w, 'send')
  await going.until(() => going.said().includes('R1') && going.said().includes('ac9_other'), 'the finding and the failed job')
  const looks = () => ghCalls(w).filter((c) => c.startsWith('run list')).length
  const before = looks()
  await going.until(() => looks() > before + 1, 'CI looked at twice more')
  assert.doesNotMatch(going.said(), /to answer/, 'a reviewer the round called still reads')
  release()
  const { status, out } = await going.ended
  assert.equal(status, 1, out)
  assert.ok(out.indexOf('the docs reviewer found nothing') >= 0 && out.indexOf('the docs reviewer found nothing') < out.indexOf('to answer'), out)
  assert.match(listOf(out), /R1 \(medium\) a gap/)
  assert.ok(listOf(out).includes(`${CHECK} failed: tests/tests/b.rs::ac9_other`), out)
  assert.match(out, new RegExp(`CI still runs at ${branch(w).slice(0, 12)}`))
  assert.ok(!merged(w))
  const next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  for (const said of [/R1/, /ac9_other/]) assert.match(next.why, said)
})

test('AC179a: what of --nix runs here is waited for no more than CI, once a finding is open', () => {
  const w = world('ac179a-nix', { ...round, story: { done_when: '`scripts/dev check --nix`', done_commands: ['scripts/dev check --nix'] } })
  finds(w)
  const release = hold(w, 'mac-paths')
  const out = sent(w, 1)
  release()
  assert.match(listOf(out), /R1 \(medium\) a gap/)
  assert.match(out, /mac-paths still runs at/)
  assert.doesNotMatch(out, /CI still runs/)
})

test("AC179a: what of --nix still runs on the older head holds back none of the fixes', which runs apart from it", async () => {
  const w = world('ac179a-nix-again', { ...round, story: { done_when: '`scripts/dev check --nix`', done_commands: ['scripts/dev check --nix'] } })
  finds(w)
  // Longer than three sends take on a machine under load: an older run that ends gives its tree back.
  const release = hold(w, 'mac-paths', 240)
  sent(w, 1)
  fixed(w, 'R1', 2)
  answering(w.fake, 'closing', [{ output: { findings: [GAP] } }])
  sent(w, 1)
  fixed(w, 'R2', 3)
  const going = begun(w, 'send')
  const at = () => fs.readFileSync(path.join(w.fake, 'mac-paths-began'), 'utf8').split('\n').filter(Boolean)
  await going.until(() => at().length === 3, "the last head's own run, the two older ones going on")
  assert.equal(new Set(at()).size, 3, 'never two in one tree')
  release()
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  assert.ok(merged(w))
})

test('AC179a: with no finding open the command goes on following CI, and lands the change', async () => {
  const w = world('ac179a-none', { ...round, config: (c) => Object.assign(c.ci, { timeout: 120, poll: 1 }) })
  w.answers({ 'runs.json': running(8) })
  failsIn(w, 8, 'b::ac9_other')
  const going = begun(w, 'send')
  await going.until(() => /general reviewer found nothing/.test(going.said()) && going.said().includes('ac9_other'), 'the reviewer, and a job that failed')
  const looks = () => ghCalls(w).filter((c) => c.startsWith('run list')).length
  const before = looks()
  await going.until(() => looks() > before + 1, 'CI looked at again')
  assert.deepEqual(started(w).filter((k) => k === 'closing'), [], 'the closing reviewer waits for the first run while nothing is fixed')
  w.answers({ 'runs.json': runOf(8, 'success'), 'jobs-8.json': { jobs: [jobOf(CHECK)] } })
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  assert.ok(merged(w))
})

test("AC179b: a job that failed in the older head's run is said once before the fixes are pushed, and nothing is pushed; run again, the command pushes", () => {
  const { w, first } = mended('ac179b-said')
  failsIn(w, 8, 'b::ac9_other')
  const out = sent(w, 1)
  assert.ok(listOf(out).includes(`${CHECK} failed: tests/tests/b.rs::ac9_other`), out)
  assert.equal(branch(w), first, "the pull request's head as it was")
  assert.deepEqual(started(w).filter((k) => k === 'closing'), [], 'no reviewer called')
  const next = nextOf(w)
  assert.deepEqual([next.step, next.taken_up], ['fix', true], next.why)
  assert.match(next.why, /ac9_other/)
  const again = sent(w, 0)
  assert.ok(!again.includes('ac9_other'), again)
  assert.notEqual(branch(w), first)
  assert.ok(merged(w))
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.equal(reportOf(w).rounds.length, 2, 'part of the same round')
})

test('AC179b: the gate of a fix runs the test the older run saw fail, and the fix is then pushed with nothing said', () => {
  const { w, first } = mended('ac179b-fixed')
  failsIn(w, 8, 'b::ac9_other')
  sent(w, 1)
  w.commit(code(3), 'fix(new): the job')
  gateNext(w)
  assert.match(fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').split('\n').filter((l) => l.startsWith('test ')).at(-1), /b\.rs::ac9_other/)
  assert.ok(!sent(w, 0).includes('ac9_other'))
  assert.notEqual(branch(w), first)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.deepEqual(reportOf(w).rounds.map((r) => [...r.causes].sort()), [[], ['a failed job', 'a finding']])
})

test("AC179b: an older run that ended red while the findings were mended is taken up as one still going, and a job of which the gate ran some failed tests alone is said", () => {
  const { w, first } = mended('ac179b-red')
  failsIn(w, 8, 'a::ac1_works', 'b::ac9_other')
  w.answers({ [`runs-${first}.json`]: runOf(8, 'failure') })
  assert.ok(listOf(sent(w, 1)).includes('ac9_other'))
  assert.equal(branch(w), first)
  sent(w, 0)
  assert.ok(merged(w))
})

test('AC179b: a failure the gate of the fixes has run again stops nothing, by name or among the tests of its quick check', () => {
  for (const [name, failing, planted] of [
    ['ac179b-by-name', 'a::ac1_works', {}],
    ['ac179b-quick', 'b::ac9_other', { 'check-junit/tests.tsv': 'cargo\tpinax-spec::spec b::ac9_other\t0.1\t0.1\n' }],
  ]) {
    const { w } = mended(name, { planted })
    failsIn(w, 8, failing)
    sent(w, 0)
    assert.ok(merged(w), name)
  }
})

test('AC179b: a job without a named test is said once, one said with the findings is not said again, and a run still going is not waited for', () => {
  const w = world('ac179b-unnamed', round)
  w.answers({ 'runs.json': running(8), 'jobs-8.json': { jobs: [jobOf(CHECK, 'failure'), jobOf(PACKAGE, null)] } })
  finds(w)
  assert.ok(listOf(sent(w, 1)).includes(`${CHECK} failed`), 'said with the findings')
  const first = branch(w)
  w.answers({ [`runs-${first}.json`]: running(8), 'runs.json': runOf(9, 'success') })
  fixed(w, 'R1', 2)
  w.answers({ 'jobs-8.json': { jobs: [jobOf(CHECK, 'failure'), jobOf(PACKAGE, 'failure')] } })
  const out = sent(w, 1)
  assert.ok(listOf(out).includes(`${PACKAGE} failed`), out)
  assert.ok(!out.includes(`${CHECK} failed`), `said with the findings: ${out}`)
  assert.equal(branch(w), first)
  sent(w, 0)
  assert.ok(merged(w), 'run 8 never ended')
})

test("AC179c: only a run that passed whole on the exact head lands the change, whatever the older head's run says", () => {
  const { w, first } = mended('ac179c-head', { ran: runOf(9, 'failure') })
  w.answers({ [`runs-${first}.json`]: runOf(8, 'success') })
  sent(w, 1)
  assert.notEqual(branch(w), first)
  assert.ok(!merged(w))
})

test('AC179c: a run ended by a push is no red run and no round of its own in the report', () => {
  const { w } = mended('ac179c-report')
  sent(w, 0)
  assert.ok(merged(w))
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const { ci, rounds } = reportOf(w)
  assert.deepEqual([ci.red, ci.red_heads, rounds.map((r) => r.causes)], [0, [], [[], ['a finding']]])
})

test('AC179c: the minutes a build waited on CI are counted from the push whose run answered, never from one whose run a push ended', () => {
  const w = world('ac179c-wait', round)
  const at = (minute) => new Date(Date.now() + minute * 60000).toISOString()
  const events = [
    { step: 'push', at: at(1), end: at(1), exit: 0 },
    { step: 'push', at: at(10), end: at(10), exit: 0 },
    { step: 'ci', at: at(12), end: at(15), exit: 0, ok: true, alone: true },
  ]
  fs.appendFileSync(path.join(w.records, 'events.jsonl'), events.map((e) => `${JSON.stringify(e)}\n`).join(''))
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  assert.equal(reportOf(w).usage.ci_wait_minutes, 3)
})

test("AC179d: the closing reviewer starts beside the fixes' run, waiting for none, and is given the older run's jobs that ended and the names of those that had not", async () => {
  const { w, first } = mended('ac179d-beside', { ran: running(9), planted: { 'jobs-9.json': { jobs: [jobOf(CHECK, null)] } } })
  w.answers({ 'jobs-8.json': { jobs: [jobOf(CHECK, 'success', { seconds: 150 }), jobOf(PACKAGE, null)] } })
  artifact(w, 8, CHECK, { 'cargo.xml': junit([['a::ac1_works', null]]) })
  const release = hold(w, 'closing')
  const going = begun(w, 'send')
  await going.until(() => started(w).includes('closing') && branch(w) !== first && ghCalls(w).some((c) => c.startsWith(`run list --commit ${branch(w)}`)), 'the closing reviewer beside the new run, neither run ended')
  const text = briefText(w.records, 'closing')
  const time = text.slice(text.indexOf('## The time it adds'))
  assert.ok(time.includes(`${CHECK}: 150 s`), time)
  const left = time.split('\n').find((l) => l.includes(PACKAGE)) || ''
  assert.match(left, /not ended/, time)
  assert.match(left, /health/)
  assert.doesNotMatch(left, /\d s\b/)
  release()
  w.answers({ 'runs.json': runOf(9, 'success'), 'jobs-9.json': { jobs: [jobOf(CHECK)] } })
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  assert.ok(merged(w))
})

test('what of --nix runs here is no answer of the head that was sent when the checkout changed while it ran', async () => {
  const w = world('mac-paths-moved', { at: 'pushed' })
  const release = hold(w, 'mac-paths')
  const going = begun(w, 'mac-paths')
  await going.until(() => fs.existsSync(path.join(w.fake, 'mac-paths-began')), 'it runs')
  w.write('crates/pinax-new/src/lib.rs', 'pub fn moved() {}\n')
  release()
  const { status, out } = await going.ended
  assert.equal(status, 1, out)
  assert.match(out, /nothing recorded/)
})
