// The build loop's offline tests of how `scripts/dev` runs the black-box tests: a test file and a test of it run alone
// by their paths, and the check's shares balanced by the tests' measured time. Driven with a stand-in cargo in planted
// trees, as CI runs it. `scripts/dev test .claude/skills/pinax/test/dev-shares.test.mjs`, and every file of the folder
// in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'
import { jobsOf, scriptOf, sharesOf, stepsOf, workflowText } from './harness-workflow.mjs'
import { envOf, FAKE_CARGO, lines, plantDriver, plantSandbox } from './harness-check.mjs'

// The checkout's scripts/dev, its conformance runner and every script of scripts/ it reads, in a planted repository with
// a stand-in cargo, the black-box tests' crate (tests/Cargo.toml, a file a test file); beside it, the stand-in's records
// and the planted tests' names. The tree, which scripts/dev runs in.
const planted = (name, tests, files = {}) => {
  const dir = path.join(BASE, name)
  const work = path.join(dir, 'work')
  fs.rmSync(dir, { recursive: true, force: true })
  const write = (rel, text, mode = 0o644) => {
    fs.mkdirSync(path.dirname(path.join(work, rel)), { recursive: true })
    fs.writeFileSync(path.join(work, rel), text, { mode })
  }
  for (const entry of fs.readdirSync(path.join(CHECKOUT, 'scripts'), { withFileTypes: true })) {
    if (!entry.isFile()) continue
    const from = path.join(CHECKOUT, 'scripts', entry.name)
    write(`scripts/${entry.name}`, fs.readFileSync(from, 'utf8'), fs.statSync(from).mode & 0o777)
  }
  plantDriver(work)
  write('scripts/check.d/one', '#!/usr/bin/env bash\necho one >> "$D/checks"\n', 0o755)
  write('bin/cargo', FAKE_CARGO, 0o755)
  plantSandbox(path.join(work, 'bin'))
  write('target/debug/pinax-schemas', '#!/usr/bin/env bash\necho {}\n', 0o755)
  for (const file of new Set(tests.map((t) => t.split('::')[0]))) write(`tests/tests/${file}.rs`, '#[test]\nfn one() {}\n')
  write('.gitignore', 'tmp/\ntarget/\nbin/\n')
  for (const [rel, text] of Object.entries(files)) write(rel, text)
  fs.writeFileSync(path.join(dir, 'listed'), tests.map((t) => `${t}\n`).join(''))
  const init = spawnSync('git', ['init', '-q'], { cwd: work, encoding: 'utf8' })
  if (init.status !== 0) throw new Error(`setting up the test: git init failed: ${init.stderr}`)
  return work
}
const dev = (work, args) => {
  const dir = path.dirname(work)
  for (const f of ['ran', 'cargo-calls', 'checks']) fs.rmSync(path.join(dir, f), { force: true })
  const done = spawnSync(path.join(work, 'scripts/dev'), args, {
    cwd: work,
    env: envOf(dir, { PATH: `${path.join(work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' }),
    encoding: 'utf8',
    timeout: 60000,
  })
  return { status: done.status, all: `${done.stdout || ''}${done.stderr || ''}`, ran: lines(dir, 'ran').sort() }
}

test('ac106b: a black-box test file, and one test of it, still run alone by their paths', () => {
  const dir = planted('dev-test-alone', ['a::one', 'a::two', 'b::one'])
  let done = dev(dir, ['test', 'tests/tests/a.rs'])
  assert.equal(done.status, 0, done.all)
  assert.deepEqual(done.ran, ['a::one', 'a::two'], 'a file runs its own tests, none of another file')
  done = dev(dir, ['test', 'tests/tests/a.rs::two'])
  assert.equal(done.status, 0, done.all)
  assert.deepEqual(done.ran, ['a::two'], 'a test by its file and name runs alone')
  done = dev(dir, ['test', 'tests/tests/b.rs::one', 'tests/tests/a.rs::one'])
  assert.equal(done.status, 0, done.all)
  assert.deepEqual(done.ran, ['a::one', 'b::one'], 'a test named in each of two files runs, the namesake in the other file not')
})

// Three tests CI timed on this platform's runners (h1, h2 and m: each platform's times its own), one timed only on a
// machine here (l1), at half its CI time as the tests timed both ways are, and four tests with no measure; share 1 also
// carries formatting, clippy and the conformance checks (`first`). Balanced, on Linux: share 1 holds its own minute,
// h2 and m (180), share 2 h1 and l1 scaled (180). Each measure decides where a test goes: by count, or with the first
// share's own load left out, h1 and h2 would share a side; l1 taken unscaled, or left unmeasured, would move m.
const HEAVY = ['a::h1', 'a::h2', 'a::l1', 'a::m']
const TIMED = ['a::h1', 'a::h2', 'a::l1', 'a::m', 'a::u1', 'a::u2', 'a::u3', 'a::u4']
const times = () => {
  const linux = { first: 60, tests: { 'pinax-spec::spec a::h1': 100, 'pinax-spec::spec a::h2': 90, 'pinax-spec::spec a::m': 30 } }
  const macos = { first: 60, tests: { 'pinax-spec::spec a::h1': 90, 'pinax-spec::spec a::h2': 100, 'pinax-spec::spec a::m': 30 } }
  const local = { tests: { 'pinax-spec::spec a::h1': 50, 'pinax-spec::spec a::h2': 45, 'pinax-spec::spec a::l1': 40 } }
  return JSON.stringify({ linux, macos, local })
}
// What each share holds of the measured tests on the platform this runs on: macOS's times swap h1's and h2's.
const EXPECTED = process.platform === 'darwin' ? { '1/2': ['a::h1', 'a::m'], '2/2': ['a::h2', 'a::l1'] } : { '1/2': ['a::h2', 'a::m'], '2/2': ['a::h1', 'a::l1'] }

test('ac168f: scripts/dev test takes no run with late answers: --late is refused as any unknown flag is, and the help does not list it', () => {
  const work = planted('no-late-run', ['web::ac1_a_page'])
  const file = 'tests/tests/web.rs'
  const [late, unknown, help] = [['test', '--late', '700', file], ['test', '--unknown', '700', file], ['--help']].map((args) => dev(work, args))
  assert.equal(unknown.status, 2, unknown.all)
  assert.equal(late.status, 2, 'a run with late answers is made')
  assert.deepEqual([late.all, late.ran], [unknown.all, []])
  assert.match(help.all, /scripts\/dev test /)
  assert.doesNotMatch(help.all, /--late|late[ _]answers|later than it was sent/)
  // Nothing of it is left behind the flag: neither its script nor what named a test that failed in one.
  assert.ok(!fs.existsSync(path.join(work, 'scripts/late.mjs')), 'the script that chose its tests is there')
  const env = { ...envOf(path.dirname(work)), PINAX_SPEC_LATE: '700', NEXTEST_ATTEMPT_ID: 'run-1:pinax-spec::spec$web::ac1_a_page' }
  const failed = spawnSync('scripts/nextest-timed', ['false'], { cwd: work, env, encoding: 'utf8' })
  assert.deepEqual([failed.status, failed.stderr], [1, ''])
})

test("ac106d: the check's shares are balanced by the tests' measured time, the first share's own phases counted, every test in exactly one share", () => {
  const dir = planted('dev-shares-timed', TIMED, { 'scripts/test-times.json': times() })
  const shares = {}
  for (const share of ['1/2', '2/2']) {
    const done = dev(dir, ['check', '--tests-share', share])
    assert.equal(done.status, 0, done.all)
    shares[share] = done.ran
  }
  assert.deepEqual([...shares['1/2'], ...shares['2/2']].sort(), [...TIMED].sort(), 'every test runs in exactly one share')
  for (const share of ['1/2', '2/2']) {
    assert.deepEqual(shares[share].filter((t) => HEAVY.includes(t)), EXPECTED[share], `share ${share} holds the measured tests that balance the two on ${process.platform}: ${shares[share]}`)
  }
  const unmeasured = (s) => shares[s].filter((t) => /::u\d$/.test(t)).length
  assert.deepEqual([unmeasured('1/2'), unmeasured('2/2')], [2, 2], 'the tests with no measure are placed by count')
})

// Every kind of test but the black-box program's: a crate's unit tests, its own test file's, and those beside the program.
const UNITS = ['unit::a', 'unit::b', 'unit_file::a', 'unit_spec::a']
const [EVERY_TEST, BLACK_BOX_ALONE] = [/^nextest .* --workspace /, /^nextest .* -p pinax-spec --test spec /]
const nextests = (work) => lines(path.dirname(work), 'cargo-calls').filter((c) => /^nextest /.test(c))

test("ac176a: the crates' unit tests are built and run in share 1 alone, and any number of shares hold every test once", () => {
  const all = [...UNITS, ...TIMED, 'b::one', 'b::two']
  const work = planted('dev-shares-units', all, { 'scripts/test-times.json': times() })
  for (const n of [1, 2, 6]) {
    const ran = Array.from({ length: n }, (_, k) => {
      const share = `${k + 1}/${n}`
      const done = dev(work, ['check', '--tests-share', share])
      assert.equal(done.status, 0, done.all)
      const calls = nextests(work)
      assert.ok(calls.length, share)
      for (const call of calls) assert.match(call, k === 0 ? EVERY_TEST : BLACK_BOX_ALONE, `${share}: ${call}`)
      return done.ran
    })
    assert.deepEqual(ran.flat().sort(), [...all].sort(), `${n} shares: every test, once`)
    assert.deepEqual(ran[0].filter((t) => UNITS.includes(t)), UNITS, `${n} shares: the unit tests in the first`)
  }
})

test("ac176b: the unit tests' measured times count in share 1's load", () => {
  // The minute share 1 carries in times() is here one unit test's time, so the shares balance as they do there.
  const timed = JSON.parse(times())
  for (const on of ['linux', 'macos']) timed[on] = { first: 0, tests: { ...timed[on].tests, 'pinax-fake unit::a': 60 } }
  const work = planted('dev-shares-units-load', [...UNITS, ...TIMED], { 'scripts/test-times.json': JSON.stringify(timed) })
  for (const share of ['1/2', '2/2']) {
    const done = dev(work, ['check', '--tests-share', share])
    assert.equal(done.status, 0, done.all)
    assert.deepEqual(done.ran.filter((t) => HEAVY.includes(t)), EXPECTED[share], share)
  }
})

// A CI check job's reports, as scripts/dev check --junit writes them: each phase its wall in seconds, one after another.
const reports = (work, name, phases, tests) => {
  const dir = path.join(path.dirname(work), name)
  fs.mkdirSync(dir)
  let at = 1000
  const rows = phases.map(([phase, wall]) => [phase, at, (at += wall), 1, '', '', 0, 0].join('\t'))
  fs.writeFileSync(path.join(dir, 'machine.json'), JSON.stringify({ os: 'linux', cores: 4 }))
  fs.writeFileSync(path.join(dir, 'phases.tsv'), rows.map((r) => `${r}\n`).join(''))
  fs.writeFileSync(path.join(dir, 'tests.tsv'), tests.map(([test, wall]) => `cargo\t${test}\t${wall}\t1\n`).join(''))
  return ['--ci', dir]
}

test("ac176b: scripts/test-times works share 1's own load out from CI's reports, what building the unit tests takes it longer in it", () => {
  const refreshed = (name, jobs) => {
    const work = planted(name, TIMED)
    const args = jobs.flatMap(([phases, tests], i) => reports(work, `job-${i}`, phases, tests))
    const done = spawnSync(path.join(work, 'scripts/test-times'), args, { encoding: 'utf8' })
    assert.equal(done.status, 0, done.stderr)
    return JSON.parse(fs.readFileSync(path.join(work, 'scripts/test-times.json'), 'utf8')).linux
  }
  const first = (built) => [['formatting', 2], ['clippy', 20], ['build', 30], ...built, ['tests', 90], ['scripts/check.d/one', 3]]
  const other = (built) => [['build', 30], ...built, ['tests', 90]]
  const unit = ['pinax-fake unit::a', 0.5]
  // Share 1's own 25 s, and 60 s of the tests' build against the others' 20 s on average, on 4 cores.
  const linux = refreshed('test-times-built', [
    [first([['tests (built)', 60]]), [unit]],
    [other([['tests (built)', 15]]), [['pinax-spec::spec a::h1', 5]]],
    [other([['tests (built)', 25]]), []],
  ])
  assert.deepEqual(linux, { first: (25 + 40) * 4, tests: { 'pinax-fake unit::a': 0.5, 'pinax-spec::spec a::h1': 5 } })
  // With no other share's report, nothing says how much longer it takes: its own phases alone.
  assert.equal(refreshed('test-times-alone', [[first([['tests (built)', 60]]), [unit]]]).first, 25 * 4)
})

test("ac181a: scripts/test-times takes a desk's times as measured, whatever factor its report gives", () => {
  const work = planted('test-times-local', TIMED)
  const dirs = [[0.5, 6], [2, 8]].map(([factor, cpu], i) => {
    const dir = path.join(path.dirname(work), `desk-${i}`)
    fs.mkdirSync(dir)
    fs.writeFileSync(path.join(dir, 'machine.json'), JSON.stringify({ os: 'linux', cores: 24, speed: { factor } }))
    fs.writeFileSync(path.join(dir, 'tests.tsv'), `cargo\tpinax-spec::spec a::h1\t99\t${cpu}\nloop\tgate.test.mjs\t9\t9\n`)
    return ['--local', dir]
  })
  const done = spawnSync(path.join(work, 'scripts/test-times'), dirs.flat(), { encoding: 'utf8' })
  assert.equal(done.status, 0, done.stderr)
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(work, 'scripts/test-times.json'), 'utf8')).local, { tests: { 'pinax-spec::spec a::h1': 7 } })
})

test("ac176b, ac176e: each share's own report holds how long its tests took to build, by the name scripts/test-times reads, and the dependencies that compiled", () => {
  const work = planted('dev-shares-reports', [...UNITS, ...TIMED])
  fs.writeFileSync(path.join(path.dirname(work), 'compiled'), '3\n')
  for (const share of ['1/2', '2/2']) {
    const done = dev(work, ['check', '--tests-share', share, '--junit', 'tmp/junit'])
    assert.equal(done.status, 0, done.all)
    const rows = lines(work, 'tmp/junit/phases.tsv').map((l) => l.split('\t')).filter(([name]) => name === 'tests (built)')
    assert.equal(rows.length, 1, share)
    assert.ok(Number(rows[0][2]) >= Number(rows[0][1]), share)
    assert.equal(rows[0][4], '3', `${share}: the dependencies its tests' build compiled`)
  }
})

test("ac176e: only share 1 of a push to main saves the compile cache, and it builds first what every other share builds", () => {
  const jobs = jobsOf(workflowText('ci.yml'))
  const event = { pull_request: 'pull_request', push: 'push' }
  for (const name of ['linux', 'macos']) {
    const caches = stepsOf(workflowText('ci.yml'), jobs[name]).filter((s) => /uses: Swatinem\/rust-cache@/.test(s))
    assert.equal(caches.length, 1, name)
    const [, said] = caches[0].match(/^          save-if: \$\{\{ (.*) \}\}$/m) || []
    assert.ok(said, `${name} says when it saves`)
    const saves = (on, share) =>
      new Function('github', 'matrix', 'startsWith', `return Boolean(${said})`)({ event_name: on, ref: on === 'push' ? 'refs/heads/main' : 'refs/pull/1/merge' }, { share }, (a, b) => a.startsWith(b))
    for (const share of sharesOf(jobs[name])) {
      assert.equal(saves(event.push, share), share.startsWith('1/'), `${name}, a push, ${share}`)
      assert.equal(saves(event.pull_request, share), false, `${name}, a pull request, ${share}`)
    }
  }
  // The check's own step, run as the job runs it, `nix develop -c` standing for the command after it.
  const work = planted('dev-shares-cache', [...UNITS, ...TIMED], { 'scripts/test-times.json': times(), 'bin/nix': '#!/usr/bin/env bash\nexec "${@:3}"\n' })
  fs.chmodSync(path.join(work, 'bin/nix'), 0o755)
  // The loop's tests, which the step leaves out by name.
  fs.copyFileSync(path.join(work, 'scripts/check.d/one'), path.join(work, 'scripts/check.d/loop'))
  const built = (name, on, what, share) => {
    const step = stepsOf(workflowText('ci.yml'), jobs[name]).find((s) => /scripts\/dev check --without loop/.test(s))
    const dir = path.dirname(work)
    fs.rmSync(path.join(dir, 'cargo-calls'), { force: true })
    const env = { PATH: `${path.join(work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true', EVENT: on, WHAT: what, SHARE: share, BASE: '' }
    const done = spawnSync('bash', ['-e', '-c', scriptOf(step)], { cwd: work, env: envOf(dir, env), encoding: 'utf8', timeout: 60000 })
    assert.equal(done.status, 0, `${done.stdout}${done.stderr}`)
    return nextests(work)
  }
  for (const name of ['linux', 'macos']) {
    const [one, two] = sharesOf(jobs[name])
    for (const what of ['all', 'merge']) {
      const calls = built(name, event.push, what, one)
      assert.match(calls[0], BLACK_BOX_ALONE, `${name}, ${what}: first what the others build: ${calls.join('\n')}`)
      assert.match(calls[0], / --no-run/, 'built, not run')
      assert.ok(calls.slice(1).length && calls.slice(1).every((c) => EVERY_TEST.test(c)), `${name}, ${what}: then its own: ${calls.join('\n')}`)
      assert.equal(calls.some((c) => / run /.test(c) && !/ --no-run/.test(c)), what === 'all', `${name}, ${what}: whether its tests run`)
    }
    // What saves nothing builds nothing for the others.
    assert.ok(built(name, event.pull_request, 'all', one).every((c) => EVERY_TEST.test(c)), name)
    assert.ok(built(name, event.push, 'all', two).every((c) => BLACK_BOX_ALONE.test(c)), name)
  }
})

test('ac106d: with no measure at all, the shares are placed by count, every test in exactly one share', () => {
  const dir = planted('dev-shares-untimed', TIMED)
  const shares = {}
  for (const share of ['1/2', '2/2']) {
    const done = dev(dir, ['check', '--tests-share', share])
    assert.equal(done.status, 0, done.all)
    shares[share] = done.ran
  }
  assert.deepEqual([...shares['1/2'], ...shares['2/2']].sort(), [...TIMED].sort())
  assert.deepEqual([shares['1/2'].length, shares['2/2'].length], [4, 4])
})

test("ac160a: CI's Linux check runs the workspace's tests in more shares than two, each test in exactly one", () => {
  const shares = sharesOf(jobsOf(workflowText('ci.yml')).linux)
  assert.ok(shares.length > 2, `more than two: ${shares}`)
  assert.deepEqual(shares, shares.map((_, i) => `${i + 1}/${shares.length}`), 'each share of them once')
  for (const [name, files] of [['dev-shares-ci', { 'scripts/test-times.json': times() }], ['dev-shares-ci-untimed', {}]]) {
    const tests = [...TIMED, ...shares.map((_, i) => `b::u${i}`)]
    const dir = planted(name, tests, files)
    const ran = shares.map((share) => {
      const done = dev(dir, ['check', '--tests-share', share])
      assert.equal(done.status, 0, done.all)
      return done.ran
    })
    assert.deepEqual(ran.flat().sort(), [...tests].sort(), `${name}: every test, once`)
    assert.ok(ran.every((tests) => tests.length), `${name}: and none is left with nothing: ${JSON.stringify(ran)}`)
  }
})
