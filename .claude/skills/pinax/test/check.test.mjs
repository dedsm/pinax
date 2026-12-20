// The build loop's offline tests of how the full check runs its conformance checks (ST68): the runner `scripts/dev
// check` calls (scripts/conformance), driven on planted checks and a planted phase standing in for the Rust phases, and
// scripts/check.d/loop's report and shares on planted test files. `scripts/dev test
// .claude/skills/pinax/test/check.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'

const RUNNER = path.join(CHECKOUT, 'scripts/conformance')
const LOOP_CHECK = path.join(CHECKOUT, 'scripts/check.d/loop')
const BESIDE = '# check.d: beside the build'
// A planted script waits for a file another one writes, for at most 10 s.
const awaitFile = (file) => `for _ in $(seq 500); do [[ -e "$D/${file}" ]] && break; sleep 0.02; done; [[ -e "$D/${file}" ]] || exit 9`
// A planted script that never ends by itself: its own pid and its child's, written for the test to look for after.
const hang = (tag) => `echo $$ > "$D/${tag}.pid"; sleep 300 & echo $! > "$D/${tag}.child"; wait`

// A planted tree: scripts/check.d/<name> for each check ({ body, beside, exec }), and other files as given.
const tree = (name, checks, files = {}) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(dir, 'scripts/check.d'), { recursive: true })
  for (const [check, { body, beside = false, exec = true }] of Object.entries(checks)) {
    const text = `#!/usr/bin/env bash\n# A planted check.\n${beside ? `${BESIDE}\n` : ''}set -uo pipefail\n${body}\n`
    fs.writeFileSync(path.join(dir, 'scripts/check.d', check), text, { mode: exec ? 0o755 : 0o644 })
  }
  for (const [rel, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true })
    fs.writeFileSync(path.join(dir, rel), text, { mode: rel.endsWith('.mjs') ? 0o644 : 0o755 })
  }
  return dir
}
// The environment a planted run sees: none of this run's own test runner's or check's variables (a nested node --test
// would otherwise report to this run, and a report or a phase's time would land in the real check's folder).
const envOf = (dir, extra = {}) => {
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(NODE_TEST|CHECK_|LOOP_|PINAX_)/.test(k)) delete env[k]
  return { ...env, D: dir, ...extra }
}
// The runner, or a check, on a planted tree; a run past 60 s is ended (its status null), so a runner that waits for a
// planted check that never ends fails here rather than hanging the loop's tests.
const run = (dir, argv, extra = {}) => {
  const done = spawnSync(argv[0], argv.slice(1), { cwd: dir, env: envOf(dir, extra), encoding: 'utf8', timeout: 60000 })
  const out = done.stdout || ''
  const err = `${done.stderr || ''}${done.error ? `${done.error}\n` : ''}`
  return { status: done.status, out, err, all: out + err }
}
const pidIn = (dir, file) => Number(fs.readFileSync(path.join(dir, file), 'utf8').trim())
const alive = (pid) => {
  try {
    process.kill(pid, 0)
    return true
  } catch (e) {
    return e.code !== 'ESRCH'
  }
}
// Each text found in the output, each after the one before it.
const inOrder = (out, ...texts) => {
  let at = -1
  for (const t of texts) {
    const found = out.indexOf(t, at + 1)
    assert.ok(found > at, `${JSON.stringify(t)} after the text before it in:\n${out}`)
    at = found
  }
}

test('a check that needs no build starts beside the phase, and each check prints its output in its turn', () => {
  const dir = tree(
    'beside',
    {
      a: { body: 'echo "a says"' },
      b: { beside: true, body: 'touch "$D/b.started"; echo "b says"' },
      c: { exec: false, body: 'echo "c says"' },
    },
    // The phase ends only once b has started: b runs beside it, or the phase fails.
    { phase: `#!/usr/bin/env bash\n${awaitFile('b.started')}\necho "phase done"\n` },
  )
  const done = run(dir, [RUNNER, '--', './phase'])
  assert.equal(done.status, 0, done.all)
  inOrder(done.out, 'phase done', '== scripts/check.d/a', 'a says', '== scripts/check.d/b', 'b says')
  assert.doesNotMatch(done.all, /c says|check\.d\/c/)
})

