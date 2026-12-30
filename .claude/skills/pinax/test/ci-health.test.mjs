// The build loop's offline tests of CI's health (ST69, ST102): the tally sets each landed build's CI beside it, and health
// flags a slow run, a job past its own median and a loop share past every other job, naming a cold run and the ceiling's
// target. `scripts/dev test .claude/skills/pinax/test/ci-health.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, LOOP, RED, world, reportOf, lineOf, pushStory, reviewBy } from './harness.mjs'

// A landed build's report with its CI as the ci step recorded it and its full check's phases as its gate did.
// Given `coldJobs`, each job's cache is named, cold for those it lists; without, a job's cache is not named, as in a
// report from before the ci step named each job's.
const timed = (story, minute, { wall, jobs = {}, cold = false, coldJobs = null, phases = null, kind = null }) => {
  const r = reportOf(story, { dollars: 10, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z`, at: `2026-12-01T10:${minute}:40Z` })
  const named = (name) => (coldJobs ? { cold: coldJobs.includes(name) } : {})
  r.ci = { red: 0, cold, ...(kind ? { class: kind } : {}), runs: [{ name: 'ci', wall_seconds: wall, jobs: Object.entries(jobs).map(([name, seconds]) => ({ name, wall_seconds: seconds, ...named(name) })) }] }
  if (phases) r.suite = [{ commit: 'a'.repeat(40), wall_seconds: 100, phases: Object.entries(phases).map(([name, seconds]) => ({ name, seconds })) }]
  return r
}
const JOBS = { 'check (linux, nix)': 140, 'package (macos, nix)': 150, 'loop tests (macos, 1/2)': 110 }
const CI_HEALTH = { baseline: { seconds: 160, provisional: true, at: '2026-12-19', builds: ['ST68'], from: "ST68's warm run" }, settle: 5, threshold: 1.25, ceiling: 180, last: 5 }

test('the tally sets CI and the check\'s phases beside each build, and health flags a slow run, a job past its own median and a loop share past every other job', () => {
  const w = world('ci-health', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  // A report written before CI was recorded: read as recording none.
  w.report('ST09', reportOf('ST09', { dollars: 10, start: '2026-12-01T09:59:00Z', end: '2026-12-01T09:59:30Z', at: '2026-12-01T09:59:40Z' }))
  ;[150, 160, 170, 160, 160].forEach((wall, i) => w.report(`ST1${i}`, timed(`ST1${i}`, `0${i}`, { wall, jobs: JOBS })))
  // The latest: its run past 125% of the baseline (the median of the five warm runs before it, 160 s), a job past 125%
  // of its own median (150 s), and a loop share longer than every other job.
  w.report('ST15', timed('ST15', '05', { wall: 210, jobs: { 'check (linux, nix)': 140, 'package (macos, nix)': 190, 'loop tests (macos, 1/2)': 200 }, phases: { formatting: 1, clippy: 30, tests: 60 } }))

  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const builds = JSON.parse(tally.out).ci?.builds || []
  const old = builds.find((b) => b.story === 'ST09')
  assert.ok(old && old.recorded === false, `a report from before records no CI: ${JSON.stringify(old)}`)
  const last = builds.find((b) => b.story === 'ST15') || {}
  assert.equal(last.run, 210)
  assert.deepEqual(last.longest, { name: 'loop tests (macos, 1/2)', seconds: 200 })
  assert.deepEqual(last.jobs, [
    { name: 'check (linux, nix)', seconds: 140 },
    { name: 'package (macos, nix)', seconds: 190 },
    { name: 'loop tests (macos, 1/2)', seconds: 200 },
  ])
  assert.deepEqual(last.phases, [
    { name: 'formatting', seconds: 1 },
    { name: 'clippy', seconds: 30 },
    { name: 'tests', seconds: 60 },
  ])
  lineOf(tally.err, 'CI', 'ST15', '210 s')

  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  const ci = JSON.parse(health.out).ci || {}
  assert.equal(ci.baseline?.seconds, 160, 'the median of the last warm runs before it')
  assert.equal(ci.baseline?.provisional, false)
  assert.deepEqual((ci.flags || []).map((f) => f.kind).sort(), ['job', 'loop', 'run'])
  const text = w.loop('health').out
  const line = lineOf(text, 'CI', 'ST15')
  for (const x of ['210 s', 'baseline 160 s', 'package (macos, nix) 190 s', 'loop tests (macos, 1/2) 200 s']) assert.ok(line.includes(x), `${x} in ${line}`)

  // A cold-cache run after it: named, and left out of the baseline and the flags.
  w.report('ST16', timed('ST16', '06', { wall: 330, cold: true, jobs: { 'check (linux, nix)': 250, 'package (macos, nix)': 150 } }))
  const after = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.deepEqual(after.flags, [], 'a cold run is never flagged')
  assert.equal(after.cold, 'ST16')
  assert.equal(after.baseline?.seconds, 160, 'the cold run is out of the baseline')
  lineOf(w.loop('health').out, 'CI', 'ST16', 'cold')
})

test('health flags a warm job past its own median even in a run where another job was cold, and never the cold one', () => {
  const w = world('ci-health-job-cold', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  ;[150, 160, 170, 160, 160].forEach((wall, i) => w.report(`ST1${i}`, timed(`ST1${i}`, `0${i}`, { wall, jobs: JOBS })))
  // The Linux check rebuilt its dependencies (cold, 250 s); the macOS package job, warm, took 190 s, past 125% of its median, 150 s.
  const jobs = { 'check (linux, nix)': 250, 'package (macos, nix)': 190, 'loop tests (macos, 1/2)': 110 }
  w.report('ST15', timed('ST15', '05', { wall: 260, cold: true, coldJobs: ['check (linux, nix)'], jobs }))
  const ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.deepEqual((ci.flags || []).map((f) => [f.kind, f.name]), [['job', 'package (macos, nix)']], JSON.stringify(ci.flags))
  assert.equal(ci.cold, 'ST15')
  assert.equal(ci.baseline?.seconds, 160, 'a run with a cold job is out of the baseline')
  const line = lineOf(w.loop('health').out, 'CI', 'ST15')
  for (const x of ['cold', 'check (linux, nix)', 'package (macos, nix) 190 s']) assert.ok(line.includes(x), `${x} in ${line}`)
})

const PACKAGE = 'package (macos, nix)'
const LINUX = 'check (linux, nix)'

test("ac102a: health flags a warm job past its own median by the CI threshold, naming it, its time and its median, and not a job that did not slow", () => {
  // A threshold other than the default, to show the config's is read.
  const w = world('ci-job-median', { config: (c) => Object.assign(c.health, { ci: { ...CI_HEALTH, threshold: 1.5 } }) })
  // Six old runs of the package job at 400 s (a median over every run is 400 s, over the last ten 275 s), then the five
  // the median counts at 150 s, then three cold runs at 400 s, which no median counts. The Linux check runs 280 s every
  // time, past the old 180 s ceiling, and never slows.
  const history = [...Array(6).fill([400, false]), ...Array(5).fill([150, false]), ...Array(3).fill([400, true])]
  history.forEach(([pkg, cold], i) => {
    const story = `ST${10 + i}`
    w.report(story, timed(story, String(i).padStart(2, '0'), { wall: 300, coldJobs: cold ? [PACKAGE] : [], jobs: { [LINUX]: 280, [PACKAGE]: pkg } }))
  })
  w.report('ST30', timed('ST30', '30', { wall: 300, jobs: { [LINUX]: 285, [PACKAGE]: 230 } }))
  const ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  const jobs = (ci.flags || []).filter((f) => f.kind === 'job')
  assert.equal(jobs.length, 1, JSON.stringify(ci.flags))
  assert.equal(jobs[0].name, PACKAGE)
  assert.equal(jobs[0].seconds, 230)
  assert.equal(jobs[0].median, 150, 'the median of its last five warm runs')
  const line = lineOf(w.loop('health').out, 'CI', 'ST30')
  for (const x of [`${PACKAGE} 230 s`, 'median 150 s']) assert.ok(line.includes(x), `${x} in ${line}`)
  assert.ok(!/check \(linux, nix\) 28\d s past/.test(line), `a job that did not slow is not flagged: ${line}`)
  // Just under the threshold (225 s) it is not past it. The runs now counted are the last five warm ones before it.
  w.report('ST31', timed('ST31', '31', { wall: 300, jobs: { [LINUX]: 280, [PACKAGE]: 150 } }))
  w.report('ST32', timed('ST32', '32', { wall: 300, jobs: { [LINUX]: 280, [PACKAGE]: 224 } }))
  assert.deepEqual((JSON.parse(w.loop('health', '--json').out).ci || {}).flags, [], 'under the threshold, however long it runs')
})

test('ac102b: a job with fewer warm runs than the config counts is set against none, and health says so', () => {
  // The count a median needs is `last`, not `settle`.
  const w = world('ci-job-few', { config: (c) => Object.assign(c.health, { ci: { ...CI_HEALTH, settle: 2, last: 5 } }) })
  // The package job joined five builds ago: 3 warm runs of the 5 a median counts, and 2 cold ones, which are not counted.
  ;[0, 1].forEach((i) => w.report(`ST1${i}`, timed(`ST1${i}`, `0${i}`, { wall: 150, jobs: { [LINUX]: 140 } })))
  ;[2, 3, 4].forEach((i) => w.report(`ST1${i}`, timed(`ST1${i}`, `0${i}`, { wall: 150, jobs: { [LINUX]: 140, [PACKAGE]: 120 } })))
  ;[5, 6].forEach((i) => w.report(`ST1${i}`, timed(`ST1${i}`, `0${i}`, { wall: 150, coldJobs: [PACKAGE], jobs: { [LINUX]: 140, [PACKAGE]: 400 } })))
  w.report('ST17', timed('ST17', '07', { wall: 150, jobs: { [LINUX]: 140, [PACKAGE]: 400 } }))
  const ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.deepEqual(ci.flags, [], 'set against none, it is flagged by nothing')
  assert.deepEqual(ci.unmeasured, [{ name: PACKAGE, runs: 3 }], JSON.stringify(ci.unmeasured))
  const line = lineOf(w.loop('health').out, 'CI', 'ST17')
  for (const x of ['no median yet', PACKAGE, '3 of 5 warm runs']) assert.ok(line.includes(x), `${x} in ${line}`)
})

test("ac102c: health prints the ceiling once a run as the target, with the longest job's gap to it, and flags nothing by it", () => {
  // A ceiling other than the default, to show the config's is read.
  const w = world('ci-ceiling-target', { config: (c) => Object.assign(c.health, { ci: { ...CI_HEALTH, ceiling: 200 } }) })
  // No job has a history: the longest runs 255 s, 55 s over the 200 s target, and nothing is flagged.
  w.report('ST10', timed('ST10', '00', { wall: 160, jobs: { [LINUX]: 255, [PACKAGE]: 120 } }))
  let ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.deepEqual(ci.flags, [])
  assert.equal(ci.ceiling, 200)
  assert.equal(ci.gap, 55)
  let text = w.loop('health').out
  const line = lineOf(text, 'CI', 'ST10', 'target 200 s')
  assert.ok(line.includes('55 s over'), line)
  assert.equal(text.split('target 200 s').length - 1, 1, `the target is printed once: ${text}`)
  // A run whose longest job is under it: the gap the other way.
  w.report('ST11', timed('ST11', '01', { wall: 150, jobs: { [LINUX]: 150, [PACKAGE]: 120 } }))
  ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.equal(ci.gap, -50)
  text = w.loop('health').out
  assert.ok(lineOf(text, 'CI', 'ST11', 'target 200 s').includes('50 s under'), text)
  assert.equal(text.split('target 200 s').length - 1, 1, `the target is printed once: ${text}`)
})

test('a cold run before the latest is left out of the CI baseline', () => {
  const w = world('ci-cold-baseline', { config: (c) => Object.assign(c.health, { ci: { ...CI_HEALTH, settle: 2, last: 5 } }) })
  w.report('ST10', timed('ST10', '00', { wall: 100, jobs: JOBS }))
  w.report('ST11', timed('ST11', '01', { wall: 100, jobs: JOBS }))
  for (const [i, story] of ['ST12', 'ST13', 'ST14'].entries()) w.report(story, timed(story, `0${i + 2}`, { wall: 400, cold: true, jobs: JOBS }))
  w.report('ST15', timed('ST15', '05', { wall: 110, jobs: JOBS }))
  // The warm runs before the latest, ST10 and ST11: 100 s; with the cold runs counted it would be 400 s.
  const ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.equal(ci.baseline?.seconds, 100, JSON.stringify(ci.baseline))
  assert.deepEqual(ci.baseline?.builds, ['ST10', 'ST11'])
})

test("health's CI baseline is the config's, with its date, until enough warm runs set it, and the checkout's config records it so", () => {
  const w = world('ci-baseline', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  w.report('ST10', timed('ST10', '00', { wall: 150, jobs: JOBS }))
  const ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.equal(ci.baseline?.seconds, 160)
  assert.equal(ci.baseline?.provisional, true)
  assert.deepEqual(ci.flags, [])
  lineOf(w.loop('health').out, 'CI baseline', '160 s', 'provisional', '2026-12-19')

  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  const own = cfg.health.ci || {}
  assert.match(String(own.baseline?.at), /^\d{4}-\d{2}-\d{2}$/, "the CI baseline names its date")
  assert.ok(Number.isFinite(own.baseline?.seconds) && Number.isFinite(own.threshold) && Number.isFinite(own.ceiling), JSON.stringify(own))
})

const LOOP_SHARE = 'loop tests (macos, 1/2)'

test("ac108d: health sets a CI run of the loop's own files alone only against runs of its class, and no other run against them", () => {
  const w = world('ci-health-class', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  // Five runs of every check, from reports kept before the class was recorded (read as every check's), then five of the
  // loop's own files alone, whose check jobs end in seconds.
  const full = { [LINUX]: 280, [PACKAGE]: 150, [LOOP_SHARE]: 110 }
  // As they ran on the loop's own builds: the loop shares longer than the package jobs, the run's longest by design.
  const own = { [LINUX]: 8, [PACKAGE]: 100, [LOOP_SHARE]: 200 }
  ;[0, 1, 2, 3, 4].forEach((i) => w.report(`ST1${i}`, timed(`ST1${i}`, `1${i}`, { wall: 300, jobs: full })))
  ;[5, 6, 7, 8, 9].forEach((i) => w.report(`ST1${i}`, timed(`ST1${i}`, `1${i}`, { wall: 160, jobs: own, kind: 'loop' })))
  // The latest of its class at 170 s: set against its class's median, 160 s, never the full runs' 300 s.
  w.report('ST20', timed('ST20', '20', { wall: 170, jobs: own, kind: 'loop' }))
  let ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.equal(ci.baseline?.seconds, 160, JSON.stringify(ci.baseline))
  assert.deepEqual(ci.baseline?.builds, ['ST15', 'ST16', 'ST17', 'ST18', 'ST19'])
  assert.deepEqual(ci.flags, [])
  const line = lineOf(w.loop('health').out, 'CI', 'ST20')
  assert.ok(line.includes("the loop's own files alone"), `the run's class named: ${line}`)
  // Past 125% of its class's median, flagged.
  w.report('ST21', timed('ST21', '21', { wall: 210, jobs: own, kind: 'loop' }))
  ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.deepEqual((ci.flags || []).map((f) => f.kind), ['run'], JSON.stringify(ci.flags))
  // Its loop share past its own median among its class's runs (200 s): flagged as any job, never as longer than the
  // check jobs, which end in seconds.
  w.report('ST24', timed('ST24', '22', { wall: 300, jobs: { ...own, [LOOP_SHARE]: 290 }, kind: 'loop' }))
  ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.deepEqual((ci.flags || []).map((f) => [f.kind, f.name, f.median]).filter((f) => f[0] !== 'run'), [['job', LOOP_SHARE, 200]], JSON.stringify(ci.flags))
  // A run of every check after them: set against the full runs alone, its check job against its own median among them
  // (280 s), never the 8 s it took on the loop's own files.
  w.report('ST25', timed('ST25', '25', { wall: 310, jobs: { ...full, [LINUX]: 285 }, kind: 'all' }))
  ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.equal(ci.baseline?.seconds, 300, JSON.stringify(ci.baseline))
  assert.deepEqual(ci.baseline?.builds, ['ST10', 'ST11', 'ST12', 'ST13', 'ST14'], 'the reports without a class, read as runs of every check')
  assert.deepEqual(ci.flags, [], JSON.stringify(ci.flags))
  assert.deepEqual(ci.unmeasured, [], 'each job set against its median among them')
  // Its check job slowed past its median among the runs of every check (280 s): flagged.
  w.report('ST26', timed('ST26', '26', { wall: 310, jobs: { ...full, [LINUX]: 360 }, kind: 'all' }))
  ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.deepEqual((ci.flags || []).map((f) => [f.kind, f.name, f.median]), [['job', LINUX, 280]], JSON.stringify(ci.flags))
  // A run of the class with no run of it before is set against no baseline: the config's is the full runs'.
  const first = world('ci-health-class-first', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  ;[0, 1].forEach((i) => first.report(`ST1${i}`, timed(`ST1${i}`, `1${i}`, { wall: 150, jobs: full })))
  first.report('ST12', timed('ST12', '12', { wall: 260, jobs: own, kind: 'loop' }))
  ci = JSON.parse(first.loop('health', '--json').out).ci || {}
  assert.equal(ci.baseline, null, JSON.stringify(ci.baseline))
  assert.deepEqual(ci.flags, [], JSON.stringify(ci.flags))
})

test("ac108d: the report records the class of the change CI ran on, from its net change", () => {
  const T = (s) => new Date(Date.parse('2026-12-19T10:00:00Z') + s * 1000).toISOString()
  const answers = {
    'runs.json': [{ databaseId: 21, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/21', createdAt: T(0), startedAt: T(2), updatedAt: T(170) }],
    'jobs-21.json': { jobs: [{ name: LINUX, status: 'completed', conclusion: 'success', startedAt: T(5), completedAt: T(145), steps: [] }] },
  }
  const classOf = (w, story = pushStory) => {
    story(w)
    w.answers(answers)
    for (const step of ['ci', 'land']) {
      const done = w.loop(step)
      assert.equal(done.status, 0, `${step}: ${done.out}${done.err}`)
    }
    assert.equal(w.loop('report', '--status', 'landed').status, 0)
    return JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).ci?.class
  }
  assert.equal(classOf(world('ci-class-all')), 'all', 'a story that touches a crate')
  // The story's files (its test, its crate file, its epic) declared the loop's own: a change of that class.
  const own = { config: (c) => Object.assign(c, { loopOwn: ['tests/tests/a.rs', 'crates/pinax-new/**', 'docs/design/epics/ep01-a.md'] }) }
  assert.equal(classOf(world('ci-class-loop', own)), 'loop')
  // A crate file outside the class added and removed again on the way: none of the net change CI ran on.
  const restored = (w) => {
    assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
    w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
    w.answers({ 'junit.xml': RED, 'test.exit': '100' })
    assert.equal(w.loop('red').status, 0)
    w.answers({ 'test.exit': '0' })
    reviewBy(w, w.records, 'tests', 't1')
    w.commit({ 'crates/pinax-other/src/lib.rs': 'pub fn other() {}\n' }, 'feat(other): a try')
    w.sh(['git', 'rm', '-q', 'crates/pinax-other/src/lib.rs'])
    w.sh(['git', 'commit', '-q', '-m', 'revert(other): the try undone', '-m', 'Why.', '-m', 'Story: ST01'])
    w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
    assert.equal(w.loop('gate').status, 0)
    reviewBy(w, w.records, 'general', 'a1')
    reviewBy(w, w.records, 'closing', 'c1')
    assert.equal(w.loop('push').status, 0)
  }
  assert.equal(classOf(world('ci-class-restored', own), restored), 'loop')
})

test("ac233b: a job of the check's or the loop's tests that ran none enters no median and is set against none, and a job that runs none by its nature is judged as ever", () => {
  const w = world('ci-health-idle', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  const [CHECK, SHARE, SUM] = ['check (linux, 1/2)', 'loop tests (linux, 1/2)', 'loop tests (linux, 1/1)']
  let k = 9
  // A run whose jobs say which tests they ran, as the ci step records them: none, for one with no report of any.
  const landed = (seconds, { ran = true, pkg = 150, sum = 4, check = 280 } = {}) => {
    k += 1
    const r = timed(`ST${k}`, String(k), { wall: 300, jobs: { [CHECK]: check, [PACKAGE]: pkg, [SHARE]: seconds, [SUM]: sum } })
    const tests = { [CHECK]: check > 10 ? [{ suite: 'cargo', name: 'a one', seconds: 1 }] : null, [SHARE]: ran ? [{ suite: 'loop', name: 'gate.test.mjs', seconds: 90 }] : null }
    for (const j of r.ci.runs[0].jobs) j.tests = tests[j.name] || null
    w.report(`ST${k}`, r)
  }
  const judged = (...run) => {
    landed(...run)
    const said = w.loop('health', '--json')
    const { flags, unmeasured } = JSON.parse(said.out).ci
    return { flags: flags.map((f) => [f.kind, f.name, f.median]), unmeasured, line: lineOf(said.err, 'CI', `ST${k}`) }
  }
  // As many that ran none as ran them, in turn: one median of both would be 57 s.
  for (let i = 0; i < 4; i++) {
    landed(110)
    landed(5, { ran: false })
  }
  // Four runs that ran them: a run that ran none is no fifth.
  assert.deepEqual(judged(112).unmeasured, [{ name: SHARE, runs: 4 }])
  assert.deepEqual(judged(120).flags, [], 'an ordinary run of them')
  assert.deepEqual(judged(160).flags, [['job', SHARE, 110]])
  // One that ran none, slow to start, past its median and every other job: set against none, and not for want of runs.
  const idle = judged(290, { ran: false })
  assert.deepEqual([idle.flags, idle.unmeasured], [[], []])
  assert.doesNotMatch(idle.line, /no median yet/)
  // The package, and the job that passes when both shares did, run no test in any run.
  assert.deepEqual(judged(110, { pkg: 230, sum: 9 }).flags, [['job', PACKAGE, 150], ['job', SUM, 4]])
  // A share of the check is there for tests as well: three runs that ran none leave its median what it was.
  for (let i = 0; i < 3; i++) landed(110, { check: 5 })
  assert.deepEqual(judged(110, { check: 9 }).flags.filter(([, name]) => name === CHECK), [])
  assert.deepEqual(judged(110, { check: 360 }).flags, [['job', CHECK, 280]])
})

test('ac160b: health and the tally read a report that holds a run with late answers, whose jobs and checks took what they took', () => {
  const w = world('late-health', { config: (c) => Object.assign(c.health, { ci: { baseline: null, settle: 5, threshold: 1.25, ceiling: 180, last: 5 } }) })
  const job = 'check (linux, 1/2)'
  const landed = (story, minute, seconds, late = null) => {
    const r = reportOf(story, { dollars: 10, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z`, at: `2026-12-01T10:${minute}:40Z` })
    r.ci = { red: 0, cold: false, runs: [{ name: 'ci', wall_seconds: seconds + 10, jobs: [{ name: job, wall_seconds: seconds, cold: false, ...(late ? { late } : {}) }, { name: 'package (linux, nix)', wall_seconds: 90, cold: false }] }] }
    r.suite = [{ commit: 'a'.repeat(40), wall_seconds: 300, ...(late ? { late } : {}) }]
    w.report(story, r)
  }
  for (let i = 0; i < 5; i++) landed(`ST1${i}`, `0${i}`, 150)
  landed('ST15', '05', 250, { seconds: 95, cpu: 60 })
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  assert.deepEqual(JSON.parse(health.out).ci.flags.map((f) => f.kind).sort(), ['job', 'run'], 'a job is set against its median by its wall, whole')
  const said = w.loop('health').out
  lineOf(said, 'CI of ST15', 'run 260 s', `${job} 250 s`)
  assert.doesNotMatch(said, /late answers/)
  const tally = w.loop('tally', '--json')
  const { ci, reads } = JSON.parse(tally.out)
  assert.deepEqual(ci.builds.at(-1).longest, { name: job, seconds: 250, cold: false })
  assert.equal(reads.full_checks.minutes, 30, 'six checks of 5 minutes, the late run in its own')
  assert.ok(!('late' in reads.full_checks))
  assert.doesNotMatch(tally.err, /late answers/)
})

test('ac176g: health judges a run of CI against runs of as many Linux shares alone, and has no baseline for them until five warm ones', () => {
  const w = world('ci-health-shares', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  const LINUX_PACKAGE = 'package (linux, nix)'
  const of = (n, seconds, pkg = 90) => ({ ...Object.fromEntries(Array.from({ length: n }, (_, i) => [`check (linux, ${i + 1}/${n})`, seconds])), [LINUX]: 3, [LINUX_PACKAGE]: pkg })
  let k = 9
  const landed = (n, wall, more = {}) => {
    k += 1
    w.report(`ST${k}`, timed(`ST${k}`, String(k), { wall, jobs: of(n, wall - 10, more.pkg), ...(more.cold ? { cold: true } : {}) }))
    const text = w.loop('health').out
    return { ...(JSON.parse(w.loop('health', '--json').out).ci || {}), text }
  }
  for (let i = 0; i < 6; i++) landed(4, 340)
  // The first five of six shares, the slow one among them past the four's median and the config's baseline, whose run was one
  // of another number, and its package job past its median among the four's.
  let ci
  for (const [i, wall] of [500, 246, 250, 240, 246].entries()) {
    ci = landed(6, wall, { pkg: i === 0 ? 300 : 90 })
    assert.equal(ci.baseline, null, JSON.stringify(ci.baseline))
    assert.deepEqual(ci.flags, [])
    const line = lineOf(ci.text, 'CI baseline', 'none')
    for (const x of ['6 Linux shares', `${i} of 5 warm runs`]) assert.ok(line.includes(x), `${x} in ${line}`)
    // A cold run counts toward none.
    if (i === 2) assert.equal(landed(6, 519, { cold: true }).baseline, null)
  }
  // Five warm ones recorded: their median, 246 s, which 320 s is past and the four's 340 s would have hidden.
  ci = landed(6, 320)
  assert.equal(ci.baseline?.seconds, 246, JSON.stringify(ci.baseline))
  assert.equal(ci.baseline.builds.length, 5)
  assert.ok(ci.flags.some((f) => f.kind === 'run'), JSON.stringify(ci.flags))
  // A run of four after them is set against the four's.
  ci = landed(4, 345)
  assert.equal(ci.baseline?.seconds, 340)
  assert.deepEqual(ci.flags, [])
})

test("ac176g: the config's own baseline, a run of two Linux shares, stands for no other number of them, and a loop share longer than every other job is flagged with no baseline", () => {
  const own = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')).health.ci
  const judged = (n, more = {}) => {
    const w = world(`ci-health-shares-config-${n}`, { config: (c) => Object.assign(c.health, { ci: own }) })
    const jobs = { ...Object.fromEntries(Array.from({ length: n }, (_, i) => [`check (linux, ${i + 1}/${n})`, 230])), ...more }
    w.report('ST10', timed('ST10', '10', { wall: own.baseline.seconds * 2, jobs }))
    return JSON.parse(w.loop('health', '--json').out).ci
  }
  const two = judged(2)
  assert.equal(two.baseline?.seconds, own.baseline.seconds)
  assert.deepEqual(two.flags.map((f) => f.kind), ['run'])
  // Set against the run's own other jobs, not against another run: it needs no baseline.
  const six = judged(6, { 'loop tests (linux, 1/1)': 300 })
  assert.equal(six.baseline, null)
  assert.deepEqual(six.flags.map((f) => f.kind), ['loop'])
})
