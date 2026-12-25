// The build loop's offline tests of what the full check records of the test suites' speed (ST104): each workspace
// test's and each loop test file's wall and own CPU, the machine it ran on, a fixed workload's speed factor, the load at
// each phase's start and end, and the loop steps each loop test file ran. Driven with the checkout's scripts/dev, its
// runner and its loop check in planted trees, a stand-in cargo running the planted tests as nextest runs them.
// `scripts/dev test .claude/skills/pinax/test/speed-check.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'
import { plantDriver, plantSandbox } from './harness-check.mjs'

// The environment a planted run sees: none of this run's own test runner's or check's variables.
const envOf = (dir, extra = {}) => {
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(NODE_TEST|CHECK_|LOOP_|PINAX_)/.test(k)) delete env[k]
  return { ...env, D: dir, ...extra }
}
const run = (dir, argv, extra = {}) => {
  const done = spawnSync(argv[0], argv.slice(1), { cwd: dir, env: envOf(dir, extra), encoding: 'utf8', timeout: 120000 })
  const out = done.stdout || ''
  const err = `${done.stderr || ''}${done.error ? `${done.error}\n` : ''}`
  return { status: done.status, out, err, all: out + err }
}

// A stand-in for cargo. `nextest run` runs each planted test ($D/listed, `<binary>::<name>` a line) as nextest does with
// the wrapper script the checkout's nextest config names for its profile: the wrapper's command line, then the test
// binary (bin/fake-test) with `--exact <name> --nocapture`, NEXTEST_ATTEMPT_ID naming the test as nextest does
// (`<run id>:<binary id>$<name>`). Every other command prints what the check reads of cargo and does nothing.
const FAKE_CARGO = `#!/usr/bin/env bash
if [[ $1 == clippy || $1 == build ]] && [[ " $* " == *" --message-format=json-render-diagnostics "* ]]; then
  echo '{"reason":"build-finished","success":true}'
fi
[[ $1 == nextest ]] || exit 0
wrapper=$(sed -n "s/.*command-line *= *'\\\\([^']*\\\\)'.*/\\\\1/p" scripts/nextest.toml | head -1)
[[ -n $wrapper ]] || { echo "no wrapper script in scripts/nextest.toml" >&2; exit 3; }
status=0
while read -r t; do
  binary=pinax-spec::\${t%%::*} name=\${t#*::}
  NEXTEST_ATTEMPT_ID="run-1:$binary\\$$name" "./$wrapper" bin/fake-test --exact "$name" --nocapture || status=100
done < "$D/listed"
exit $status
`
// A test binary: a test whose name holds `busy` spends about 0.4 s of CPU in a process it starts and waits for (the
// test's own CPU counts the processes it started); any other ends at once.
const FAKE_TEST = `#!/usr/bin/env bash
if [[ $2 == *busy* ]]; then node -e 'const end = process.cpuUsage().user + 400000; while (process.cpuUsage().user < end) {}'; fi
exit 0
`
// A loop test file that appends the loop steps it ran to LOOP_TEST_STEPS, as the harness does for each step a test
// runs, and spends CPU when `busy`, in a process it starts and waits for, as a loop test's steps and git do.
const loopFile = (name, steps = [], busy = false) =>
  `import fs from 'node:fs'\nimport { createRequire } from 'node:module'\nimport { test } from 'node:test'\nconst require_ = createRequire(import.meta.url)\ntest('${name} passes', () => {\n` +
  steps.map((s) => `  if (process.env.LOOP_TEST_STEPS) fs.appendFileSync(process.env.LOOP_TEST_STEPS, '${s}\\n')\n`).join('') +
  (busy ? "  require_('node:child_process').spawnSync(process.execPath, ['-e', 'const end = process.cpuUsage().user + 400000; while (process.cpuUsage().user < end) {}'])\n" : '') +
  `})\ntest('${name} passes again', () => {})\n`