test('a failing phase ends the check and every check still running, no process left behind', () => {
  const dir = tree('phase-fails', { a: { body: 'echo "a says"' }, b: { beside: true, body: hang('b') } }, {
    phase: `#!/usr/bin/env bash\n${awaitFile('b.child')}\necho "formatting differs"\nexit 7\n`,
  })
  const done = run(dir, [RUNNER, '--', './phase'])
  assert.equal(done.status, 7, done.all)
  assert.match(done.out, /formatting differs/)
  assert.doesNotMatch(done.all, /a says/)
  for (const file of ['b.pid', 'b.child']) assert.equal(alive(pidIn(dir, file)), false, `${file}'s process is gone`)
})

test('a failing check beside the phase ends the phase, its output printed', () => {
  const dir = tree('beside-fails', { b: { beside: true, body: `${awaitFile('phase.child')}\necho "b broke"\nexit 4` } }, {
    phase: `#!/usr/bin/env bash\n${hang('phase')}\n`,
  })
  const done = run(dir, [RUNNER, '--', './phase'])
  assert.equal(done.status, 4, done.all)
  inOrder(done.out, '== scripts/check.d/b', 'b broke')
  for (const file of ['phase.pid', 'phase.child']) assert.equal(alive(pidIn(dir, file)), false, `${file}'s process is gone`)
})

test('a failing check ends the checks after it, those started beside the build too', () => {
  const dir = tree('check-fails', { a: { body: `${awaitFile('b.child')}\necho "a broke"\nexit 5` }, b: { beside: true, body: hang('b') } })
  const done = run(dir, [RUNNER])
  assert.equal(done.status, 5, done.all)
  inOrder(done.out, '== scripts/check.d/a', 'a broke')
  assert.doesNotMatch(done.out, /== scripts\/check\.d\/b/)
  for (const file of ['b.pid', 'b.child']) assert.equal(alive(pidIn(dir, file)), false, `${file}'s process is gone`)
})

test('--without leaves a check out and says so; a name that is no check is a usage error', () => {
  const dir = tree('without', { a: { body: 'echo "a says"' }, b: { beside: true, body: 'touch "$D/b.started"; echo "b says"' } })
  const done = run(dir, [RUNNER, '--without', 'b'])
  assert.equal(done.status, 0, done.all)
  inOrder(done.out, '== scripts/check.d/a', 'a says', '== scripts/check.d/b: left out (--without)')
  assert.doesNotMatch(done.out, /b says/)
  assert.equal(fs.existsSync(path.join(dir, 'b.started')), false, 'b never ran')
  const wrong = run(dir, [RUNNER, '--without', 'nope'])
  assert.equal(wrong.status, 2, wrong.all)
  assert.match(wrong.err, /nope/)
  assert.doesNotMatch(wrong.out, /a says/)
})

test('the runner records when each conformance check started and ended where CHECK_TIMES names, one beside the build too', () => {
  // a runs in its turn, before b's, for longer than b, which started beside the build: b's end is when it ended, not
  // when the runner reached its turn after a.
  const dir = tree('times', { a: { body: 'sleep 1.5' }, b: { beside: true, body: 'sleep 0.3' }, c: { body: 'echo "c says"' } }, { phase: '#!/usr/bin/env bash\nsleep 0.1\n' })
  const times = path.join(dir, 'phases.tsv')
  const done = run(dir, [RUNNER, '--without', 'c', '--', './phase'], { CHECK_TIMES: times })
  assert.equal(done.status, 0, done.all)
  assert.ok(fs.existsSync(times), `the times written to CHECK_TIMES: ${done.all}`)
  const rows = fs
    .readFileSync(times, 'utf8')
    .split('\n')
    .filter(Boolean)
    .map((l) => l.split('\t'))
  assert.deepEqual(rows.map((r) => r[0]).sort(), ['scripts/check.d/a', 'scripts/check.d/b'], 'each check that ran, none left out')
  const wall = Object.fromEntries(rows.map(([name, start, end]) => [name, Number(end.replace(',', '.')) - Number(start.replace(',', '.'))]))
  assert.ok(wall['scripts/check.d/a'] >= 1.5 && wall['scripts/check.d/a'] < 30, `a's wall: ${wall['scripts/check.d/a']}`)
  assert.ok(wall['scripts/check.d/b'] >= 0.3 && wall['scripts/check.d/b'] < 1.4, `b's wall, beside the build, its own: ${wall['scripts/check.d/b']}`)
  // With no CHECK_TIMES, nothing is written.
  fs.rmSync(times)
  assert.equal(run(dir, [RUNNER, '--', './phase']).status, 0)
  assert.equal(fs.existsSync(times), false)
})

