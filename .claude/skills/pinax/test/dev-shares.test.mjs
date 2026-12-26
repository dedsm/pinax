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
import { jobsOf, sharesOf, workflowText } from './harness-workflow.mjs'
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
  write('tests/Cargo.toml', '[package]\nname = "pinax-spec"\nautotests = false\n\n[[test]]\nname = "spec"\npath = "spec.rs"\n')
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
  const linux = { first: 60, tests: { 'fake::bin a::h1': 100, 'fake::bin a::h2': 90, 'fake::bin a::m': 30 } }
  const macos = { first: 60, tests: { 'fake::bin a::h1': 90, 'fake::bin a::h2': 100, 'fake::bin a::m': 30 } }
  const local = { tests: { 'fake::bin a::h1': 50, 'fake::bin a::h2': 45, 'fake::bin a::l1': 40 } }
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
  const env = { ...envOf(path.dirname(work)), PINAX_SPEC_LATE: '700', NEXTEST_ATTEMPT_ID: 'run-1:fake::bin$web::ac1_a_page' }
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
    const dir = planted(name, TIMED, files)
    const ran = shares.map((share) => {
      const done = dev(dir, ['check', '--tests-share', share])
      assert.equal(done.status, 0, done.all)
      return done.ran
    })
    assert.deepEqual(ran.flat().sort(), [...TIMED].sort(), `${name}: every test, once`)
    assert.ok(ran.every((tests) => tests.length), `${name}: and none is left with nothing: ${JSON.stringify(ran)}`)
  }
})
