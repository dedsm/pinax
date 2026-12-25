// The build loop's offline tests of the browser a run of the tests shares (ST153), as scripts/dev gives it to each kind
// of run: one started once a test asks, whatever the run, closed at the run's end, its CPU in the tests' phase and in a
// line of its own beside the tests'. Driven with a stand-in cargo, drawing program and Playwright in a planted tree
// (what the real one does for a test is tests/tests/browser.rs's).
// `scripts/dev test .claude/skills/pinax/test/run-browser.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'
import { envOf, lines } from './harness-check.mjs'

// A program that runs tests: each of $D/asking's (a line a test) asks for the browser of the run, and notes what it is
// told; it fails when $D/fails is there. Then it notes what it was run with.
const TESTS = `#!/usr/bin/env bash
while read -r t; do
  node -e '
    const asked = require("net").connect(process.env.PINAX_RUN_BROWSER ?? "/no-browser-of-the-run")
    const note = (said) => require("fs").appendFileSync(process.env.D + "/told", said + "\\n") ?? process.exit()
    asked.on("data", (said) => note(String(said).trim())).on("error", (e) => note(e.message))'
done < "$D/asking"
echo "ran $*" >> "$D/ran"
[[ ! -e $D/fails ]] || exit 100
`
const CARGO = `#!/usr/bin/env bash
[[ $1 != --offline ]] || shift
if [[ $1 == build ]]; then mkdir -p target/debug; cp bin/tests target/debug/pinax-pictures; fi
if [[ $1 == nextest && $2 == list ]]; then echo "pinax-spec::spec a::one"; exit; fi
[[ $1 == nextest ]] || exit 0
exec bin/tests "$@"
`
// The sandbox runs what follows its own options, as bwrap does.
const BWRAP = `#!/usr/bin/env bash
while [[ $1 != */scripts/dev ]]; do shift; done
: > "$D/inside"
"$@"; status=$?
rm -f "$D/inside"
exit $status
`
// Playwright's place, which notes the variables it is given and has none that names the tree. When $D/spends is there its
// browser spends 0.4 s of CPU in a process of its own, which it waits for.
const PLAYWRIGHT = `const fs = require('fs')
const tree = require('path').join(__dirname, '../../..')
const note = (what) => fs.appendFileSync(tree + '/browser', what + '\\n')
exports.chromium = {
  launchServer: async (options) => {
    note('started on ' + options.host + ' with ' + options.args + (fs.existsSync(tree + '/inside') ? ', in the sandbox' : ''))
    fs.writeFileSync(tree + '/given', JSON.stringify(process.env))
    if (fs.existsSync(tree + '/spends')) require('child_process').spawnSync(process.execPath, ['-e', 'const end = process.cpuUsage().user + 400000; while (process.cpuUsage().user < end) {}'])
    return { wsEndpoint: () => 'ws://the-browser', on: () => {}, process: () => ({ pid: 2 ** 30 }), close: async () => note('closed') }
  },
}
`
const planted = (name) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  const write = (rel, text, mode = 0o644) => {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true })
    fs.writeFileSync(path.join(dir, rel), text, { mode })
  }
  for (const e of fs.readdirSync(path.join(CHECKOUT, 'scripts'), { withFileTypes: true })) {
    const from = path.join(CHECKOUT, 'scripts', e.name)
    if (e.isFile()) write(`scripts/${e.name}`, fs.readFileSync(from, 'utf8'), fs.statSync(from).mode & 0o777)
  }
  write('tests/driver/node', fs.readFileSync(path.join(CHECKOUT, 'tests/driver/node'), 'utf8'), 0o755)
  write('tests/driver/browser.json', '{ "args": ["--one-of-each-browser"] }\n')
  write('scripts/check.d/one', '#!/usr/bin/env bash\n', 0o755)
  write('bin/cargo', CARGO, 0o755)
  write('bin/tests', TESTS, 0o755)
  write('bin/bwrap', BWRAP, 0o755)
  write('bin/uname', '#!/bin/sh\necho Linux\n', 0o755)
  write('target/debug/pinax-schemas', '#!/usr/bin/env bash\necho {}\n', 0o755)
  write('tests/Cargo.toml', '[package]\nname = "pinax-spec"\n\n[[test]]\nname = "spec"\npath = "spec.rs"\n')
  write('tests/tests/a.rs', '#[test]\nfn one() {}\n')
  for (const f of ['src/app.ts', 'index.html', 'package.json', 'package-lock.json', 'vite.config.ts', 'tsconfig.json', 'node_modules/.installed-lock.json']) write(`web/${f}`, '{}\n')
  write('web/node_modules/playwright-core/index.js', PLAYWRIGHT)
  // Built already: newer than what it is made of.
  write('web/dist/index.html', 'built\n')
  fs.utimesSync(path.join(dir, 'web/dist/index.html'), Date.now() / 1000 + 60, Date.now() / 1000 + 60)
  const init = spawnSync('git', ['init', '-q'], { cwd: dir, encoding: 'utf8' })
  if (init.status !== 0) throw new Error(`setting up the test: git init failed: ${init.stderr}`)
  return dir
}
// scripts/dev, `asking` tests of the run asking for a browser: its status, what each was told, and what the browser did.
const dev = (dir, args, { asking = 0, fails = false } = {}) => {
  for (const f of ['told', 'browser', 'ran', 'fails']) fs.rmSync(path.join(dir, f), { force: true })
  fs.writeFileSync(path.join(dir, 'asking'), 'a test\n'.repeat(asking))
  if (fails) fs.writeFileSync(path.join(dir, 'fails'), '')
  const env = envOf(dir, { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', PINAX_BROWSERS: '/pinned', CARGO_HOME: path.join(dir, 'cargo-home'), GH_TOKEN: "the person's" })
  delete env.CI
  const done = spawnSync('scripts/dev', args, { cwd: dir, env, encoding: 'utf8', timeout: 120000 })
  return { status: done.status, all: `${done.stdout}${done.stderr}`, told: lines(dir, 'told'), browser: lines(dir, 'browser'), ran: lines(dir, 'ran') }
}
const isShared = (told, tests) => told.length === tests && told.every((t) => t.includes('ws://the-browser'))
const ONCE = ['started on 127.0.0.1 with --one-of-each-browser, in the sandbox', 'closed']

test('ac153a: each run of the tests, of the pictures and of a share of the check has one browser, started when a test first asks and closed at its end, and none when none asks', () => {
  const dir = planted('run-browser')
  for (const args of [['test', 'tests/tests/a.rs'], ['draw', 'tmp/pictures'], ['check', '--tests-share', '2/2'], ['cargo', 'nextest', 'run']]) {
    const asked = dev(dir, args, { asking: 2 })
    assert.equal(asked.status, 0, asked.all)
    assert.ok(isShared(asked.told, 2), `${args}: both tests are let into one browser: ${asked.told}`)
    assert.deepEqual(asked.browser, ONCE, `${args}: started once, closed at the end, and reached from this machine alone`)
  }
  const none = dev(dir, ['test', 'tests/tests/a.rs'])
  assert.equal(none.status, 0, none.all)
  assert.deepEqual([none.ran.length, none.browser], [1, []], 'none started when no test asks')
})

test('ac153d: a run whose tests failed fails with their status, once run, and its browser is closed', () => {
  const failed = dev(planted('run-browser-fails'), ['test', 'tests/tests/a.rs'], { asking: 2, fails: true })
  assert.equal(failed.status, 100, failed.all)
  assert.equal(failed.ran.length, 1, 'no test is run again')
  assert.doesNotMatch(failed.ran.join('\n') + fs.readFileSync(path.join(CHECKOUT, 'scripts/nextest.toml'), 'utf8'), /^\s*retries|--retries/m)
  assert.deepEqual(failed.browser, ONCE)
})

test("ac153a: the server of the run's browser is given the variables Playwright's driver reads, no home and none of the caller's others", () => {
  const dir = planted('run-browser-given')
  const asked = dev(dir, ['test', 'tests/tests/a.rs'], { asking: 1 })
  assert.equal(asked.status, 0, asked.all)
  const given = JSON.parse(fs.readFileSync(path.join(dir, 'given'), 'utf8'))
  assert.deepEqual([given.HOME, given.PLAYWRIGHT_BROWSERS_PATH, given.GH_TOKEN], ['/nonexistent', '/pinned', undefined])
})

test('ac153e: a test run alone, by its file and its name, has the browser of its run as the others do', () => {
  const alone = dev(planted('run-browser-alone'), ['test', 'tests/tests/a.rs::one'], { asking: 1 })
  assert.equal(alone.status, 0, alone.all)
  assert.ok(isShared(alone.told, 1), `${alone.told}`)
  assert.deepEqual(alone.browser, ONCE)
})

test("ac153f: the browser's CPU is in the tests phase, and in a line of its own beside the tests' in the record of their time", () => {
  const dir = planted('run-browser-cpu')
  const rows = (file) => lines(dir, `junit/${file}`).map((l) => l.split('\t'))
  fs.writeFileSync(path.join(dir, 'spends'), '')
  const checked = dev(dir, ['check', '--junit', 'junit'], { asking: 2 })
  assert.equal(checked.status, 0, checked.all)
  const own = rows('tests.tsv').filter(([suite]) => suite === 'browser')
  assert.deepEqual(own.map((r) => r.slice(0, 2)), [['browser', 'the browser of the run']], 'one line for the one browser')
  const [, , wall, cpu] = own[0]
  for (const seconds of [wall, cpu]) assert.match(seconds, /^\d+\.\d{3}$/)
  assert.ok(Number(cpu) >= 0.4, `its processes' CPU counted: ${own[0]}`)
  const phase = Number(rows('phases.tsv').find(([name]) => name === 'tests')[3])
  assert.ok(phase >= Number(cpu), `the tests phase, ${phase}, holds the browser's ${cpu}`)
  const none = dev(dir, ['check', '--junit', 'junit'])
  assert.equal(none.status, 0, none.all)
  assert.deepEqual(rows('tests.tsv').filter(([suite]) => suite === 'browser'), [], 'no line for a browser never started')
})
