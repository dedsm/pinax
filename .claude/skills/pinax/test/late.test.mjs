// The build loop's offline tests of the runs with late answers (ST154): `scripts/dev test --late`, the check's second run
// of the test files a change edits, and what its records keep apart, in the check's own files, the gate, the ci step and
// health. Driven with a stand-in cargo in a planted tree (what late answers are to a test is tests/tests/browser.rs's).
// `scripts/dev test .claude/skills/pinax/test/late.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, world, builtToGate, reportOf, lineOf } from './harness.mjs'
import { wholeGate } from './harness-next.mjs'
import { changeTree, envOf, GIT_ENV, lines } from './harness-check.mjs'

const TIMED = 'It asserts how long an answer takes, \\"to the ms\\".'
const REASON = 'It asserts how long an answer takes, "to the ms".'
const opens = (...names) => names.map((n) => `#[test]\nfn ${n}() {\n    let s = store();\n    let mut client = s.client();\n}\n`).join('\n')
// As the real files mostly do: through a helper, beside a test that opens none.
const THROUGH = `fn opened(s: &Sandbox) -> Client {\n    s.client()\n}\n\n#[test]\nfn helped() {\n    let mut client = opened(&store());\n}\n\n#[test]\nfn beside() {}\n`
const LEFT_OUT = `\n#[test]\nfn timed() {\n    left_out_with_late_answers("${TIMED}");\n    let mut client = store().client();\n}\n`
// A tree with two files of browser tests, one of whose tests is left out with late answers, and one that opens none.
const planted = (name) => {
  const t = changeTree(name)
  t.commit(
    {
      'tests/Cargo.toml': '[package]\nname = "pinax-spec"\n\n[[test]]\nname = "bin"\npath = "tests/spec.rs"\n',
      'tests/tests/web_a.rs': opens('one', 'two') + LEFT_OUT,
      'tests/tests/web_b.rs': opens('three'),
      'tests/tests/helping.rs': THROUGH,
      'tests/tests/plain.rs': '#[test]\nfn none() {}\n',
    },
    'test: the files',
  )
  t.sh(['git', 'push', '-q', 'origin', 'main'])
  fs.writeFileSync(path.join(t.dir, 'listed'), 'web_a::one\nweb_a::two\nweb_a::timed\nweb_b::three\nhelping::helped\nhelping::beside\nplain::none\n')
  t.write('scripts/nextest-timed', fs.readFileSync(path.join(CHECKOUT, 'scripts/nextest-timed'), 'utf8'), 0o755)
  t.sh(['git', 'add', 'scripts/nextest-timed'])
  t.sh(['git', 'commit', '-q', '-m', 'test: the wrapper'])
  t.sh(['git', 'push', '-q', 'origin', 'main'])
  return t
}
const late = (t) => lines(t.dir, 'late-ran').sort()
const by = (t) => [...new Set(lines(t.dir, 'late-by'))]
const command = (t, ...args) => {
  for (const f of ['ran', 'late-ran', 'late-by']) fs.rmSync(path.join(t.dir, f), { force: true })
  const env = envOf(t.dir, { ...GIT_ENV, PATH: `${path.join(t.work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
  const done = spawnSync('scripts/dev', ['test', ...args], { cwd: t.work, env, encoding: 'utf8', timeout: 60000 })
  return { status: done.status, all: `${done.stdout}${done.stderr}`, late: late(t), by: by(t), ran: lines(t.dir, 'ran') }
}
const checked = (t, ...args) => {
  for (const f of ['late-ran', 'late-by']) fs.rmSync(path.join(t.dir, f), { force: true })
  const done = t.check(...args)
  return { ...done, late: late(t), by: by(t) }
}

test('ac154f: scripts/dev test --late runs the browser tests at the paths with late answers, naming each left out and why', () => {
  const t = planted('late-command')
  const all = command(t, '--late', '700', 'tests')
  assert.equal(all.status, 0, all.all)
  // Each test of a file whose tests open a browser: which of them do is the files' own, and none may be missed.
  assert.deepEqual([all.late, all.ran], [['helping::beside', 'helping::helped', 'web_a::one', 'web_a::two', 'web_b::three'], []], 'each once, and none without')
  assert.deepEqual(all.by, ['700'], 'as late as it is told')
  assert.match(all.all, /700 ms late/)
  const left = all.all.split('\n').filter((l) => l.includes('left out'))
  assert.equal(left.length, 1, all.all)
  assert.ok(left[0].includes('web_a::timed') && left[0].includes(REASON), left[0])
  assert.deepEqual(command(t, '--late', '700', 'tests/tests/web_b.rs').late, ['web_b::three'], 'a file alone')
  fs.writeFileSync(path.join(t.dir, 'late-fails'), 'web_b::three\n')
  const failed = command(t, '--late', '700', 'tests')
  assert.equal(failed.status, 100, failed.all)
  assert.match(failed.all, /web_b::three failed with late answers/)
  assert.equal(failed.late.length, 5, 'the others run all the same')
  const none = command(t, '--late', '700', 'tests/tests/plain.rs')
  assert.deepEqual([none.late, none.ran], [[], []])
  assert.match(none.all, /no test there opens a browser/)
  for (const wrong of ['0', '1.5', 'soon']) assert.notEqual(command(t, '--late', wrong, 'tests').status, 0, `--late ${wrong}`)
})

test('ac154g: the check runs the browser tests of each test file the change adds or edits again with late answers, and says so when it edits none', () => {
  const t = planted('late-check')
  t.write('crates/pinax-kernel/src/lib.rs', 'pub fn kernel_again() {}\n')
  const none = checked(t)
  assert.equal(none.status, 0, none.all)
  assert.deepEqual(none.late, [])
  assert.match(none.all, /no test run with late answers: the change adds or edits no /)
  t.write('tests/tests/plain.rs', '#[test]\nfn none() { }\n')
  assert.deepEqual(checked(t).late, [], 'a file whose tests open no browser')
  // Where git cannot say what changed, nothing is taken for unchanged.
  const git = spawnSync('bash', ['-c', 'type -P git'], { encoding: 'utf8' }).stdout.trim()
  for (const fails of ['diff --no-renames', 'ls-files --others']) {
    t.write('bin/git', `#!/usr/bin/env bash\n[[ "$*" != *"${fails}"* ]] || exit 128\nexec ${git} "$@"\n`, 0o755)
    const unread = checked(t)
    assert.equal(unread.late.length, 5, `git ${fails} fails, so the tests of every file run: ${unread.all}`)
    assert.match(unread.all, /what the change touches could not be read/)
  }
  fs.rmSync(path.join(t.work, 'bin/git'))

  t.write('tests/tests/web_a.rs', opens('one', 'two') + LEFT_OUT + '\n')
  const edited = checked(t)
  assert.equal(edited.status, 0, edited.all)
  assert.equal(edited.tests.length, 7, 'every test runs first without')
  assert.deepEqual(edited.late, ['web_a::one', 'web_a::two'], 'then those of the file edited, but the one left out')
  assert.deepEqual(edited.by, ['1500'])
  assert.match(edited.all, /1500 ms late: tests\/tests\/web_a\.rs/)
  assert.ok(edited.all.includes(REASON), 'whose reason is printed')
  // A file added, in the range CI asks of.
  t.write('tests/tests/web_new.rs', opens('four'))
  fs.appendFileSync(path.join(t.dir, 'listed'), 'web_new::four\n')
  t.sh(['git', 'add', 'crates', 'tests'])
  t.sh(['git', 'commit', '-q', '-m', 'test: a file'])
  const since = t.sh(['git', 'rev-parse', 'HEAD~1'])
  const both = ['web_a::one', 'web_a::two', 'web_new::four']
  assert.deepEqual(checked(t, '--since', since).late, both)
  // In CI's shares each runs its own.
  const shares = ['1/2', '2/2'].map((share) => checked(t, '--since', since, '--tests-share', share))
  for (const share of shares) {
    assert.equal(share.status, 0, share.all)
    for (const x of share.late) assert.ok(share.tests.includes(x), `${x} runs late in the share that ran it`)
  }
  assert.deepEqual(shares.flatMap((s) => s.late).sort(), both, 'every one in exactly one share')
  assert.deepEqual(checked(t, '--no-tests').late, [])
  assert.deepEqual(checked(t, '--no-run').late, [])
})

