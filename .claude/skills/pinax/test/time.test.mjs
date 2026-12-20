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
  assert.equal(record.cache?.cold, null, 'no job recorded its compile cache: none is known')
  assert.match(ci.out, /ci: success https:\/\/ci\/21, 158 s$/m)
  assert.match(ci.out, /package \(macos, nix\): done success, 156 s/)

  assert.equal(w.loop('land').status, 0)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const kept = readJson(path.join(w.records, 'report.json')).ci || {}
  assert.equal(kept.cold, null)
  assert.deepEqual(
    (kept.runs || []).map((r) => [r.name, r.wall_seconds, (r.jobs || []).map((j) => [j.name, j.wall_seconds])]),
    [['ci', 158, [['check (linux, nix)', 140], ['package (macos, nix)', 156], ['loop tests (macos, 1/2)', 120]]]],
  )
})

// The steps of a check job whose compile cache restored `which` (warm, partial or cold), as `gh run view --json jobs`
// gives them: rust-cache's restore, then the three steps after it of which only the one that names what came back ran.
const cacheSteps = (which) => [
  { name: 'Set up job', number: 1, status: 'completed', conclusion: 'success' },
  { name: 'Run Swatinem/rust-cache@v2', number: 2, status: 'completed', conclusion: 'success' },
  ...['warm', 'partial', 'cold'].map((k, i) => ({ name: `compile cache: ${k}`, number: 3 + i, status: 'completed', conclusion: k === which ? 'success' : 'skipped' })),
  { name: 'scripts/dev check', number: 6, status: 'completed', conclusion: 'success' },
]
const cacheJob = (name, which, from, to) => ({ ...job(name, from, to), ...(which ? { steps: cacheSteps(which) } : {}) })