// A planted repository holding the checkout's scripts (scripts/dev, its runner, its nextest config and whatever they
// call; the conformance checks the loop's alone), a stand-in cargo, the planted workspace tests and loop test files.
const speedTree = (name, tests, loopFiles) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(dir, 'scripts/check.d'), { recursive: true })
  for (const e of fs.readdirSync(path.join(CHECKOUT, 'scripts'), { withFileTypes: true })) {
    if (e.isFile()) fs.copyFileSync(path.join(CHECKOUT, 'scripts', e.name), path.join(dir, 'scripts', e.name))
  }
  plantDriver(dir)
  fs.copyFileSync(path.join(CHECKOUT, 'scripts/check.d/loop'), path.join(dir, 'scripts/check.d/loop'))
  fs.mkdirSync(path.join(dir, 'bin'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'bin/cargo'), FAKE_CARGO, { mode: 0o755 })
  plantSandbox(path.join(dir, 'bin'))
  fs.writeFileSync(path.join(dir, 'bin/fake-test'), FAKE_TEST, { mode: 0o755 })
  fs.mkdirSync(path.join(dir, 'target/debug'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'target/debug/pinax-schemas'), '#!/usr/bin/env bash\necho {}\n', { mode: 0o755 })
  fs.writeFileSync(path.join(dir, 'listed'), tests.map((t) => `${t}\n`).join(''))
  const at = path.join(dir, '.claude/skills/pinax/test')
  fs.mkdirSync(at, { recursive: true })
  for (const [file, text] of Object.entries(loopFiles)) fs.writeFileSync(path.join(at, file), text)
  const init = spawnSync('git', ['init', '-q'], { cwd: dir, encoding: 'utf8' })
  if (init.status !== 0) throw new Error(`setting up the test: git init failed: ${init.stderr}`)
  return dir
}
const check = (dir) => run(dir, ['scripts/dev', 'check', '--junit', 'junit'], { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
const rowsOf = (dir, file) =>
  fs.existsSync(path.join(dir, file))
    ? fs
        .readFileSync(path.join(dir, file), 'utf8')
        .split('\n')
        .filter(Boolean)
        .map((l) => l.split('\t'))
    : []
const machineOf = (dir) => JSON.parse(fs.readFileSync(path.join(dir, 'junit/machine.json'), 'utf8'))

// One planted check, shared by the tests below: it costs seconds of CPU, which each would pay again.
let planted = null
const checked = () => {
  if (planted) return planted
  const dir = speedTree('speed-check', ['a::idle', 'a::busy', 'b::idle'], {
    'one.test.mjs': loopFile('one', ['gate', 'red', 'gate']),
    'two.test.mjs': loopFile('two', [], true),
  })
  const done = check(dir)
  planted = { dir, done }
  return planted
}

test("ac104a: the full check records each workspace test's and each loop test file's wall and own CPU, the processes it started included", () => {
  const { dir, done } = checked()
  assert.equal(done.status, 0, done.all)
  const rows = rowsOf(dir, 'junit/tests.tsv')
  const cargo = Object.fromEntries(rows.filter((r) => r[0] === 'cargo').map((r) => [r[1], r]))
  assert.deepEqual(Object.keys(cargo).sort(), ['pinax-spec::a busy', 'pinax-spec::a idle', 'pinax-spec::b idle'], JSON.stringify(rows))
  for (const [name, [, , wall, cpu]] of Object.entries(cargo)) {
    assert.match(wall, /^\d+\.\d{3}$/, `${name}: its wall in seconds`)
    assert.match(cpu, /^\d+\.\d{3}$/, `${name}: its own CPU in seconds`)
  }
  assert.ok(Number(cargo['pinax-spec::a busy'][3]) >= 0.3, `the CPU of the process the test started counts: ${cargo['pinax-spec::a busy']}`)
  assert.ok(Number(cargo['pinax-spec::a idle'][3]) < Number(cargo['pinax-spec::a busy'][3]), "a test's CPU is its own, never another's")

  const loop = Object.fromEntries(rows.filter((r) => r[0] === 'loop').map((r) => [r[1], r]))
  assert.deepEqual(Object.keys(loop).sort(), ['one.test.mjs', 'two.test.mjs'], 'one row for each loop test file')
  assert.ok(Number(loop['two.test.mjs'][3]) >= 0.3, `a file's CPU counts the processes it started: ${loop['two.test.mjs']}`)
  assert.ok(Number(loop['one.test.mjs'][3]) < Number(loop['two.test.mjs'][3]))
  for (const r of Object.values(loop)) assert.match(r[2], /^\d+\.\d{3}$/, `its wall: ${r}`)
  // The loop's report is still whole: each test of each file.
  const xml = fs.readFileSync(path.join(dir, 'junit/loop.xml'), 'utf8')
  for (const t of ['one passes', 'one passes again', 'two passes', 'two passes again']) assert.match(xml, new RegExp(`<testcase name="${t}"`), xml)
  assert.match(xml, /^<\?xml[^>]*>\s*<testsuites>[\s\S]*<\/testsuites>\s*$/, 'one report, whole')
})

test('ac104a: the full check records the machine it ran on and the load at each phase\'s start and end', () => {
  const { dir, done } = checked()
  assert.equal(done.status, 0, done.all)
  const m = machineOf(dir)
  assert.equal(typeof m.id, 'string', `an identity of its system: ${JSON.stringify(m)}`)
  assert.ok(m.id.length > 0)
  assert.equal(m.os, process.platform)
  assert.equal(m.cpu, (os.cpus()[0]?.model || 'unknown').trim(), 'its processor model')
  assert.ok(Number.isInteger(m.cores) && m.cores >= 1, 'its core count')
  assert.equal(typeof m.kind, 'string', 'the kind of machine, which CI runners of one label share')
  assert.ok(m.power && 'governor' in m.power && 'profile' in m.power, `its power state, each null where unreadable: ${JSON.stringify(m.power)}`)
  // What this system says of its power state, where it says it.
  const said = (file) => {
    try {
      return fs.readFileSync(file, 'utf8').trim() || null
    } catch {
      return null
    }
  }
  assert.equal(m.power.governor, said('/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor'))
  assert.equal(m.power.profile, said('/sys/firmware/acpi/platform_profile'))
  const clocks = os.cpus().map((c) => c.speed).filter((x) => x > 0)
  if (clocks.length) assert.ok(m.clock_mhz > 0, 'the clock at the time, where the system gives it')
  else assert.equal(m.clock_mhz, null)
  // The load before the check began, which marks a run noisy: the check's own work is no other program's.
  assert.ok(Number.isFinite(m.load) && m.load >= 0, `the load when the check began: ${m.load}`)
  const phases = rowsOf(dir, 'junit/phases.tsv')
  assert.ok(phases.length >= 4, JSON.stringify(phases))
  for (const p of phases) {
    // The phase, its start, end and own CPU, what it compiled (empty when it counts none), and the load at its start and end.
    assert.equal(p.length, 8, `every row has its loads: ${p.join(' | ')}`)
    for (const load of p.slice(6)) assert.match(load, /^\d+(\.\d+)?$/, `${p[0]}: a load average`)
  }
  // The system's load, read: a machine running this suite is never idle to the last digit.
  if (os.loadavg()[0] > 0.05) assert.ok(phases.some((p) => Number(p[6]) > 0 || Number(p[7]) > 0), 'the loads are read, not written as 0')
})

test("ac104b: each check first times a fixed workload, this run's speed factor on this machine in this state", () => {
  const { dir, done } = checked()
  assert.equal(done.status, 0, done.all)
  const { speed } = machineOf(dir)
  assert.ok(speed && speed.seconds > 0 && speed.factor > 0, `the workload's CPU and its factor: ${JSON.stringify(speed)}`)
  assert.ok(speed.reference > 0, 'the reference the factor divides by')
  assert.equal(Math.round((speed.seconds / speed.reference) * 1000) / 1000, Math.round(speed.factor * 1000) / 1000)
  const first = Math.min(...rowsOf(dir, 'junit/phases.tsv').map((p) => Number(p[1])))
  assert.ok(speed.at <= first, `timed before any phase started: ${speed.at} vs ${first}`)
})

test('ac104c: the check records the loop steps each loop test file ran', () => {
  const { dir, done } = checked()
  assert.equal(done.status, 0, done.all)
  const loop = Object.fromEntries(rowsOf(dir, 'junit/tests.tsv').filter((r) => r[0] === 'loop').map((r) => [r[1], r]))
  assert.equal(loop['one.test.mjs'][4], 'gate:2,red:1', `each step and how many times: ${loop['one.test.mjs']}`)
  assert.equal(loop['two.test.mjs'][4], '', 'a file that ran no step')
})

test("the loop check's shares and a failing file keep their verdicts, run file by file", () => {
  const dir = speedTree('speed-shard', [], {
    'a.test.mjs': loopFile('a'),
    'b.test.mjs': loopFile('b'),
    'c.test.mjs': "import { test } from 'node:test'\nimport assert from 'node:assert/strict'\ntest('c fails', () => assert.equal(1, 2))\n",
  })
  fs.mkdirSync(path.join(dir, 'out'))
  const failed = run(dir, ['scripts/check.d/loop'], { CHECK_JUNIT: path.join(dir, 'out') })
  assert.notEqual(failed.status, 0, 'a failing file fails the check')
  assert.match(failed.all, /c fails/)
  assert.match(fs.readFileSync(path.join(dir, 'out/loop.xml'), 'utf8'), /<testcase name="c fails"[\s\S]*<failure/)
  const ran = []
  for (const share of ['1/2', '2/2']) {
    const done = run(dir, ['scripts/check.d/loop', '--shard', share, '.claude/skills/pinax/test/a.test.mjs', '.claude/skills/pinax/test/b.test.mjs'])
    assert.equal(done.status, 0, done.all)
    ran.push(...[...done.out.matchAll(/(\w) passes again/g)].map((m) => m[1]))
  }
  assert.deepEqual([...new Set(ran)].sort(), ['a', 'b'], 'the shares together run each file once')
})