test('ac154g: a test that fails with late answers fails the check, which names it and that it failed so', () => {
  const t = planted('late-fails')
  t.write('tests/tests/web_a.rs', opens('one', 'two') + '\n')
  fs.writeFileSync(path.join(t.dir, 'late-fails'), 'web_a::two\n')
  const failed = checked(t)
  assert.notEqual(failed.status, 0, failed.all)
  assert.match(failed.all, /web_a::two failed with late answers.*1500 ms/)
  assert.doesNotMatch(failed.all, /web_a::one failed/)
  assert.match(failed.all, /tests with late answers failed/, 'and the phase')
  fs.rmSync(path.join(t.dir, 'late-fails'))
  assert.equal(checked(t).status, 0)
})

const LATE = 'tests with late answers'

test("ac154i: the check's run with late answers is a phase of its own, and none of its tests is in the record of each test's time", () => {
  const t = planted('late-phase')
  t.write('tests/tests/web_b.rs', opens('three') + '\n')
  const done = checked(t)
  assert.equal(done.status, 0, done.all)
  assert.deepEqual(done.late, ['web_b::three'])
  const at = done.phases.indexOf(LATE)
  assert.ok(at > done.phases.indexOf('tests'), `after the tests, apart: ${done.phases}`)
  const [, began, ended, cpu] = lines(t.work, 'junit/phases.tsv')[at].split('\t')
  assert.ok(Number(ended) >= Number(began) && /^\d+\.\d{3}$/.test(cpu), 'with its own wall and CPU')
  const recorded = lines(t.work, 'junit/tests.tsv').map((l) => l.split('\t')).filter(([suite]) => suite === 'cargo').map(([, name]) => name)
  assert.deepEqual(recorded.sort(), ['helping::beside', 'helping::helped', 'plain::none', 'web_a::one', 'web_a::timed', 'web_a::two', 'web_b::three'].map((n) => `fake::bin ${n}`), "each test once, the first run's")
})

