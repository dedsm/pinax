// The build loop's offline tests of the browser a run of the tests shares (ST153), as scripts/dev gives it to each kind
// of run: one started once a test asks, whatever the run, closed at the run's end, its CPU in the tests' phase and in a
// line of its own beside the tests'. Driven with a stand-in cargo, drawing program and Playwright in a planted tree
// (what the real one does for a test is tests/tests/browser.rs's).
// `scripts/dev test .claude/skills/pinax/test/run-browser.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'
import { envOf, lines } from './harness-check.mjs'

// A program that runs tests: each of $D/asking's (a line a test) asks for the browser of the run, and notes what it is
// told; it fails when $D/fails is there. Then it notes what it was run with.
const TESTS = `#!/usr/bin/env bash
[[ ! -e $D/together ]] || { node $D/bin/together.mjs; exit; }
while read -r t; do
  node -e '
    const asked = require("net").connect(process.env.PINAX_RUN_BROWSER ?? "/no-browser-of-the-run")
    asked.write(process.pid + "\\n")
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
// Tests that ask at once, as $D/together says: one a word, `<name>` a test that asks, `end:<k>` the end of the k-th browser
// started, `leave:<name>` a test that leaves. What each is told goes to $D/told, a line each time, and what
// had started when each was told beside it. A name asks as the same test each time.
const TOGETHER = `import fs from 'node:fs'
import net from 'node:net'
const D = process.env.D
const open = {}
for (const word of fs.readFileSync(D + '/together', 'utf8').trim().split(' ')) {
  const [what, which] = word.split(':')
  if (what === 'leave') {
    await new Promise((done) => open[which].on('close', done).end())
    await new Promise((done) => setTimeout(done, 50))
  } else if (what === 'end') {
    const heard = Object.entries(open).filter(([, asked]) => asked.at === which)
    const all = heard.map(([name, asked]) => new Promise((done) => asked.once('data', (said) => done(name + ' is told ' + said))))
    fs.writeFileSync(D + '/end-' + which, '')
    for (const said of await Promise.all(all)) fs.appendFileSync(D + '/told', said)
  } else {
    const asked = net.connect(process.env.PINAX_RUN_BROWSER)
    asked.write(what + '\\n')
    const said = JSON.parse(await new Promise((done) => asked.once('data', done)))
    asked.at = said.at?.split('-').at(-1)
    open[what] = asked
    const started = fs.readFileSync(D + '/browser', 'utf8').split('\\n').filter((l) => l.startsWith('started')).length
    fs.appendFileSync(D + '/told', what + ' ' + (said.gone ?? asked.at) + ' of ' + started + '\\n')
  }
}
process.exit()
`
// The sandbox runs what follows its own options, as bwrap does.
const BWRAP = `#!/usr/bin/env bash
while (($#)) && [[ $1 != */scripts/dev ]]; do shift; done
(($#)) || exit 0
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
    fs.writeFileSync(tree + '/fonts', options.env.FONTCONFIG_FILE || 'the machine\\'s')
    if (fs.existsSync(tree + '/spends')) require('child_process').spawnSync(process.execPath, ['-e', 'const end = process.cpuUsage().user + 400000; while (process.cpuUsage().user < end) {}'])
    const nth = fs.readFileSync(tree + '/browser', 'utf8').split('\\n').filter((l) => l.startsWith('started')).length
    const on = (what, ended) => {
      const looks = setInterval(() => fs.existsSync(tree + '/end-' + nth) && (clearInterval(looks), ended(null, 'SIGKILL')), 10).unref()
    }
    return { wsEndpoint: () => 'ws://the-browser-' + nth, on, process: () => ({ pid: 2 ** 30 }), close: async () => note('closed') }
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
  write('tests/driver/browser.json', '{ "args": ["--one-of-each-browser"], "cores": 1000000 }\n')
  write('fonts.conf', '<fontconfig/>\n')
  write('scripts/check.d/one', '#!/usr/bin/env bash\n', 0o755)
  write('bin/cargo', CARGO, 0o755)
  write('bin/tests', TESTS, 0o755)
  write('bin/together.mjs', TOGETHER)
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
const dev = (dir, args, { asking = 0, fails = false, fonts = path.join(dir, 'fonts.conf') } = {}) => {
  for (const f of ['told', 'browser', 'ran', 'fails']) fs.rmSync(path.join(dir, f), { force: true })
  fs.writeFileSync(path.join(dir, 'asking'), 'a test\n'.repeat(asking))
  if (fails) fs.writeFileSync(path.join(dir, 'fails'), '')
  const env = envOf(dir, { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', PINAX_BROWSERS: '/pinned', PINAX_FONTS: fonts, CARGO_HOME: path.join(dir, 'cargo-home'), GH_TOKEN: "the person's" })
  delete env.CI
  if (fonts === null) delete env.PINAX_FONTS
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

// How many browsers the runs of a planted tree have on this machine.
const having = (dir, browsers) => fs.writeFileSync(path.join(dir, 'tests/driver/browser.json'), JSON.stringify({ args: ['--one-of-each-browser'], cores: os.availableParallelism() / browsers }))
const together = (dir, words, args = ['test', 'tests/tests/a.rs']) => {
  for (const f of fs.readdirSync(dir).filter((f) => f.startsWith('end-'))) fs.rmSync(path.join(dir, f))
  fs.writeFileSync(path.join(dir, 'together'), words)
  const done = dev(dir, args)
  assert.equal(done.status, 0, done.all)
  return done
}

test('ac154l: a run has one browser for each so many cores, one on a machine with fewer, the tests spread evenly over them, each started only when a test is given to it', () => {
  const dir = planted('run-browser-several')
  having(dir, 3)
  const spread = together(dir, 'a b c d e f')
  assert.deepEqual(spread.told, ['a 1 of 1', 'b 2 of 2', 'c 3 of 3', 'd 1 of 3', 'e 2 of 3', 'f 3 of 3'])
  assert.equal(spread.browser.filter((l) => l === 'closed').length, 3, `each closed at the run's end: ${spread.browser}`)
  // The one with the fewest tests in it now, not the next in turn; and a test that asks again is where it was.
  assert.deepEqual(together(dir, 'a b c d leave:b e a').told, ['a 1 of 1', 'b 2 of 2', 'c 3 of 3', 'd 1 of 3', 'e 2 of 3', 'a 1 of 3'])
  assert.deepEqual(together(dir, 'a leave:a b leave:b c').told, ['a 1 of 1', 'b 2 of 2', 'c 3 of 3'], 'spread evenly one after the other too')
  having(dir, 0.5)
  assert.deepEqual(together(dir, 'a b c').told, ['a 1 of 1', 'b 1 of 1', 'c 1 of 1'], 'one, on a machine with fewer cores than one is for')
})

test('ac154l: what the checkout says a browser is for gives a machine of 4 cores and one of 24 one, as measured, and one of 48 two', () => {
  const { cores } = JSON.parse(fs.readFileSync(path.join(CHECKOUT, 'tests/driver/browser.json'), 'utf8'))
  assert.deepEqual([4, 24, 48].map((n) => Math.max(1, Math.floor(n / cores))), [1, 1, 2], `a browser for ${cores} cores`)
})

test('ac154l: a browser that ends early fails its own tests alone, each told so, and is given to no other', () => {
  const dir = planted('run-browser-ends')
  having(dir, 2)
  const ended = together(dir, 'a b c end:1 d e')
  const why = 'it ended before the run did (SIGKILL)'
  assert.deepEqual(ended.told, ['a 1 of 1', 'b 2 of 2', 'c 1 of 2', `a is told {"gone":"${why}"}`, `c is told {"gone":"${why}"}`, 'd 2 of 2', 'e 2 of 2'])
  assert.deepEqual(together(dir, 'a b end:1 end:2 c').told.at(-1), `c ${why} of 2`, 'with none left, each test after is told why')
})

test('ac154l: the CPU of all the browsers of a run is in the one line `browser`', () => {
  const dir = planted('run-browser-several-cpu')
  having(dir, 2)
  fs.writeFileSync(path.join(dir, 'spends'), '')
  const [one, both] = ['a', 'a b'].map((tests) => {
    together(dir, tests, ['check', '--junit', 'junit'])
    const own = lines(dir, 'junit/tests.tsv').map((l) => l.split('\t')).filter(([suite]) => suite === 'browser')
    assert.equal(own.length, 1, `${own}`)
    return Number(own[0][3])
  })
  assert.ok(both >= one + 0.3, `the second's 0.4 s with the first's: ${one}, then ${both}`)
})

test("ac154a: the browsers of a run draw with the fonts the flake pins, and none starts without them", { skip: process.platform !== 'linux' }, () => {
  const dir = planted('run-browser-fonts')
  const drawn = dev(dir, ['draw', 'tmp/pictures'], { asking: 1 })
  assert.equal(drawn.status, 0, drawn.all)
  assert.deepEqual(lines(dir, 'fonts'), [path.join(dir, 'fonts.conf')])
  fs.rmSync(path.join(dir, 'fonts.conf'))
  for (const fonts of [undefined, '', null]) {
    const none = dev(dir, ['draw', 'tmp/pictures'], { asking: 1, ...(fonts === undefined ? {} : { fonts }) })
    assert.match(none.told[0], /"gone":".*PINAX_FONTS/, 'told why')
    assert.deepEqual(none.browser, [], `and none started, PINAX_FONTS ${fonts}`)
  }
})

test("ac154i: the browser of a run with late answers has no line in the record of the tests' time, whose one is the first run's", () => {
  const dir = planted('run-browser-late')
  fs.writeFileSync(path.join(dir, 'tests/tests/a.rs'), '#[test]\nfn one() {\n    s.client();\n}\n')
  // With no loop to say what the change touches, every file of browser tests runs again.
  const done = dev(dir, ['check', '--junit', 'junit'], { asking: 1 })
  assert.equal(done.status, 0, done.all)
  assert.equal(done.browser.filter((l) => l.startsWith('started')).length, 2, `a browser each run: ${done.browser}`)
  const own = lines(dir, 'junit/tests.tsv').filter((l) => l.startsWith('browser\t'))
  assert.equal(own.length, 1, `${own}`)
})
