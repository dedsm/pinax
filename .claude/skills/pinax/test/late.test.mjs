// The build loop's offline tests of the runs with late answers: `scripts/dev test --late` makes one by hand, the check
// makes none whatever a change edits, and the gate, the ci step, the report and health tell none apart, a report that
// holds one read all the same. Driven with a stand-in cargo in a planted tree (what late answers are to a test is tests/tests/browser.rs's).
// `scripts/dev test .claude/skills/pinax/test/late.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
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
  fs.rmSync(path.join(t.dir, 'late-ran'), { force: true })
  const done = t.check(...args)
  return { ...done, late: late(t) }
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

test('ac160b: the check runs no browser test a second time with late answers, whatever the change edits, here or in a share', () => {
  const t = planted('late-check')
  t.write('tests/tests/web_a.rs', opens('one', 'two') + LEFT_OUT + '\n')
  t.write('tests/tests/web_new.rs', opens('four'))
  fs.appendFileSync(path.join(t.dir, 'listed'), 'web_new::four\n')
  const every = ['helping::beside', 'helping::helped', 'plain::none', 'web_a::one', 'web_a::timed', 'web_a::two', 'web_b::three', 'web_new::four']
  const once = (done, why) => {
    assert.equal(done.status, 0, `${why}: ${done.all}`)
    assert.deepEqual(done.late, [], `${why}: none runs again`)
    assert.ok(done.phases.includes('tests') && !done.phases.some((p) => /late/.test(p)), `${why}: no phase of its own: ${done.phases}`)
    assert.doesNotMatch(done.all, /late answers/, `${why}: and no word of one`)
  }
  // Where git cannot say what changed, none runs either.
  const git = spawnSync('bash', ['-c', 'type -P git'], { encoding: 'utf8' }).stdout.trim()
  for (const fails of ['diff --no-renames', 'ls-files --others']) {
    t.write('bin/git', `#!/usr/bin/env bash\n[[ "$*" != *"${fails}"* ]] || exit 128\nexec ${git} "$@"\n`, 0o755)
    once(checked(t), `git ${fails} fails`)
  }
  fs.rmSync(path.join(t.work, 'bin/git'))
  const edited = checked(t)
  once(edited, 'a file edited and one added, in the working tree')
  assert.deepEqual(edited.tests.sort(), every, 'each test once')
  t.sh(['git', 'add', 'tests'])
  t.sh(['git', 'commit', '-q', '-m', 'test: two files'])
  once(checked(t, '--since', 'HEAD~1'), 'the range CI asks of')
  const shares = ['1/2', '2/2'].map((share) => checked(t, '--since', 'HEAD~1', '--tests-share', share))
  for (const share of shares) once(share, 'a share')
  assert.deepEqual(shares.flatMap((share) => share.tests).sort(), every, 'each test in one share, once')
})

const readJson = (file) => JSON.parse(fs.readFileSync(file, 'utf8'))
const LATE = 'tests with late answers'
const PHASES = [
  ['clippy', 1000, 1030, 60, 0, 2],
  ['build', 1030, 1040, 20, 0, 2],
  ['tests', 1040, 1100, 150],
]
const tsv = (phases) => phases.map((p) => `${p.join('\t')}\n`).join('')

test("ac160b: the gate tells no run with late answers apart, and still sets the check against a base's report that holds one", () => {
  const w = world('late-gate', { at: 'tested' })
  const base = reportOf('ST00', { dollars: 1, start: '2026-12-01T10:00:00Z', end: '2026-12-01T10:01:00Z', at: '2026-12-01T10:02:00Z' })
  base.head = w.sh(['git', 'rev-parse', 'origin/main'])
  const were = [...PHASES.map(([name, , , cpu]) => ({ name, cpu: name === 'tests' ? 50 : cpu })), { name: LATE, cpu: 5 }]
  base.suite = [{ machine: { id: os.hostname() }, checkout: '/another/worktree', warm: true, rust: true, crates: { clippy: 2, build: 2 }, wall_seconds: 142, late: { seconds: 42, cpu: 5 }, phases: were.map((p) => ({ ...p, seconds: 1 })) }]
  w.report('ST00', base)
  const dir = path.join(w.fake, 'check-junit')
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'phases.tsv'), tsv([...PHASES, [LATE, 1100, 1142, 90]]))
  builtToGate(w)
  const { suite } = readJson(path.join(w.records, `gate-${w.sh(['git', 'rev-parse', 'HEAD^{tree}'])}.json`))
  assert.ok(!('late' in suite), `no record of its own: ${JSON.stringify(suite.late)}`)
  assert.equal(suite.against, 'ST00', 'the base is read')
  assert.deepEqual(suite.grew, [{ name: 'tests', cpu: 150, before: 50 }, { name: LATE, cpu: 90, before: 5 }], 'and each phase both hold set against the other, none excused')
  const said = wholeGate(w)
  assert.equal(said.status, 0, said.err)
  lineOf(said.out + said.err, 'check:', 's wall')
  assert.doesNotMatch(said.out + said.err, /with late answers, |without them/, 'the check is told as one')
})

test("ac160b: the ci step and the report tell no run with late answers apart in a job", () => {
  const w = world('late-ci', { at: 'pushed' })
  const t = (s) => new Date(Date.parse('2026-12-19T10:00:00Z') + s * 1000).toISOString()
  w.answers({
    'runs.json': [{ databaseId: 31, name: 'ci', status: 'completed', conclusion: 'success', url: 'https://ci/31', startedAt: t(0), updatedAt: t(120) }],
    'jobs-31.json': { jobs: [{ name: 'check (linux, 1/2)', status: 'completed', conclusion: 'success', startedAt: t(1), completedAt: t(100), steps: [] }] },
  })
  const at = path.join(w.fake, 'artifacts-31', 'junit-check-linux-1-2')
  fs.mkdirSync(at, { recursive: true })
  fs.writeFileSync(path.join(at, 'phases.tsv'), tsv([...PHASES, [LATE, 1100, 1142, 60]]))
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.doesNotMatch(ci.out + ci.err, /late answers/)
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  for (const [file, of] of [['ci.json', (x) => x], ['report.json', (x) => x.ci]]) {
    const [job] = of(readJson(path.join(w.records, file))).runs[0].jobs
    assert.deepEqual([job.name, job.wall_seconds, 'late' in job], ['check (linux, 1/2)', 99, false], file)
  }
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