const readJson = (file) => JSON.parse(fs.readFileSync(file, 'utf8'))
const PHASES = [
  ['clippy', 1000, 1030, 60, 0, 2],
  ['build', 1030, 1040, 20, 0, 2],
  ['tests', 1040, 1100, 150],
]

test('ac154i: the gate tells the wall and the CPU of the run with late answers apart, and never names it as a phase that grew', () => {
  const plant = (w, phases) => {
    const dir = path.join(w.fake, 'check-junit')
    fs.mkdirSync(dir, { recursive: true })
    fs.writeFileSync(path.join(dir, 'phases.tsv'), phases.map((p) => `${p.join('\t')}\n`).join(''))
  }
  const w = world('late-gate', { at: 'tested' })
  const base = reportOf('ST00', { dollars: 1, start: '2026-12-01T10:00:00Z', end: '2026-12-01T10:01:00Z', at: '2026-12-01T10:02:00Z' })
  base.head = w.sh(['git', 'rev-parse', 'origin/main'])
  const were = [...PHASES.map(([name, , , cpu]) => ({ name, cpu })), { name: LATE, cpu: 5 }]
  base.suite = [{ checkout: w.work, warm: true, rust: true, crates: { clippy: 2, build: 2 }, phases: were.map((p) => ({ ...p, seconds: 1 })) }]
  w.report('ST00', base)
  plant(w, [...PHASES, [LATE, 1100, 1142, 90]])
  builtToGate(w)
  const { suite } = readJson(path.join(w.records, `gate-${w.sh(['git', 'rev-parse', 'HEAD^{tree}'])}.json`))
  assert.deepEqual(suite.late, { seconds: 42, cpu: 90 })
  assert.equal(suite.against, 'ST00', "the other phases are set against the base's")
  assert.deepEqual(suite.grew, [], 'and it, eighteen times its CPU there, is no growth')
  const said = wholeGate(w)
  lineOf(said.out + said.err, 'late answers', '42 s', '90 CPU s')
})

