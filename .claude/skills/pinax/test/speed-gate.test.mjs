// The build loop's offline tests of the test suites' speed as the loop keeps it (ST104): what the gate keeps of the
// check's per-test records and the report carries, and what the ci step reads of each CI check job's JUnit report.
// `scripts/dev test .claude/skills/pinax/test/speed-gate.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, world, builtToGate } from './harness.mjs'
import { wholeGate } from './harness-next.mjs'

const readJson = (file) => JSON.parse(fs.readFileSync(file, 'utf8'))
// The machine a check ran on, as it records it.
const MACHINE = {
  id: 'lane-host',
  os: 'linux',
  arch: 'x64',
  cpu: 'A Processor 9000',
  cores: 8,
  kind: 'linux x64, 8 cores',
  power: { governor: 'powersave', profile: 'balanced' },
  load: 2,
  clock_mhz: 2400,
}
// The phases with the load at each one's start and end (the 7th and 8th fields).
const phases = (given = [1.5, 2.5], tests = 'tests') => {
  const load = (name) => (typeof given === 'function' ? given(name) : given)
  return phaseRows(load).map(([name, ...rest]) => [name === 'tests' ? tests : name, ...rest])
}
const phaseRows = (load) =>
  [
    ['formatting', 1000, 1001, 0.8, '', '', ...load('formatting')],
    ['clippy', 1001, 1031, 60, 0, 2, ...load('clippy')],
    ['tests', 1031, 1100, 150, '', '', ...load('tests')],
    ['scripts/check.d/loop', 1000, 1050, 90, '', '', ...load('scripts/check.d/loop')],
  ]
// The tests: three of the workspace and two loop test files, each with its wall and own CPU, the files their steps.
const TESTS = [
  ['cargo', 'pinax-spec::a one', 1.2, 10],
  ['cargo', 'pinax-spec::a two', 0.4, 6],
  ['cargo', 'pinax-spec::b three', 3, 4],
  ['loop', 'gate.test.mjs', 20, 30, 'gate:3,red:1'],
  ['loop', 'tally.test.mjs', 9, 10, ''],
]
const LOOP_XML = `<?xml version="1.0" encoding="utf-8"?>\n<testsuites>\n${['g1', 'g2', 'g3', 't1'].map((n) => `<testcase name="${n}" time="1" classname="test" file="/x/${n.startsWith('g') ? 'gate' : 'tally'}.test.mjs"/>`).join('\n')}\n</testsuites>\n`
const plant = (w, { machine = MACHINE, load, tests } = {}) => {
  const dir = path.join(w.fake, 'check-junit')
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'phases.tsv'), phases(load, tests).map((p) => `${p.join('\t')}\n`).join(''))
  fs.writeFileSync(path.join(dir, 'tests.tsv'), TESTS.map((t) => `${t.join('\t')}\n`).join(''))
  fs.writeFileSync(path.join(dir, 'loop.xml'), LOOP_XML)
  if (machine) fs.writeFileSync(path.join(dir, 'machine.json'), JSON.stringify(machine))
}
const gated = (w) => readJson(path.join(w.records, `gate-${w.sh(['git', 'rev-parse', 'HEAD^{tree}'])}.json`))

test("ac104a: the gate keeps each test's and file's wall and CPU, the machine and each phase's load, and the report carries them", () => {
  const w = world('speed-gate', { at: 'tested' })
  plant(w)
  builtToGate(w)
  const suite = gated(w).suite || {}
  assert.deepEqual(suite.machine, MACHINE)
  assert.deepEqual(
    suite.phases.map((p) => [p.name, p.load]),
    phases().map((p) => [p[0], { start: 1.5, end: 2.5 }]),
  )
  assert.equal(suite.noisy, false, 'a load under the machine\'s cores')
  const cargo = suite.suites?.cargo || {}
  assert.deepEqual(
    cargo.tests.map((t) => [t.name, t.seconds, t.cpu]),
    TESTS.filter((t) => t[0] === 'cargo').map((t) => [t[1], t[2], t[3]]),
  )
  const loop = suite.suites?.loop || {}
  assert.deepEqual(
    loop.tests.map((t) => [t.name, t.seconds, t.cpu]),
    TESTS.filter((t) => t[0] === 'loop').map((t) => [t[1], t[2], t[3]]),
  )
  // The report carries the gate's suite, the machine by an identity of its own in place of its host name, its power
  // state by another, and with none of the hardware it is (ST116).
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const carried = (readJson(path.join(w.records, 'report.json')).suite || []).at(-1) || {}
  const { cpu: _cpu, power: _power, clock_mhz: _clock, ...measured } = MACHINE
  const { state, ...machine } = carried.machine
  assert.deepEqual({ ...machine, id: MACHINE.id }, measured)
  assert.equal(typeof state, 'string', 'its power state told apart')
  assert.deepEqual(carried.suites, suite.suites)
  assert.deepEqual(carried.phases, suite.phases)
})