test("ci reads each check job's compile cache from the step that ran after its restore: warm, partial or cold, never predicted from the diff", () => {
  const w = world('ci-cache-read')
  // A lockfile changed since the base: a prediction would have called every check job cold. The caches say otherwise.
  w.land({ 'Cargo.lock': 'version = 4\n' }, 'build: a lockfile')
  w.sh(['git', 'pull', '-q', '--ff-only', 'origin', 'main'])
  pushStory(w, { extra: { 'Cargo.lock': 'version = 4\n\n[[package]]\nname = "serde"\nversion = "1.0.2"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n' } })
  w.answers({
    'runs.json': [{ databaseId: 22, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/22', startedAt: t(0), updatedAt: t(300) }],
    'jobs-22.json': {
      jobs: [
        cacheJob('check (linux, nix)', 'warm', 1, 100),
        cacheJob('check (macos, 1/2)', 'partial', 1, 101),
        cacheJob('check (macos, 2/2)', 'cold', 1, 102),
        cacheJob('package (linux, nix)', null, 1, 103),
        cacheJob('loop tests (linux, 1/1)', null, 1, 104),
      ],
    },
  })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  const record = readJson(path.join(w.records, 'ci.json'))
  assert.deepEqual(
    record.runs[0].jobs.map((j) => [j.name, j.cache, j.cold]),
    [
      ['check (linux, nix)', 'warm', false],
      ['check (macos, 1/2)', 'partial', false],
      ['check (macos, 2/2)', 'cold', true],
      // The package job reads Cachix, which says nothing of the kind: never named cold.
      ['package (linux, nix)', null, null],
      ['loop tests (linux, 1/1)', null, null],
    ],
  )
  assert.equal(record.cache?.cold, true, 'a run is cold when any of its jobs was')
  assert.ok(!record.runs[0].jobs.some((j) => 'cache_changed' in j), 'nothing predicted from the diff')
  assert.match(ci.out, /check \(linux, nix\): done success, 99 s, cache warm/)
  assert.match(ci.out, /check \(macos, 1\/2\): done success, 100 s, cache partial/)
  assert.match(ci.out, /check \(macos, 2\/2\): done success, 101 s, cache cold$/m)
  assert.match(ci.out, /package \(linux, nix\): done success, 102 s$/m)
  assert.match(ci.out, /ci: success https:\/\/ci\/22, \d+ s, cache cold in check \(macos, 2\/2\)/)
  // The report keeps each job's cache.
  assert.equal(w.loop('land').status, 0)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const kept = readJson(path.join(w.records, 'report.json')).ci || {}
  assert.deepEqual(kept.runs?.[0]?.jobs?.map((j) => [j.name, j.cache, j.cold]), record.runs[0].jobs.map((j) => [j.name, j.cache, j.cold]))
  assert.equal(kept.cold, true)
})

test("CI's check jobs record what their compile cache restored in a step after it, and the config predicts nothing", () => {
  const workflow = fs.readFileSync(path.join(CHECKOUT, '.github/workflows/ci.yml'), 'utf8')
  const restores = [...workflow.matchAll(/uses: Swatinem\/rust-cache@v2/g)].map((m) => m.index)
  assert.ok(restores.length >= 2, 'each check job restores its compile cache')
  for (const at of restores) {
    const job = workflow.slice(at, workflow.indexOf('scripts/dev check', at))
    for (const k of ['warm', 'partial', 'cold']) assert.match(job, new RegExp(`name: "?compile cache: ${k}"?\\n`), `a step after the restore at ${at} names ${k}`)
    assert.match(job, /id: cache\b/, "the restore's outputs read by its id")
    assert.match(job, /cache-hit/, 'warm by its cache-hit output')
  }
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  assert.equal(cfg.ci?.cache, undefined, "the config's prediction rules are gone")
})

// A landed build's report with its CI as the ci step recorded it and its full check's phases as its gate did.
// Given `coldJobs`, each job's cache is named, cold for those it lists; without, a job's cache is not named, as in a
// report from before the ci step named each job's.
const timed = (story, minute, { wall, jobs = {}, cold = false, coldJobs = null, phases = null }) => {
  const r = reportOf(story, { dollars: 10, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z`, at: `2026-12-01T10:${minute}:40Z` })
  const named = (name) => (coldJobs ? { cold: coldJobs.includes(name) } : {})
  r.ci = { red: 0, cold, runs: [{ name: 'ci', wall_seconds: wall, jobs: Object.entries(jobs).map(([name, seconds]) => ({ name, wall_seconds: seconds, ...named(name) })) }] }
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

test('health flags a warm job past the ceiling even in a run where another job was cold, and never the cold one', () => {
  const w = world('ci-health-job-cold', { config: (c) => Object.assign(c.health, { ci: CI_HEALTH }) })
  ;[150, 160, 170, 160, 160].forEach((wall, i) => w.report(`ST1${i}`, timed(`ST1${i}`, `0${i}`, { wall, jobs: JOBS })))
  // The Linux check rebuilt its dependencies (cold, 250 s); the macOS package job, warm, took 190 s, past the ceiling.
  const jobs = { 'check (linux, nix)': 250, 'package (macos, nix)': 190, 'loop tests (macos, 1/2)': 110 }
  w.report('ST15', timed('ST15', '05', { wall: 260, cold: true, coldJobs: ['check (linux, nix)'], jobs }))
  const ci = JSON.parse(w.loop('health', '--json').out).ci || {}
  assert.deepEqual((ci.flags || []).map((f) => [f.kind, f.name]), [['job', 'package (macos, nix)']], JSON.stringify(ci.flags))
  assert.equal(ci.cold, 'ST15')
  assert.equal(ci.baseline?.seconds, 160, 'a run with a cold job is out of the baseline')
  const line = lineOf(w.loop('health').out, 'CI', 'ST15')
  for (const x of ['cold', 'check (linux, nix)', 'package (macos, nix) 190 s']) assert.ok(line.includes(x), `${x} in ${line}`)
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

// A build's full check, as the check writes its phases' times. Each row: the phase, its start and end in seconds, its own
// CPU (the user and system time of its processes, from bash's `time`), and for clippy and the build the dependencies
// and the workspace's crates they compiled (no dependency: a warm build; a crate: Rust changed since the last check).
const PHASES = [
  ['formatting', 1000, 1001, 0.8],
  ['clippy', 1001, 1031.5, 60, 0, 2],
  ['build', 1031.5, 1040, 20, 0, 2],
  ['tests', 1040, 1108, 150],
  ['doctests', 1108, 1110, 3],
  ['scripts/check.d/loop', 1000.25, 1050.75, 90],
]
const plantPhases = (w, rows = PHASES) => {
  fs.mkdirSync(path.join(w.fake, 'check-junit'), { recursive: true })
  fs.writeFileSync(path.join(w.fake, 'check-junit', 'phases.tsv'), rows.map((p) => `${p.join('\t')}\n`).join(''))
}
// The phases with `name`'s row changed by `change`.
const phasesWith = (name, change, rows = PHASES) => rows.map((p) => (p[0] === name ? change([...p]) : p))
// The phases of a check that compiled no crate of the workspace (a loop-only or a spec build): clippy and the build
// find every crate fresh, and their CPU is small.
const FRESH = phasesWith('build', (p) => [p[0], p[1], p[2], 1, 0, 0], phasesWith('clippy', (p) => [p[0], p[1], p[2], 2, 0, 0]))
const TIME = { threshold: 1.25, least: 5 }
// A landed story whose report keeps its full check's phases (each with its wall and its own CPU), its head in the base;
// its suite as `suite` overrides it. And one landed later from another checkout, its head not in this change's base:
// never the one compared.
const landedBefore = (w, suite = {}, { story = 'ST00', minute = '31' } = {}) => {
  const r = reportOf(story, { dollars: 10, start: '2026-12-18T10:00:00Z', end: `2026-12-18T10:${minute}:00Z`, at: `2026-12-18T10:${minute}:00Z` })
  r.head = w.sh(['git', 'rev-parse', 'origin/main'])
  const phases = [['formatting', 1, 0.8], ['clippy', 30, 58], ['build', 8, 19], ['tests', 40, 100], ['scripts/check.d/loop', 50, 88]].map(([name, seconds, cpu]) => ({ name, seconds, cpu }))
  r.suite = [{ commit: 'b'.repeat(40), wall_seconds: 120, checkout: w.work, warm: true, rust: true, crates: { clippy: 2, build: 2 }, phases, ...suite }]
  w.report(story, r)
  const elsewhere = reportOf('ST02', { dollars: 10, start: '2026-12-18T11:00:00Z', end: '2026-12-18T11:30:00Z', at: '2026-12-18T11:31:00Z' })
  elsewhere.head = 'c'.repeat(40)
  elsewhere.suite = [{ commit: 'c'.repeat(40), wall_seconds: 60, phases: [{ name: 'tests', seconds: 10, cpu: 10 }] }]
  w.report('ST02', elsewhere)
}

test("the gate records the full check's wall and own CPU per phase, and names each phase whose own CPU grew past the threshold against the base's last gated build", () => {
  const w = world('gate-phases', { config: (c) => Object.assign(c, { checkTime: TIME }) })
  landedBefore(w)
  plantPhases(w)
  builtToGate(w)
  // The gate's record is kept by the tree it gated (D-030).
  const tip = w.sh(['git', 'rev-parse', 'HEAD^{tree}'])
  const gate = readJson(path.join(w.records, `gate-${tip}.json`))
  assert.deepEqual(gate.suite?.phases, [
    { name: 'formatting', seconds: 1, cpu: 0.8 },
    { name: 'clippy', seconds: 30.5, cpu: 60 },
    { name: 'build', seconds: 8.5, cpu: 20 },
    { name: 'tests', seconds: 68, cpu: 150 },
    { name: 'doctests', seconds: 2, cpu: 3 },
    { name: 'scripts/check.d/loop', seconds: 50.5, cpu: 90 },
  ])
  // Measured in this checkout, warm (no dependency compiled), and compiling the workspace's crates.
  assert.equal(gate.suite?.checkout, w.work)
  assert.equal(gate.suite?.warm, true)
  assert.equal(gate.suite?.rust, true)
  assert.deepEqual(gate.suite?.compiled, { clippy: 0, build: 0 })
  assert.deepEqual(gate.suite?.crates, { clippy: 2, build: 2 })
  // The machine's CPU and load are no measure of the change: gone.
  for (const gone of ['cpu_seconds', 'load', 'cpus', 'loaded']) assert.equal(gate.suite?.[gone], undefined, `${gone} is gone`)
  // tests' own CPU went from 100 s to 150 s: past 125% and by 5 s or more. clippy's 58 to 60 is not; doctests has no
  // phase before it to grow from.
  assert.equal(gate.suite?.against, 'ST00')
  assert.deepEqual(gate.suite?.grew, [{ name: 'tests', cpu: 150, before: 100 }])
  const again = w.loop('gate')
  assert.match(again.out + again.err, /phases grown past 125% of ST00's own CPU: tests 150 CPU s \(was 100 CPU s\)/)
  assert.doesNotMatch(again.out + again.err, /\bload\b/)
})

test("the gate leaves unflagged a phase whose wall grew on a loaded machine while its own CPU did not, and never flags one measured cold", () => {
  const w = world('gate-phases-apart', { config: (c) => Object.assign(c, { checkTime: TIME }) })
  landedBefore(w)
  // Another lane's work: the tests phase took 200 s of wall instead of 40, its own CPU what it was.
  plantPhases(w, phasesWith('tests', (p) => [p[0], p[1], p[1] + 200, 101]))
  builtToGate(w)
  // The gate's record is kept by the tree it gated (D-030).
  const tip = w.sh(['git', 'rev-parse', 'HEAD^{tree}'])
  const gateOf = () => readJson(path.join(w.records, `gate-${tip}.json`))
  const loaded = gateOf()
  assert.equal(loaded.suite?.against, 'ST00')
  assert.deepEqual(loaded.suite?.grew, [], 'its own CPU did not grow')

  // The build compiled 12 dependencies: the check was cold, and nothing is set against the base.
  plantPhases(w, phasesWith('build', (p) => [p[0], p[1], p[2], p[3], 12, 2]))
  const said = w.loop('gate')
  const cold = gateOf()
  assert.equal(cold.suite?.warm, false)
  assert.deepEqual(cold.suite?.grew, [])
  assert.equal(cold.suite?.against, null)
  assert.match(said.out + said.err, /measured cold \(dependencies compiled: clippy 0, build 12\): set against none, never flagged as grown/)

  // The base's last gated build measured in another checkout, or cold: set against none.
  for (const [name, suite] of [['elsewhere', { checkout: '/another/checkout' }], ['cold base', { warm: false }]]) {
    landedBefore(w, suite)
    plantPhases(w)
    const apart = w.loop('gate')
    assert.equal(gateOf().suite?.against, null, name)
    assert.deepEqual(gateOf().suite?.grew, [], name)
    assert.match(apart.out + apart.err, /set against: none: no landed build in the base measured its phases warm in this checkout/, name)
  }
})

test('the gate sets a check that compiled the workspace\'s crates only against a base whose check did too, and one that compiled none only against one that compiled none', () => {
  const w = world('gate-phases-kind', { config: (c) => Object.assign(c, { checkTime: TIME }) })
  // The base's last gated build compiled no crate of the workspace (a loop-only build): its clippy and build took 2 and
  // 1 CPU s. This check compiles them: set against it, every product build after one would read clippy and the build
  // as grown.
  landedBefore(w, { rust: false, phases: FRESH.map(([name, a, b, cpu]) => ({ name, seconds: b - a, cpu })) })
  plantPhases(w)
  builtToGate(w)
  // The gate's record is kept by the tree it gated (D-030).
  const tip = w.sh(['git', 'rev-parse', 'HEAD^{tree}'])
  const gateOf = () => readJson(path.join(w.records, `gate-${tip}.json`))
  let said = w.loop('gate')
  assert.equal(gateOf().suite?.rust, true)
  assert.equal(gateOf().suite?.against, null, 'no base that compiled the crates')
  assert.deepEqual(gateOf().suite?.grew, [])
  assert.match(said.out + said.err, /set against: none: no landed build in the base measured its phases warm in this checkout compiling the workspace's crates as this check did/)

  // An earlier landed build that compiled them too: the check is set against it, past the later one that did not.
  landedBefore(w, {}, { story: 'ST00', minute: '20' })
  landedBefore(w, { rust: false, phases: FRESH.map(([name, a, b, cpu]) => ({ name, seconds: b - a, cpu })) }, { story: 'ST03', minute: '40' })
  said = w.loop('gate')
  assert.equal(gateOf().suite?.against, 'ST00')
  assert.deepEqual(gateOf().suite?.grew.map((g) => g.name), ['tests'])

  // A check that compiled none of them is set against the build that compiled none.
  plantPhases(w, FRESH)
  w.loop('gate')
  assert.equal(gateOf().suite?.rust, false)
  assert.equal(gateOf().suite?.against, 'ST03')

  // A broad change compiles 15 of the workspace's crates where the base compiled 2: clippy's and the build's CPU scale
  // with them, so those two phases are named and not set against the base; the others are.
  plantPhases(w, phasesWith('clippy', (p) => [p[0], p[1], p[2], 200, 0, 15], phasesWith('build', (p) => [p[0], p[1], p[2], 90, 0, 15])))
  said = w.loop('gate')
  assert.equal(gateOf().suite?.against, 'ST00')
  assert.deepEqual(gateOf().suite?.grew.map((g) => g.name), ['tests'], 'clippy and the build are not flagged')
  assert.deepEqual(gateOf().suite?.apart, [{ name: 'clippy', crates: 15, before_crates: 2 }, { name: 'build', crates: 15, before_crates: 2 }])
  assert.match(said.out + said.err, /compiled another number of the workspace's crates than ST00's same phase, not set against it: clippy \(15 crates, was 2\), build \(15 crates, was 2\)/)
})

// The phases of a check of documents alone: archcheck built alone, and the checks that read documents.
const DOCUMENTS = [
  ['build (archcheck)', 1000, 1002, 1.5, 0, 0],
  ['scripts/check.d/prose', 1000.1, 1000.4, 0.2],
  ['scripts/check.d/archcheck', 1002, 1003, 0.9],
]

test("ac97a: the gate takes a check of documents alone as the change's full check, and sets no later check against its phases", () => {
  const w = world('gate-documents', { config: (c) => Object.assign(c, { checkTime: TIME }) })
  plantPhases(w, DOCUMENTS)
  builtToGate(w)
  const tip = w.sh(['git', 'rev-parse', 'HEAD^{tree}'])
  const gateOf = () => readJson(path.join(w.records, `gate-${tip}.json`))
  const gate = gateOf()
  assert.equal(gate.ok, true, JSON.stringify(gate.why))
  assert.deepEqual(gate.done.find((d) => d.command === 'scripts/dev check'), { command: 'scripts/dev check', exit: 0, reused: true }, 'the done check counts it')
  assert.deepEqual(gate.suite?.phases.map((p) => p.name), DOCUMENTS.map((p) => p[0]))

  // A loop-only build's check is set against the last base whose check ran its phases, past a later one of documents.
  const ofRows = (rows) => rows.map(([name, a, b, cpu]) => ({ name, seconds: b - a, cpu }))
  landedBefore(w, { rust: false, crates: { clippy: 0, build: 0 }, phases: ofRows(FRESH) }, { story: 'ST03', minute: '20' })
  landedBefore(w, { rust: false, crates: { 'build (archcheck)': 0 }, phases: ofRows(DOCUMENTS) }, { story: 'ST04', minute: '40' })
  plantPhases(w, FRESH)
  w.loop('gate')
  assert.equal(gateOf().suite?.against, 'ST03', "a check of documents alone is no base for one that ran clippy and the tests")
  // A check of documents alone is set against one of documents alone.
  plantPhases(w, DOCUMENTS)
  w.loop('gate')
  assert.equal(gateOf().suite?.against, 'ST04')
})

test("the gate sets nothing against phases whose check counted no dependencies compiled", () => {
  const w = world('gate-phases-uncounted', { config: (c) => Object.assign(c, { checkTime: TIME }) })
  landedBefore(w)
  plantPhases(w, PHASES.map((p) => p.slice(0, 4)))
  builtToGate(w)
  // The gate's record is kept by the tree it gated (D-030).
  const tip = w.sh(['git', 'rev-parse', 'HEAD^{tree}'])
  const gate = readJson(path.join(w.records, `gate-${tip}.json`))
  assert.equal(gate.suite?.phases?.length, PHASES.length, 'its phases still recorded')
  assert.equal(gate.suite?.warm, null)
  assert.equal(gate.suite?.against, null)
  assert.deepEqual(gate.suite?.grew, [])
  const said = w.loop('gate')
  assert.match(said.out + said.err, /measured with no count of the dependencies compiled: set against none, never flagged as grown/)
})

test('the gate says when the check wrote no phases', () => {
  const w = world('gate-no-phases')
  builtToGate(w)
  const again = w.loop('gate')
  assert.match(again.out + again.err, /its phases: not recorded: the check wrote no tmp\/check\/junit\/phases\.tsv/)
})

test("the general reviewer is asked whether the change adds CI or check time, given the phases' deltas and the unit costs with their platforms", () => {
  const w = world('time-brief', { config: (c) => Object.assign(c, { checkTime: TIME }) })
  landedBefore(w)
  plantPhases(w)
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = fs.readFileSync(briefOf(w.records, 'general'), 'utf8')
  assert.match(said, /adds? CI or check time/)
  assert.match(said, /tests 68 s wall, 150 CPU s, was 100 CPU s in ST00 \(\+50 CPU s\)/, "the gate's phase deltas, by their own CPU")
  assert.match(said, /doctests 2 s wall, 3 CPU s, new/)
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
  assert.match(worldUnit?.from || '', /ST71/, 'a test world is measured again from the templates on, by ST71')
})

test('AGENTS.md and the loop\'s README say CI and check time are measures every change answers to, where they are recorded and what flags a rise', () => {
  const agents = fs.readFileSync(path.join(CHECKOUT, 'AGENTS.md'), 'utf8')
  const readme = fs.readFileSync(path.join(LOOP, '../README.md'), 'utf8')
  for (const [name, text] of [['AGENTS.md', agents], ['README.md', readme]]) {
    assert.match(text, /CI and check time/, `${name} names the measures`)
    assert.match(text, /ci\.json/, `${name} says where CI's time is recorded`)
    assert.match(text, /phases\.tsv|per phase/, `${name} says where the check's phases are recorded`)
    assert.match(text, /ceiling/, `${name} says what flags a rise`)
    // ST80: a phase is flagged by its own CPU, and CI's cold job read from its cache, never predicted.
    assert.match(text.replace(/\s+/g, ' '), /by its own CPU/, `${name} says a phase is flagged by its own CPU`)
    assert.match(text.replace(/\s+/g, ' '), /read from its cache/, `${name} says CI's cold job is read from its cache`)
    assert.doesNotMatch(text, /checkTime\.load|suite\.loaded|cpu_seconds/, `${name} names no measure of the machine's load`)
  }
})