test("ac154i: the ci step reads from a job's artifact what its run with late answers took, and the report carries it", () => {
  const w = world('late-ci', { at: 'pushed' })
  const t = (s) => new Date(Date.parse('2026-12-19T10:00:00Z') + s * 1000).toISOString()
  const job = (name) => ({ name, status: 'completed', conclusion: 'success', startedAt: t(1), completedAt: t(100), steps: [] })
  w.answers({
    'runs.json': [{ databaseId: 31, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/31', startedAt: t(0), updatedAt: t(120) }],
    'jobs-31.json': { jobs: [job('check (linux, 1/2)'), job('check (linux, 2/2)')] },
  })
  for (const [name, rows] of [['junit-check-linux-1-2', [...PHASES, [LATE, 1100, 1142, 60]]], ['junit-check-linux-2-2', PHASES]]) {
    const at = path.join(w.fake, 'artifacts-31', name)
    fs.mkdirSync(at, { recursive: true })
    fs.writeFileSync(path.join(at, 'phases.tsv'), rows.map((p) => `${p.join('\t')}\n`).join(''))
  }
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const jobs = readJson(path.join(w.records, 'report.json')).ci.runs[0].jobs
  assert.deepEqual(jobs.map((j) => [j.name, j.late?.seconds, j.late?.cpu]), [['check (linux, 1/2)', 42, 60], ['check (linux, 2/2)', undefined, undefined]])
})

test("ac154i: health tells what CI spent on runs with late answers apart from a job's time and the run's", () => {
  const w = world('late-health', { config: (c) => Object.assign(c.health, { ci: { baseline: null, settle: 5, threshold: 1.25, ceiling: 180, last: 5 } }) })
  const job = 'check (linux, 1/2)'
  const landed = (story, minute, seconds, late = null) => {
    const r = reportOf(story, { dollars: 10, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z`, at: `2026-12-01T10:${minute}:40Z` })
    r.ci = { red: 0, cold: false, runs: [{ name: 'ci', wall_seconds: seconds + 10, jobs: [{ name: job, wall_seconds: seconds, cold: false, ...(late ? { late } : {}) }, { name: 'package (linux, nix)', wall_seconds: 90, cold: false }] }] }
    w.report(story, r)
  }
  for (let i = 0; i < 5; i++) landed(`ST1${i}`, `0${i}`, 150)
  landed('ST15', '05', 250, { seconds: 95, cpu: 60 })
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  assert.deepEqual(JSON.parse(health.out).ci?.flags, [], 'neither the job nor the run is flagged for it')
  lineOf(w.loop('health').out, 'CI of ST15', 'run 165 s', `${job} 155 s`, 'late answers', '95 s', '60 CPU s')
  const builds = JSON.parse(w.loop('tally', '--json').out).ci.builds
  assert.deepEqual(builds.at(-1).longest.late, { seconds: 95, cpu: 60 })
  // The same time spent by anything else is flagged.
  landed('ST15', '05', 250)
  assert.deepEqual(JSON.parse(w.loop('health', '--json').out).ci.flags.map((f) => f.kind).sort(), ['job', 'run'])
})