test('ac104a: a check begun under a load past the machine\'s cores is kept, marked noisy, and the gate says so', () => {
  const w = world('speed-gate-noisy', { at: 'tested' })
  plant(w, { machine: { ...MACHINE, load: 9.5 }, load: [3, 3] })
  builtToGate(w)
  const suite = gated(w).suite || {}
  assert.equal(suite.noisy, true)
  assert.equal(suite.suites?.cargo?.tests?.length, 3, 'its measurements kept')
  const again = wholeGate(w)
  assert.match(again.out + again.err, /noisy: a load of 9\.5 when the check began, past the machine's 8 cores/)
})

test("ac233a: a check whose tests ended under a load past the machine's cores is noisy however quiet it began, and one past them at any other moment is not", () => {
  const w = world('speed-gate-noisy-end', { at: 'tested' })
  // The phases' loads as each ended: the tests' own, then every other's.
  const ended = (tests, others) => (name) => [1.5, name === 'tests' ? tests : others]
  plant(w, { load: ended(9.5, 3) })
  builtToGate(w)
  const { suite } = gated(w)
  assert.equal(suite?.noisy, true)
  assert.equal(suite.suites?.cargo?.tests?.length, 3, 'its measurements kept')
  const said = wholeGate(w)
  assert.match(said.out + said.err, /noisy: a load of 9\.5 when its tests ended, past the machine's 8 cores/)
  // Past them in another phase, at them, or past them as the tests began alone.
  for (const load of [ended(3, 9.5), ended(8, 8), [30, 3]]) {
    plant(w, { load })
    const quiet = wholeGate(w)
    assert.equal(gated(w).suite?.noisy, false)
    assert.doesNotMatch(quiet.out + quiet.err, /noisy/)
  }
  // The tests that open no browser, all a build's gate runs, are its tests as well.
  plant(w, { load: ended(9.5, 3), tests: 'tests (no browser)' })
  wholeGate(w)
  assert.equal(gated(w).suite?.noisy, true)
})

test("ac181a: the gate keeps and says each test's, file's and suite's CPU as measured, and divides none", () => {
  const w = world('speed-gate-measured', { at: 'tested' })
  // A check that still times its workload changes nothing: whatever factor it gives, none divides.
  plant(w, { machine: { ...MACHINE, speed: { at: 999, seconds: 0.5, reference: 0.25, factor: 2 } } })
  builtToGate(w)
  const { suites } = gated(w).suite || {}
  assert.deepEqual(
    [...suites.cargo.tests, ...suites.loop.tests].map((t) => [t.name, t.cpu]),
    TESTS.map((t) => [t[1], t[3]]),
  )
  assert.deepEqual([suites.cargo.cpu, suites.loop.cpu], [20, 40])
  assert.doesNotMatch(JSON.stringify(suites), /norm/, 'no other figure beside it')
  const said = wholeGate(w)
  assert.match(said.out, /cargo suite: 3 tests, 20 CPU s, critical path pinax-spec::a one/)
  assert.doesNotMatch(said.out + said.err, /factor/)
})

test("ac104c: the gate keeps what no load or machine changes: each suite's test count, each test's share of its suite's CPU, and the loop steps each file ran", () => {
  const w = world('speed-gate-counts', { at: 'tested' })
  plant(w)
  builtToGate(w)
  const { cargo, loop } = gated(w).suite?.suites || {}
  assert.equal(cargo.count, 3)
  // The loop's tests counted from its report, its files from their rows.
  assert.equal(loop.count, 4)
  assert.equal(loop.files, 2)
  assert.deepEqual(
    cargo.tests.map((t) => [t.name, t.share]),
    [
      ['pinax-spec::a one', 0.5],
      ['pinax-spec::a two', 0.3],
      ['pinax-spec::b three', 0.2],
    ],
  )
  assert.deepEqual(
    loop.tests.map((t) => [t.name, t.share, t.steps]),
    [
      ['gate.test.mjs', 0.75, { gate: 3, red: 1 }],
      ['tally.test.mjs', 0.25, {}],
    ],
  )
  // Each suite's critical path: the longest test of the workspace's, the longest file of the loop's, by CPU.
  assert.deepEqual(cargo.critical, { name: 'pinax-spec::a one', cpu: 10 })
  assert.deepEqual(loop.critical, { name: 'gate.test.mjs', cpu: 30 })
})

test('ac104c: each loop step a test runs is noted where LOOP_TEST_STEPS names', () => {
  const w = world('speed-steps')
  const file = path.join(path.dirname(w.work), 'steps')
  const was = process.env.LOOP_TEST_STEPS
  process.env.LOOP_TEST_STEPS = file
  try {
    w.loop('next')
    w.loop('brief', 'EP1', 'ST01')
  } finally {
    if (was === undefined) delete process.env.LOOP_TEST_STEPS
    else process.env.LOOP_TEST_STEPS = was
  }
  assert.equal(fs.readFileSync(file, 'utf8'), 'next\nbrief\n')
})

// CI's check jobs, as `gh run view --json jobs` gives them, and the artifact each uploads: its JUnit reports and the
// machine it ran on, named for the job (every run of characters but letters and digits a `-`).
const T0 = Date.parse('2026-12-19T10:00:00Z')
const t = (s) => new Date(T0 + s * 1000).toISOString()
const job = (name) => ({ name, status: 'completed', conclusion: 'success', startedAt: t(1), completedAt: t(100), steps: [{ name: 'a step', number: 1, status: 'completed', conclusion: 'success' }] })
const cargoXml = (cases) =>
  `<?xml version="1.0" encoding="UTF-8"?>\n<testsuites name="nextest-run" tests="${cases.length}">\n` +
  cases.map(([suite, name, time]) => `<testsuite name="${suite}" tests="1"><testcase name="${name}" classname="${suite}" time="${time}"></testcase></testsuite>`).join('\n') +
  '\n</testsuites>\n'
const nodeXml = (cases) =>
  `<?xml version="1.0" encoding="utf-8"?>\n<testsuites>\n${cases.map(([file, name, time]) => `<testcase name="${name}" time="${time}" classname="test" file="/runner/work/p/.claude/skills/pinax/test/${file}"/>`).join('\n')}\n</testsuites>\n`
const artifact = (w, run, name, files) => {
  const dir = path.join(w.fake, `artifacts-${run}`, name)
  fs.mkdirSync(dir, { recursive: true })
  for (const [file, text] of Object.entries(files)) fs.writeFileSync(path.join(dir, file), typeof text === 'string' ? text : JSON.stringify(text))
}
const LINUX = { ...MACHINE, id: 'runner-a1', cpu: 'AMD EPYC 7763', cores: 4, kind: 'linux x64, 4 cores', power: { governor: null, profile: null } }
const MAC = { ...MACHINE, id: 'runner-m1', os: 'darwin', arch: 'arm64', cpu: 'Apple M1 (Virtual)', cores: 3, kind: 'darwin arm64, 3 cores', power: { governor: null, profile: null } }

test("ac104d: the ci step records the per-test walls of each CI check job from its JUnit report, with its runner's machine", () => {
  const w = world('speed-ci', { at: 'pushed' })
  w.answers({
    'runs.json': [{ databaseId: 31, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/31', startedAt: t(0), updatedAt: t(120) }],
    'jobs-31.json': { jobs: [job('check (linux, 1/2)'), job('loop tests (macos, 1/2)'), job('package (linux, nix)')] },
  })
  artifact(w, 31, 'junit-check-linux-1-2', {
    'cargo.xml': cargoXml([
      ['pinax-spec::a', 'one', '1.500'],
      ['pinax-spec::b', 'two', '0.250'],
    ]),
    'machine.json': LINUX,
  })
  artifact(w, 31, 'junit-loop-tests-macos-1-2', {
    'loop.xml': nodeXml([
      ['gate.test.mjs', 'g1', '2.5'],
      ['gate.test.mjs', 'g2', '1.5'],
      ['tally.test.mjs', 't1', '0.5'],
    ]),
    'machine.json': MAC,
  })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  const jobs = Object.fromEntries((readJson(path.join(w.records, 'ci.json')).runs?.[0]?.jobs || []).map((j) => [j.name, j]))
  assert.deepEqual(jobs['check (linux, 1/2)'].tests, [
    { suite: 'cargo', name: 'pinax-spec::a one', seconds: 1.5 },
    { suite: 'cargo', name: 'pinax-spec::b two', seconds: 0.25 },
  ])
  assert.deepEqual(jobs['check (linux, 1/2)'].machine, LINUX)
  assert.equal(jobs['check (linux, 1/2)'].runner, 'linux x64, 4 cores', "the runner's kind, which its runs are set against alone")
  // The loop's tests by file, each file's tests run one after another.
  assert.deepEqual(jobs['loop tests (macos, 1/2)'].tests, [
    { suite: 'loop', name: 'gate.test.mjs', seconds: 4 },
    { suite: 'loop', name: 'tally.test.mjs', seconds: 0.5 },
  ])
  assert.equal(jobs['loop tests (macos, 1/2)'].runner, 'darwin arm64, 3 cores')
  // A job that uploads nothing records no tests and no runner.
  assert.equal(jobs['package (linux, nix)'].tests, null)
  assert.equal(jobs['package (linux, nix)'].runner, null)
  // The report keeps them.
  assert.equal(w.loop('land').status, 0)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const kept = readJson(path.join(w.records, 'report.json')).ci?.runs?.[0]?.jobs || []
  assert.deepEqual(kept.find((j) => j.name === 'check (linux, 1/2)')?.tests, jobs['check (linux, 1/2)'].tests)
})

test('ac176e: the ci step records how many dependencies each check job compiled, by its own report, and the report keeps them', () => {
  const w = world('speed-ci-compiled', { at: 'pushed' })
  const jobs = ['check (linux, 1/6)', 'check (linux, 2/6)', 'check (linux, 3/6)', 'package (linux, nix)']
  w.answers({
    'runs.json': [{ databaseId: 32, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/32', startedAt: t(0), updatedAt: t(120) }],
    'jobs-32.json': { jobs: jobs.map(job) },
  })
  const phases = (...rows) => rows.map(([name, compiled]) => `${[name, 10, 20, 5, compiled, compiled && 1, 1, 1].join('\t')}\n`).join('')
  artifact(w, 32, 'junit-check-linux-1-6', { 'machine.json': LINUX, 'phases.tsv': phases(['formatting', ''], ['clippy', '0'], ['build', '0'], ['tests (built)', '0'], ['tests', '']) })
  artifact(w, 32, 'junit-check-linux-2-6', { 'machine.json': LINUX, 'phases.tsv': phases(['build', '4'], ['tests (built)', '30'], ['tests', '']) })
  // A share whose report counts none, as one from before did.
  artifact(w, 32, 'junit-check-linux-3-6', { 'machine.json': LINUX, 'phases.tsv': phases(['tests', '']) })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  const counts = (runs) => jobs.map((name) => runs[0].jobs.find((j) => j.name === name).compiled)
  assert.deepEqual(counts(readJson(path.join(w.records, 'ci.json')).runs), [0, 34, null, null])
  assert.match(ci.out, /check \(linux, 2\/6\): .*34 dependencies compiled/)
  assert.equal(w.loop('land').status, 0)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.deepEqual(counts(readJson(path.join(w.records, 'report.json')).ci.runs), [0, 34, null, null])
})

test("ac104d: CI's check and loop jobs upload their JUnit reports and machine as an artifact named for the job, whatever the check's verdict", () => {
  const workflow = fs.readFileSync(path.join(CHECKOUT, '.github/workflows/ci.yml'), 'utf8')
  const checks = [...workflow.matchAll(/^\s+(?:nix develop -c )?scripts\/dev check --without loop[^\n]*/gm)]
  assert.ok(checks.length >= 2, 'a check on each platform')
  for (const m of checks) assert.match(m[0], /--junit tmp\/check\/junit/, `the check writes its reports: ${m[0]}`)
  const uploads = [...workflow.matchAll(/uses: actions\/upload-artifact@[^\n]+\n((?:\s+[^\n]*\n){1,8})/g)].map((m) => m[0])
  assert.ok(uploads.length >= 3, `each check and loop job uploads its reports: ${uploads.length}`)
  for (const u of uploads) {
    assert.match(u, /if: always\(\)/, `uploaded when the check failed too: ${u}`)
    assert.match(u, /tmp\/check\/junit/, u)
  }
  // The loop jobs run scripts/check.d/loop with its report, its tests' times and the machine written where the upload reads.
  const loop = workflow.slice(workflow.indexOf('scripts/check.d/loop --shard ${{ matrix.shard }}\n'))
  assert.match(loop, /node scripts\/machine\.mjs > tmp\/check\/junit\/machine\.json/)
  assert.match(loop, /CHECK_JUNIT=\S*tmp\/check\/junit/)
  assert.match(loop, /CHECK_TESTS=\S*tmp\/check\/junit\/tests\.tsv/)
  // Each artifact's name, as the workflow makes it from its job's, is the one the ci step reads (the test above).
  const names = [...workflow.matchAll(/^\s+run: (echo "name=junit-[^\n]*)$/gm)].map((m) => m[1])
  assert.ok(names.length >= 3, `each check and loop job names its artifact: ${names.length}`)
  for (const [job, want] of [['check (linux, 1/2)', 'junit-check-linux-1-2'], ['loop tests (macos, 1/2)', 'junit-loop-tests-macos-1-2']]) {
    for (const command of names) {
      const out = path.join(CHECKOUT, 'tmp', `artifact-name-${process.pid}`)
      const done = spawnSync('bash', ['-c', command], { env: { ...process.env, JOB: job, GITHUB_OUTPUT: out }, encoding: 'utf8' })
      assert.equal(done.status, 0, done.stderr)
      assert.equal(fs.readFileSync(out, 'utf8'), `name=${want}\n`)
      fs.rmSync(out)
    }
  }
})

test("ac153f: the gate counts the browser of the run in its suite's CPU, tells it apart, and never takes it for a test", () => {
  const w = world('speed-gate-browser', { at: 'tested' })
  plant(w)
  fs.appendFileSync(path.join(w.fake, 'check-junit/tests.tsv'), 'browser\tthe browser of the run\t60\t30\n')
  builtToGate(w)
  const { suites } = gated(w).suite || {}
  assert.deepEqual(Object.keys(suites).sort(), ['cargo', 'loop'], 'no suite of its own')
  const { cargo } = suites
  assert.deepEqual(cargo.browser, { seconds: 60, cpu: 30, share: 0.6 })
  assert.equal(cargo.cpu, 50, "the suite's cost, the browser's in it")
  assert.deepEqual([cargo.count, cargo.critical.name], [3, 'pinax-spec::a one'], 'neither counted nor the longest test')
  assert.deepEqual(cargo.tests.map((t) => [t.name, t.share]), [['pinax-spec::a one', 0.2], ['pinax-spec::a two', 0.12], ['pinax-spec::b three', 0.08]])
  assert.match(wholeGate(w).out, /cargo suite: 3 tests, 50 CPU s, the browser of the run 30 of them, critical path pinax-spec::a one/)
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  assert.deepEqual((readJson(path.join(w.records, 'report.json')).suite || []).at(-1)?.suites, suites, 'the report carries it')
})