test("the runner records each check's own CPU beside its wall, never another process's", () => {
  // busy does a fixed amount of work in its turn (a few tenths of a CPU second, however loaded the machine: its own
  // CPU, never its wall); idle, beside the build, sleeps through it: its CPU is its own, near none.
  const spin = "awk 'BEGIN { for (i = 0; i < 5000000; i++) s += i }'"
  const dir = tree('cpu', { busy: { body: spin }, idle: { beside: true, body: 'sleep 1.5' } }, { phase: '#!/usr/bin/env bash\nsleep 0.1\n' })
  const times = path.join(dir, 'phases.tsv')
  const done = run(dir, [RUNNER, '--', './phase'], { CHECK_TIMES: times })
  assert.equal(done.status, 0, done.all)
  const rows = Object.fromEntries(
    fs
      .readFileSync(times, 'utf8')
      .split('\n')
      .filter(Boolean)
      .map((l) => l.split('\t'))
      .map(([name, ...rest]) => [name, rest]),
  )
  for (const [name, row] of Object.entries(rows)) {
    assert.equal(row.length, 3, `${name}: its start, its end and its own CPU, no load: ${row}`)
    assert.match(row[2], /^\d+\.\d{3}$/, `${name}'s own CPU in seconds: ${row}`)
  }
  assert.ok(Number(rows['scripts/check.d/busy'][2]) >= 0.1, `busy's own CPU: ${rows['scripts/check.d/busy']}`)
  assert.ok(Number(rows['scripts/check.d/idle'][2]) < 0.05, `idle's own CPU, busy's not counted: ${rows['scripts/check.d/idle']}`)
})

// The loop's check, copied into a planted tree whose loop test files are planted too.
const loopTree = (name, tests, files = {}) => {
  const planted = Object.fromEntries(Object.entries(tests).map(([n, text]) => [`.claude/skills/pinax/test/${n}.test.mjs`, text]))
  return tree(name, {}, { 'scripts/check.d/loop': fs.readFileSync(LOOP_CHECK, 'utf8'), ...planted, ...files })
}
const passing = (name) =>
  `import fs from 'node:fs'\nimport { test } from 'node:test'\ntest('${name} passes', () => { fs.appendFileSync(process.env.D + '/ran', '${name}\\n') })\n`

test("the loop's tests start beside the build, and their report is written whole or not at all", () => {
  const whole = loopTree('report-whole', { one: passing('one') })
  fs.mkdirSync(path.join(whole, 'junit'))
  const done = run(whole, [RUNNER], { CHECK_JUNIT: path.join(whole, 'junit') })
  assert.equal(done.status, 0, done.all)
  assert.deepEqual(fs.readdirSync(path.join(whole, 'junit')), ['loop.xml'])
  assert.match(fs.readFileSync(path.join(whole, 'junit/loop.xml'), 'utf8'), /<testcase name="one passes"[\s\S]*<\/testsuites>/)

  // A loop test still running when the phase fails: the check ends, the test's process with it, and no report.
  const hung = `import fs from 'node:fs'\nimport { test } from 'node:test'\ntest('hangs', () => new Promise(() => { fs.writeFileSync(process.env.D + '/node.pid', String(process.pid)); setInterval(() => {}, 1000) }))\n`
  const cut = loopTree('report-cut', { hangs: hung }, { phase: `#!/usr/bin/env bash\n${awaitFile('node.pid')}\nexit 6\n` })
  fs.mkdirSync(path.join(cut, 'junit'))
  const ended = run(cut, [RUNNER, '--', './phase'], { CHECK_JUNIT: path.join(cut, 'junit') })
  assert.equal(ended.status, 6, ended.all)
  assert.equal(fs.existsSync(path.join(cut, 'junit/loop.xml')), false, 'no loop.xml from a run cut short')
  assert.equal(alive(pidIn(cut, 'node.pid')), false, "the loop test's process is gone")
})

