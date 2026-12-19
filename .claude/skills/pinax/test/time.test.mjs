// The build loop's offline tests of CI's and the check's time (ST69): what the ci step records of each run and job,
// the report keeps, the gate records of the full check's phases, the tally and health set beside each build, and the
// general reviewer is asked. `scripts/dev test .claude/skills/pinax/test/time.test.mjs`, and every file of the folder
// in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, world, pushStory, reportOf, builtToGate, briefOf, lineOf } from './harness.mjs'

const T0 = Date.parse('2026-12-19T10:00:00Z')
const t = (s) => new Date(T0 + s * 1000).toISOString()
const step = { name: 'a step', number: 1, status: 'completed', conclusion: 'success' }
// A job of a run as `gh run view --json jobs` gives it, done, from `from` s to `to` s after T0.
const job = (name, from, to) => ({ name, status: 'completed', conclusion: 'success', startedAt: t(from), completedAt: t(to), steps: [step] })
const readJson = (file) => JSON.parse(fs.readFileSync(file, 'utf8'))

test("ci records each run's wall and each job's name, start, end and wall, and the report keeps them", () => {
  const w = world('ci-time')
  pushStory(w)
  w.answers({
    'runs.json': [{ databaseId: 21, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/21', createdAt: t(0), startedAt: t(2), updatedAt: t(170) }],
    'jobs-21.json': { jobs: [job('check (linux, nix)', 5, 145), job('package (macos, nix)', 4, 160), job('loop tests (macos, 1/2)', 6, 126)] },
  })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  const record = readJson(path.join(w.records, 'ci.json'))
  const run = record.runs?.[0] || {}
  // From the run's start to its last job's end.
  assert.equal(run.wall_seconds, 158, JSON.stringify(run))
  assert.deepEqual(
    (run.jobs || []).map((j) => [j.name, j.started, j.ended, j.wall_seconds]),
    [
      ['check (linux, nix)', t(5), t(145), 140],
      ['package (macos, nix)', t(4), t(160), 156],
      ['loop tests (macos, 1/2)', t(6), t(126), 120],
    ],
  )
  assert.equal(record.cache?.cold, false, 'no lockfile, manifest or toolchain changed since the base: the cache was warm')
  assert.match(ci.out, /ci: success https:\/\/ci\/21, 158 s, cache warm/)
  assert.match(ci.out, /package \(macos, nix\): done success, 156 s/)

  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const kept = readJson(path.join(w.records, 'report.json')).ci || {}
  assert.equal(kept.cold, false)
  assert.deepEqual(
    (kept.runs || []).map((r) => [r.name, r.wall_seconds, (r.jobs || []).map((j) => [j.name, j.wall_seconds])]),
    [['ci', 158, [['check (linux, nix)', 140], ['package (macos, nix)', 156], ['loop tests (macos, 1/2)', 120]]]],
  )
})

test("ci names a run whose compile cache was cold: the lockfile, a manifest or the toolchain changed since the base", () => {
  const w = world('ci-cold')
  // A fixture's manifest is no workspace member's: the cache's key never reads it.
  pushStory(w, { extra: { 'Cargo.lock': '# a new dependency\n', 'crates/pinax-new/Cargo.toml': '[package]\nname = "pinax-new"\n', 'tests/fixtures/archcheck/x/Cargo.toml': '[package]\nname = "x"\n' } })
  w.answers({
    'runs.json': [{ databaseId: 22, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/22', startedAt: t(0), updatedAt: t(300) }],
    'jobs-22.json': { jobs: [job('check (linux, nix)', 1, 290)] },
  })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  const record = readJson(path.join(w.records, 'ci.json'))
  assert.equal(record.cache?.cold, true)
  assert.deepEqual(record.cache?.changed, ['Cargo.lock', 'crates/pinax-new/Cargo.toml'])
  assert.match(ci.out, /cache cold \(Cargo\.lock, crates\/pinax-new\/Cargo\.toml changed\)/)
})

// CI's Nix jobs take the crates' dependencies from a binary cache (ST70), built in a derivation nix/package.nix declares:
// a change to it or to the flake, which hands it crane, builds them again, as a new lockfile does, while a change to
// the workflow alone leaves the run warm.
test("ci names a run cold when the package's recipe or the flake changed, the dependencies' derivation built again", () => {
  const w = world('ci-cold-nix')
  pushStory(w, { extra: { 'nix/package.nix': '{ }: { }\n', 'flake.nix': '{ }\n', '.github/workflows/ci.yml': 'name: ci\n' } })
  w.answers({
    'runs.json': [{ databaseId: 23, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/23', startedAt: t(0), updatedAt: t(220) }],
    'jobs-23.json': { jobs: [job('package (macos, nix)', 1, 220)] },
  })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  const record = readJson(path.join(w.records, 'ci.json'))
  assert.equal(record.cache?.cold, true)
  assert.deepEqual(record.cache?.changed, ['flake.nix', 'nix/package.nix'])
  assert.match(ci.out, /cache cold \(flake\.nix, nix\/package\.nix changed\)/)
})

// A landed build's report with its CI as the ci step recorded it and its full check's phases as its gate did.
const timed = (story, minute, { wall, jobs = {}, cold = false, phases = null }) => {
  const r = reportOf(story, { dollars: 10, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z`, at: `2026-12-01T10:${minute}:40Z` })
  r.ci = { red: 0, cold, runs: [{ name: 'ci', wall_seconds: wall, jobs: Object.entries(jobs).map(([name, seconds]) => ({ name, wall_seconds: seconds })) }] }
  if (phases) r.suite = [{ commit: 'a'.repeat(40), wall_seconds: 100, phases: Object.entries(phases).map(([name, seconds]) => ({ name, seconds })) }]
  return r
}
const JOBS = { 'check (linux, nix)': 140, 'package (macos, nix)': 150, 'loop tests (macos, 1/2)': 110 }
const CI_HEALTH = { baseline: { seconds: 160, provisional: true, at: '2026-12-19', builds: ['ST68'], from: "ST68's warm run" }, settle: 5, threshold: 1.25, ceiling: 180, last: 10 }

test('the tally sets CI and the check\'s phases beside each build, and health flags a slow run, a job past its ceiling and a loop share past every other job', () => {
  const w = world('ci-health', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  // A report written before CI was recorded: read as recording none.
  w.report('ST09', reportOf('ST09', { dollars: 10, start: '2026-12-01T09:59:00Z', end: '2026-12-01T09:59:30Z', at: '2026-12-01T09:59:40Z' }))
  ;[150, 160, 170, 160, 160].forEach((wall, i) => w.report(`ST1${i}`, timed(`ST1${i}`, `0${i}`, { wall, jobs: JOBS })))
  // The latest: its run past 125% of the baseline (the median of the five warm runs before it, 160 s), a job past the
  // 180 s ceiling, and a loop share longer than every other job.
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

// A build's full check, as the check writes its phases' times: each phase with its start and end, in seconds.
const PHASES = [
  ['formatting', 1000, 1001],
  ['clippy', 1001, 1031.5],
  ['build', 1031.5, 1040],
  ['tests', 1040, 1108],
  ['doctests', 1108, 1110],
  ['scripts/check.d/loop', 1000.25, 1050.75],
]
const plantPhases = (w) => {
  fs.mkdirSync(path.join(w.fake, 'check-junit'), { recursive: true })
  fs.writeFileSync(path.join(w.fake, 'check-junit', 'phases.tsv'), PHASES.map((p) => `${p.join('\t')}\n`).join(''))
}
// The base's last gated build: a landed story whose report keeps its full check's phases, its head in the base. And
// one landed later from another checkout, its head not in this change's base: never the one compared.
const landedBefore = (w) => {
  const r = reportOf('ST00', { dollars: 10, start: '2026-12-18T10:00:00Z', end: '2026-12-18T10:30:00Z', at: '2026-12-18T10:31:00Z' })
  r.head = w.sh(['git', 'rev-parse', 'origin/main'])
  r.suite = [{ commit: 'b'.repeat(40), wall_seconds: 120, phases: [{ name: 'formatting', seconds: 1 }, { name: 'clippy', seconds: 30 }, { name: 'build', seconds: 8 }, { name: 'tests', seconds: 40 }, { name: 'scripts/check.d/loop', seconds: 50 }] }]
  w.report('ST00', r)
  const elsewhere = reportOf('ST02', { dollars: 10, start: '2026-12-18T11:00:00Z', end: '2026-12-18T11:30:00Z', at: '2026-12-18T11:31:00Z' })
  elsewhere.head = 'c'.repeat(40)
  elsewhere.suite = [{ commit: 'c'.repeat(40), wall_seconds: 60, phases: [{ name: 'tests', seconds: 10 }] }]
  w.report('ST02', elsewhere)
}

test("the gate records the full check's wall per phase, and names each phase grown past the threshold against the base's last gated build", () => {
  const w = world('gate-phases', { config: (c) => Object.assign(c, { checkTime: { threshold: 1.25, least: 5 } }) })
  landedBefore(w)
  plantPhases(w)
  builtToGate(w)
  const tip = w.sh(['git', 'rev-parse', 'HEAD'])
  const gate = readJson(path.join(w.records, `gate-${tip}.json`))
  assert.deepEqual(gate.suite?.phases, [
    { name: 'formatting', seconds: 1 },
    { name: 'clippy', seconds: 30.5 },
    { name: 'build', seconds: 8.5 },
    { name: 'tests', seconds: 68 },
    { name: 'doctests', seconds: 2 },
    { name: 'scripts/check.d/loop', seconds: 50.5 },
  ])
  // tests went from 40 s to 68 s: past 125% and by 5 s or more. clippy's and the loop's few tenths are not; doctests
  // has no phase before it to grow from.
  assert.equal(gate.suite?.against, 'ST00')
  assert.deepEqual(gate.suite?.grew, [{ name: 'tests', seconds: 68, before: 40 }])
  const again = w.loop('gate')
  assert.match(again.out + again.err, /phases grown past 125% of ST00's: tests 68 s \(was 40 s\)/)
})

test('the gate says when the check wrote no phases', () => {
  const w = world('gate-no-phases')
  builtToGate(w)
  const again = w.loop('gate')
  assert.match(again.out + again.err, /its phases: not recorded: the check wrote no tmp\/check\/junit\/phases\.tsv/)
})

test("the general reviewer is asked whether the change adds CI or check time, given the phases' deltas and the unit costs with their platforms", () => {
  const w = world('time-brief')
  landedBefore(w)
  plantPhases(w)
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = fs.readFileSync(briefOf(w.records, 'general'), 'utf8')
  assert.match(said, /adds? CI or check time/)
  assert.match(said, /tests 68 s, was 40 s in ST00 \(\+28 s\)/, "the gate's phase deltas")
  assert.match(said, /doctests 2 s, new/)
  assert.match(said, /a loop step[^\n]*130 ms[^\n]*Linux/)
  assert.match(said, /starts the binary[^\n]*macOS/)
  assert.match(said, /added time is a finding like any other/i)
  // The unit costs are the config's, each measured at a date of its own on a platform it names, and the brief gives
  // each with its date: a unit measured again (a test world, after ST71's templates) says when, the others keep theirs.
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  const units = cfg.costs?.units || []
  assert.ok(units.length >= 3, JSON.stringify(cfg.costs))
  for (const u of units) {
    assert.ok(u.what && u.cost && u.platform, JSON.stringify(u))
    assert.match(String(u.at), /^\d{4}-\d{2}-\d{2}$/, `${u.what} is dated`)
    assert.ok(u.from, `${u.what} names what measured it`)
    const esc = (t) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    assert.match(said, new RegExp(`${esc(u.what)}: ${esc(u.cost)} \\(measured on ${esc(u.platform)}, ${u.at}`))
  }
  const worldUnit = units.find((u) => /a test world/.test(u.what))
  assert.ok(worldUnit && worldUnit.at >= '2026-12-19' && /ST71/.test(worldUnit.from), 'a test world is measured again from the templates on')
})

test('AGENTS.md and the loop\'s README say CI and check time are measures every change answers to, where they are recorded and what flags a rise', () => {
  const agents = fs.readFileSync(path.join(CHECKOUT, 'AGENTS.md'), 'utf8')
  const readme = fs.readFileSync(path.join(LOOP, '../README.md'), 'utf8')
  for (const [name, text] of [['AGENTS.md', agents], ['README.md', readme]]) {
    assert.match(text, /CI and check time/, `${name} names the measures`)
    assert.match(text, /ci\.json/, `${name} says where CI's time is recorded`)
    assert.match(text, /phases\.tsv|per phase/, `${name} says where the check's phases are recorded`)
    assert.match(text, /ceiling/, `${name} says what flags a rise`)
  }
})
