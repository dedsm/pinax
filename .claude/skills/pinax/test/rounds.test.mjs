// The build loop's offline tests of what caused each round of a build, and of the time a change adds, which its closing
// reviewer is given from CI's first run of it: `scripts/dev test .claude/skills/pinax/test/rounds.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { answering } from './harness-claude.mjs'
import { RERATING, briefText, reportOf as planted, tallied, world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { CHECK, FIXED, LANE, artifact, jobOf, rebaseHere, reportOf, runOf } from './harness-ci.mjs'

const round = { config: (c) => Object.assign(c.ci, { timeout: 120, poll: 1 }) }
const LIB = 'crates/pinax-new/src/lib.rs'
const code = (n) => ({ [LIB]: `pub fn new() -> u8 {\n    ${n}\n}\n` })
const sent = (w, status) => {
  const done = w.loop('send')
  assert.equal(done.status, status, done.out + done.err)
  return done.out
}

test('AC159l: the report names what caused each round after the second: a finding, a failed job, a rebase, a new commit', () => {
  const w = world('ac159l-causes', { ...round, at: 'gated' })
  const red = (id) => w.answers({ 'runs.json': runOf(id, 'failure') })
  red(21)
  sent(w, 1)
  // The second round, of the failed job; it fails too, and its reader finds something.
  w.commit(code(2), 'fix(new): the job')
  gateNext(w)
  red(22)
  answering(w.fake, 'closing', [{ output: { findings: [{ severity: 'high', title: 'a panic', where: `${LIB}:1`, why: 'y' }] } }])
  sent(w, 1)
  // The third: the finding and the failed job, a commit each.
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', w.commit(code(3), 'fix(new): the panic')).status, 0)
  w.commit({ 'crates/pinax-new/src/two.rs': 'pub fn two() {}\n' }, 'fix(new): the job again')
  gateNext(w)
  red(23)
  sent(w, 1)
  // The fourth: the base moved, and the job's fix.
  w.land(LANE, 'feat(kernel): another lane')
  w.commit(code(4), 'fix(new): the last of the job')
  rebaseHere(w)
  gateNext(w)
  w.answers({ 'runs.json': runOf(24, 'success') })
  sent(w, 0)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const { rounds } = reportOf(w)
  assert.equal(rounds.length, 4, JSON.stringify(rounds))
  assert.deepEqual(rounds.slice(2).map((r) => [...r.causes].sort()), [['a failed job', 'a finding'], ['a failed job', 'a rebase']])
  assert.match(report.out, /4 rounds[^\n]*3: [^\n]*a finding[^\n]*4: [^\n]*a rebase/)
})

test('AC159l: a round GitHub\'s rebase of the head began is a rebase\'s, and one of a commit that answers nothing is a new commit\'s', () => {
  const w = world('ac159l-more', { ...round, at: 'pushed' })
  w.commit(FIXED, 'feat(new): one more')
  gateNext(w)
  w.answers({ 'runs.json': runOf(31, 'success') })
  // The base moves after the second head is sent, before it lands.
  assert.equal(w.loop('push').status, 0)
  w.land(LANE, 'feat(kernel): another lane')
  sent(w, 0)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.deepEqual(reportOf(w).rounds.map((r) => r.causes), [[], ['a new commit'], ['a rebase']])
})

test('AC159l: the tally sums the rounds after the second by what caused them', () => {
  const w = world('ac159l-tally')
  const landed = (story, day, rounds) => {
    const at = `2026-12-${day}T10:00:00Z`
    w.report(story, { ...planted(story, { start: at, end: at, at }), rounds: rounds.map((causes) => ({ causes })) })
  }
  landed('ST11', '11', [[], ['a failed job'], ['a finding'], ['a finding', 'a rebase']])
  landed('ST12', '12', [[], ['a new commit']])
  landed('ST13', '13', [[], ['a finding'], ['a failed job']])
  const { out, text } = tallied(w)
  assert.deepEqual(out.rounds?.causes, { 'a finding': 2, 'a failed job': 1, 'a rebase': 1 })
  assert.match(text, /rounds after the second[^\n]*3[^\n]*a finding 2/)
})

const suite = (...cases) => `<?xml version="1.0"?>\n<testsuites>\n${cases.map(([name, time]) => `<testsuite name="spec"><testcase name="${name}" classname="spec" time="${time}"/></testsuite>`).join('\n')}\n</testsuites>\n`
const ofBefore = (day, seconds) => {
  const at = `2026-12-${day}T10:00:00Z`
  const job = { name: CHECK, state: 'done', wall_seconds: seconds, cache: 'warm', cold: false, runner: 'linux x64', tests: [{ suite: 'cargo', name: 'spec a::old', seconds: 1 }] }
  return { ...planted(`ST${day}`, { start: at, end: at, at }), ci: { red: 0, runs: [{ name: 'CI', conclusion: 'success', wall_seconds: seconds, jobs: [job] }] } }
}

test("AC159i: the closing reviewer is given the tests the change adds, in all and the slowest, and each job against its median, from CI's first run of it", () => {
  const w = world('ac159i-time', { ...round, at: 'gated' })
  for (const [day, seconds] of [['10', 90], ['11', 100], ['12', 110]]) w.report(`ST${day}`, ofBefore(day, seconds))
  w.answers({ 'runs.json': runOf(41, 'failure'), 'jobs-41.json': { jobs: [jobOf(CHECK, 'failure', { seconds: 150 })] } })
  artifact(w, 41, CHECK, { 'cargo.xml': suite(['a::old', '1.0'], ['a::ac1_works', '2.5'], ['a::ac1_slow', '7.25']) })
  answering(w.fake, 'general', [{ output: { findings: [{ severity: 'low', title: 'a nit', where: `${LIB}:1`, why: 'y' }], ...RERATING } }])
  sent(w, 1)
  const general = briefText(w.records, 'general')
  assert.match(general, /dependency, a job or a step/)
  assert.doesNotMatch(general, /s wall|CPU s/, 'nothing measured')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', w.commit(code(2), 'fix(new): the nit')).status, 0)
  gateNext(w)
  // A later run is not the first.
  w.answers({ 'runs.json': runOf(42, 'success'), 'jobs-42.json': { jobs: [jobOf(CHECK, 'success', { seconds: 999 })] } })
  sent(w, 0)
  const text = briefText(w.records, 'closing')
  assert.match(text, /adds time/)
  assert.match(text, /2 tests[^\n]*9\.75 s/, 'in all')
  const [slow, less] = ['ac1_slow', 'ac1_works'].map((name) => text.indexOf(name, text.indexOf('9.75 s')))
  assert.ok(slow > 0 && slow < less, 'the slowest first')
  assert.match(text, /ac1_slow[^\n]*7\.25 s/)
  assert.ok(text.includes(`${CHECK}: 150 s`) || new RegExp(`check \\(linux, 1/4\\)[^\\n]*150 s[^\\n]*100 s`).test(text), 'the job against its median')
  assert.match(text, /150 s[^\n]*median[^\n]*100 s/)
  assert.doesNotMatch(text, /\b999(?:\.0)? s\b/)
})

test("ac233b: the closing reviewer is given a job of the loop's tests against the runs that ran them, and one that ran none against none", () => {
  const w = world('ac233b-time', { ...round, at: 'gated' })
  const [ONE, TWO, SUM, PACKAGE] = ['loop tests (linux, 1/2)', 'loop tests (linux, 2/2)', 'loop tests (linux, 1/1)', 'package (linux, nix)']
  for (const [day, seconds, ran] of [['10', 100, true], ['11', 5, false], ['12', 120, true], ['13', 6, false]]) {
    const r = ofBefore(day, 90)
    for (const name of [ONE, TWO]) r.ci.runs[0].jobs.push({ name, state: 'done', wall_seconds: seconds, cache: null, cold: null, tests: ran ? [{ suite: 'loop', name: 'gate.test.mjs', seconds: 80 }] : null })
    for (const [name, wall] of [[SUM, 4], [PACKAGE, 200]]) r.ci.runs[0].jobs.push({ name, state: 'done', wall_seconds: wall, cache: null, cold: null, tests: null })
    w.report(`ST${day}`, r)
  }
  w.answers({ 'runs.json': runOf(43, 'success'), 'jobs-43.json': { jobs: [jobOf(ONE, 'success', { seconds: 130 }), jobOf(TWO, 'success', { seconds: 7 }), jobOf(SUM, 'success', { seconds: 3 }), jobOf(PACKAGE, 'success', { seconds: 210 })] } })
  artifact(w, 43, ONE, { 'loop.xml': suite(['gate', '80']) })
  sent(w, 0)
  const text = briefText(w.records, 'closing')
  const lineFor = (name) => text.split('\n').find((l) => l.includes(`${name}: `)) || ''
  assert.match(lineFor(ONE), /130 s[^\n]*median[^\n]*2 warm runs[^\n]*110 s/)
  assert.match(lineFor(TWO), /7 s[^\n]*ran no test/)
  assert.doesNotMatch(lineFor(TWO), /median/)
  // Those that run none in any run keep theirs.
  assert.match(lineFor(SUM), /3 s[^\n]*median[^\n]*4 warm runs[^\n]*4 s/)
  assert.match(lineFor(PACKAGE), /210 s[^\n]*median[^\n]*4 warm runs[^\n]*200 s/)
})