test("--shard <i>/<n> runs the i-th of n shares of the loop's test files, every file once across the shares", () => {
  const names = ['one', 'two', 'three']
  const dir = loopTree('shard', Object.fromEntries(names.map((n) => [n, passing(n)])))
  const files = names.map((n) => `.claude/skills/pinax/test/${n}.test.mjs`)
  const ran = []
  for (const share of ['1/2', '2/2']) {
    fs.rmSync(path.join(dir, 'ran'), { force: true })
    const done = run(dir, ['scripts/check.d/loop', '--shard', share, ...files])
    assert.equal(done.status, 0, done.all)
    const these = fs.existsSync(path.join(dir, 'ran')) ? fs.readFileSync(path.join(dir, 'ran'), 'utf8').split('\n').filter(Boolean) : []
    assert.ok(these.length > 0 && these.length < names.length, `share ${share} runs some of the files, not all: ${these}`)
    ran.push(...these)
  }
  assert.deepEqual([...ran].sort(), [...names].sort())
  // The files given, and none other, with no share.
  fs.rmSync(path.join(dir, 'ran'), { force: true })
  const given = run(dir, ['scripts/check.d/loop', files[1]])
  assert.equal(given.status, 0, given.all)
  assert.equal(fs.readFileSync(path.join(dir, 'ran'), 'utf8'), 'two\n')
  for (const wrong of ['3/2', '0/2', 'x', '']) {
    const refused = run(dir, ['scripts/check.d/loop', '--shard', wrong])
    assert.equal(refused.status, 2, `--shard ${JSON.stringify(wrong)}: ${refused.all}`)
  }
})

// A stand-in for cargo, logged a call a line in $D/cargo-calls: `nextest run` runs the planted tests ($D/tests, a name a
// line) as nextest's `--partition count:<i>/<n>` assigns them, round-robin (the k-th test, from 0, to share k mod n + 1),
// each test it runs appended to $D/ran; `clippy` and `build` asked for JSON messages print, as cargo does, a fresh
// dependency and a fresh workspace crate, as many workspace crates compiled as $D/crates says and as many dependencies
// compiled as $D/compiled says (none without them); every other command does nothing.
const FAKE_CARGO = `#!/usr/bin/env bash
echo "$*" >> "$D/cargo-calls"
if [[ $1 == clippy || $1 == build ]] && [[ " $* " == *" --message-format=json-render-diagnostics "* ]]; then
  echo '{"reason":"compiler-artifact","package_id":"registry+https://github.com/rust-lang/crates.io-index#fresh@1.0.0","fresh":true}'
  echo '{"reason":"compiler-artifact","package_id":"path+file:///w/crates/pinax-fresh#0.1.0","fresh":true}'
  for ((c = 0; c < $(cat "$D/crates" 2>/dev/null || echo 0); c++)); do
    echo '{"reason":"compiler-artifact","package_id":"path+file:///w/crates/pinax-c'$c'#0.1.0","fresh":false}'
  done
  for ((c = 0; c < $(cat "$D/compiled" 2>/dev/null || echo 0); c++)); do
    echo '{"reason":"compiler-artifact","package_id":"registry+https://github.com/rust-lang/crates.io-index#dep'$c'@1.0.0","fresh":false}'
  done
  echo '{"reason":"build-finished","success":true}'
fi
[[ $1 == nextest ]] || exit 0
i=1 n=1 args=("$@")
for ((a = 0; a < \${#args[@]}; a++)); do
  part=
  [[ \${args[a]} == --partition ]] && part=\${args[a + 1]}
  [[ \${args[a]} == --partition=* ]] && part=\${args[a]#--partition=}
  if [[ -n $part ]]; then
    [[ $part =~ ^count:([0-9]+)/([0-9]+)$ ]] || exit 3
    i=\${BASH_REMATCH[1]} n=\${BASH_REMATCH[2]}
  fi
done
k=0
while read -r t; do
  if ((k % n == i - 1)); then echo "$t" >> "$D/ran"; fi
  k=$((k + 1))
done < "$D/tests"
`
// The checkout's scripts/dev and its conformance runner in a planted tree, with a planted conformance check and a
// stand-in cargo, run as CI runs it (no sandbox; the dev shell's tools taken as there).
const devTree = (name, tests) => {
  const dir = tree(name, { one: { body: 'echo one >> "$D/checks"' } }, {
    'scripts/dev': fs.readFileSync(path.join(CHECKOUT, 'scripts/dev'), 'utf8'),
    'scripts/conformance': fs.readFileSync(RUNNER, 'utf8'),
    'bin/cargo': FAKE_CARGO,
    'target/debug/pinax-schemas': '#!/usr/bin/env bash\necho {}\n',
  })
  fs.writeFileSync(path.join(dir, 'tests'), tests.map((t) => `${t}\n`).join(''))
  return dir
}
const lines = (dir, file) => (fs.existsSync(path.join(dir, file)) ? fs.readFileSync(path.join(dir, file), 'utf8').split('\n').filter(Boolean) : [])
const dev = (dir, args) => {
  for (const f of ['ran', 'cargo-calls', 'checks']) fs.rmSync(path.join(dir, f), { force: true })
  return run(dir, ['scripts/dev', 'check', ...args], { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
}

test("scripts/dev check --tests-share <i>/<n> runs the i-th of n shares of the workspace's tests, every test in exactly one share", () => {
  const tests = ['a::one', 'a::two', 'b::three', 'b::four', 'c::five']
  const dir = devTree('tests-share', tests)
  const ran = []
  const calls = {}
  for (const share of ['1/2', '2/2']) {
    const done = dev(dir, ['--tests-share', share])
    assert.equal(done.status, 0, done.all)
    const these = lines(dir, 'ran')
    assert.ok(these.length > 0 && these.length < tests.length, `share ${share} runs some of the tests, not all: ${these}`)
    ran.push(...these)
    calls[share] = { cargo: lines(dir, 'cargo-calls').join('\n'), checks: lines(dir, 'checks') }
  }
  assert.deepEqual([...ran].sort(), [...tests].sort(), 'the shares together run every test once')
  // The build and its share of the tests in each; formatting, clippy and the conformance checks in the first share, the
  // doctests in the last, so no share pays for them twice.
  for (const share of ['1/2', '2/2']) assert.match(calls[share].cargo, /^build /m, `share ${share} builds`)
  assert.match(calls['1/2'].cargo, /^fmt --all --check$/m)
  assert.match(calls['1/2'].cargo, /^clippy /m)
  assert.deepEqual(calls['1/2'].checks, ['one'])
  assert.doesNotMatch(calls['1/2'].cargo, /--doc/)
  assert.match(calls['2/2'].cargo, /^test .*--doc/m)
  assert.doesNotMatch(calls['2/2'].cargo, /^fmt |^clippy /m)
  assert.deepEqual(calls['2/2'].checks, [])

  // With no share, every test and every phase.
  const whole = dev(dir, [])
  assert.equal(whole.status, 0, whole.all)
  assert.deepEqual(lines(dir, 'ran').sort(), [...tests].sort())
  assert.match(lines(dir, 'cargo-calls').join('\n'), /^clippy [\s\S]*^test .*--doc/m)
  assert.deepEqual(lines(dir, 'checks'), ['one'])

  for (const wrong of ['3/2', '0/2', 'x', '1/0']) {
    const refused = dev(dir, ['--tests-share', wrong])
    assert.equal(refused.status, 2, `--tests-share ${JSON.stringify(wrong)}: ${refused.all}`)
  }
})

test("scripts/dev check --junit writes each phase's and each check's own CPU, and the dependencies and the workspace's crates clippy and the build compiled", () => {
  const dir = devTree('phases-written', ['a::one'])
  const rowsOf = () =>
    Object.fromEntries(
      lines(dir, 'junit/phases.tsv')
        .map((l) => l.split('\t'))
        .map(([name, ...rest]) => [name, rest]),
    )
  fs.writeFileSync(path.join(dir, 'compiled'), '3')
  fs.writeFileSync(path.join(dir, 'crates'), '2')
  const cold = dev(dir, ['--junit', 'junit'])
  assert.equal(cold.status, 0, cold.all)
  const rows = rowsOf()
  assert.deepEqual(Object.keys(rows).sort(), ['build', 'clippy', 'doctests', 'formatting', 'scripts/check.d/one', 'tests'])
  for (const [name, [start, end, cpu]] of Object.entries(rows)) {
    assert.ok(Number(end) >= Number(start), `${name}: ${rows[name]}`)
    assert.match(cpu, /^\d+\.\d{3}$/, `${name} has its own CPU in seconds: ${rows[name]}`)
  }
  // Three dependencies and two of the workspace's crates compiled in each of clippy and the build, the fresh ones not
  // counted; no count for a phase that compiles nothing it says.
  assert.deepEqual(rows.clippy.slice(3), ['3', '2'])
  assert.deepEqual(rows.build.slice(3), ['3', '2'])
  for (const name of ['formatting', 'tests', 'doctests', 'scripts/check.d/one']) assert.equal(rows[name].length, 3, `${name}: ${rows[name]}`)

  fs.writeFileSync(path.join(dir, 'compiled'), '0')
  fs.writeFileSync(path.join(dir, 'crates'), '0')
  assert.equal(dev(dir, ['--junit', 'junit']).status, 0)
  assert.deepEqual(rowsOf().build.slice(3), ['0', '0'], 'a warm build that found every crate fresh compiled none')
})
