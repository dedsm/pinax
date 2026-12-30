// The build loop's offline tests of the turns full checks take on a machine (ST253): what waits for one and what does not,
// and what ends a wait: `scripts/dev test .claude/skills/pinax/test/turns.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's, its turns harness-turns.mjs's.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, LOOP, RED, lineOf, nextOf, specDir, world } from './harness.mjs'
import { changeTree, envOf, lines } from './harness-check.mjs'
import { begun } from './harness-ci.mjs'
import { CODE, NONE, ONE, SHORT, TURNS, TWO, WAITS, built, checks, hold, isFree, linesOf, passed, set, turnFile } from './harness-turns.mjs'

test('ac253a: a check waits while every turn is held, starts once one is given up, and starts at once while one is free', async () => {
  const w = built('ac253a-turns', TWO)
  const held = []
  for (let n = 1; n <= TURNS; n++) held.push(await hold(w.env, n))
  const going = begun(w, 'gate')
  await going.until(() => WAITS.test(going.said()), 'it waits')
  assert.equal(checks(w), 0, 'no check runs while it waits')
  await held.at(-1).end()
  assert.match(await passed(going), /gate at [0-9a-f]{12}: passed/)
  assert.equal(checks(w), 1)
  // Every turn held but the last.
  const again = w.loop('gate')
  assert.equal(again.status, 0, again.out + again.err)
  assert.equal(checks(w), 2)
  assert.doesNotMatch(again.out + again.err, WAITS)
})

test("ac253a: a machine of few cores has one turn, a gate's check holds it, and one that was killed gives it back to another clone's", async () => {
  const first = built('ac253a-first', ONE)
  first.answers({ 'hold-check': '' })
  const one = begun(first, 'gate')
  await one.until(() => checks(first) === 1, "the first gate's check runs")
  const second = built('ac253a-second', ONE, { XDG_STATE_HOME: first.env.XDG_STATE_HOME })
  const two = begun(second, 'gate')
  try {
    await two.until(() => WAITS.test(two.said()), 'the second waits')
    assert.equal(checks(second), 0)
    assert.ok(!isFree(first.env, 1), 'the first holds the one turn')
  } finally {
    one.child.kill('SIGKILL')
    fs.rmSync(path.join(first.fake, 'hold-check'))
  }
  await passed(two)
  assert.equal(checks(second), 1)
  assert.ok(isFree(first.env, 1), 'a gate that ended holds none')
})

test('ac253a: a machine has a turn for every 12 cores, and none for what is left over', async () => {
  assert.equal(JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')).turns?.cores, 12)
  // Cores for one turn and most of another.
  const w = built('ac253a-left-over', { cores: Math.floor(os.availableParallelism() / 2) + 1, wait: 0 })
  await hold(w.env, 1)
  assert.equal(w.loop('gate').status, 2)
  assert.equal(checks(w), 0)
})

test('ac253a: what a check leaves running keeps no turn', () => {
  const w = built('ac253a-left-behind', ONE)
  w.answers({ 'leave-behind': '' })
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.ok(fs.existsSync(turnFile(w.env, 1)), 'it had the turn')
  assert.ok(isFree(w.env, 1))
})

test('ac253b: a gate that finds no turn says at once that it waits and for whom, and in the end that none was free and it is asked again, nothing recorded as failed', async () => {
  assert.equal(JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')).turns?.wait, 300, 'it waits five minutes')
  const w = built('ac253b', SHORT)
  const before = nextOf(w)
  const holder = await hold(w.env, 1)
  const gate = w.loop('gate')
  assert.equal(gate.status, 2, 'neither a verdict nor a fault of the loop')
  lineOf(gate.err, 'waits for a turn', 'another project')
  assert.match(gate.out, /no turn was free/)
  assert.match(gate.out, /ask (?:it|the gate) again/)
  assert.equal(checks(w), 0)
  assert.deepEqual(fs.readdirSync(w.records).filter((n) => /^gate-/.test(n)), [], 'the tree was never judged')
  assert.deepEqual([nextOf(w).step, before.step], ['gate', 'gate'])
  await holder.end()
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).gates, { runs: 1, failed: 0 })
})

test('ac253e: with every turn held, red, the repeated runs and a change with nothing to build wait for none, where a check that builds does', async () => {
  const DAY = 'tests/tests/web_day.rs'
  const w = world('ac253e', { ...set(NONE), at: 'tested' })
  const holder = await hold(w.env, 1)
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const red = w.loop('red')
  w.answers({ 'test.exit': '0' })
  assert.equal(red.status, 0, red.out + red.err)
  assert.doesNotMatch(red.out + red.err, WAITS)
  w.commit({ ...CODE, [DAY]: '#[test]\nfn ac5_added() {\n    let day = 1;\n}\n' }, 'feat(new): the thing')
  const gate = w.loop('gate')
  assert.match(gate.err, WAITS)
  assert.equal(checks(w), 0)
  const repeat = w.loop('repeat')
  assert.doesNotMatch(repeat.out + repeat.err, WAITS)
  assert.ok(linesOf(path.join(w.fake, 'calls')).some((c) => /^test\b.*--repeat/.test(c)), repeat.out + repeat.err)

  // The loop's own files alone, and documents alone, each a change to the specs.
  for (const [name, file] of [['loop', 'AGENTS.md'], ['documents', 'docs/design/epics/ep01-a.md']]) {
    const s = world(`ac253e-${name}`, set(NONE))
    s.env.XDG_STATE_HOME = w.env.XDG_STATE_HOME
    s.write(file, `${EPIC}\nA clearer line.\n`)
    s.sh(['git', 'add', file])
    s.sh(['git', 'commit', '-q', '-m', 'docs(build): a clearer line', '-m', 'Why.'])
    const done = s.loop('gate')
    assert.equal(done.status, 0, `${name}: ${done.out}${done.err}`)
    assert.doesNotMatch(done.out + done.err, WAITS)
    assert.equal(checks(s), 1)
    assert.ok(fs.readdirSync(specDir(s)).some((n) => /^gate-/.test(n)))
  }
  await holder.end()
  assert.equal(w.loop('gate').status, 0)
})

test("AC258d: a change of documents and the loop's own files together waits for no turn and holds none, and its check is the change's own", async () => {
  const both = (name) => {
    const s = world(name, set(NONE))
    const files = ['AGENTS.md', 'docs/design/epics/ep01-a.md']
    for (const file of files) s.write(file, `${EPIC}\nA clearer line.\n`)
    s.sh(['git', 'add', ...files])
    s.sh(['git', 'commit', '-q', '-m', 'docs(build): a clearer line', '-m', 'Why.'])
    return s
  }
  const s = both('ac258d')
  const holder = await hold(s.env, 1)
  const done = s.loop('gate')
  assert.equal(done.status, 0, done.out + done.err)
  assert.doesNotMatch(done.out + done.err, WAITS)
  assert.equal(checks(s), 1)
  const [record] = fs.readdirSync(specDir(s)).filter((n) => /^gate-/.test(n))
  assert.equal(JSON.parse(fs.readFileSync(path.join(specDir(s), record), 'utf8')).ok, true)
  await holder.end()
  // With the turn free, it leaves it free while its check runs.
  const f = both('ac258d-free')
  f.answers({ 'hold-check': '' })
  const gate = begun(f, 'gate')
  await gate.until(() => checks(f) === 1, 'its check runs')
  assert.ok(isFree(f.env, 1), 'it holds no turn')
  fs.rmSync(path.join(f.fake, 'hold-check'))
  await passed(gate)
})

test('ac253e: red, the repeated runs and a check with nothing to build hold no turn while they run', async () => {
  const w = world('ac253e-holds', { ...set(ONE), at: 'tested' })
  const calls = (re) => linesOf(path.join(w.fake, 'calls')).filter((c) => re.test(c)).length
  w.answers({ 'junit.xml': RED, 'test.exit': '100', 'hold-test': '' })
  const before = calls(/^test\b/)
  const red = begun(w, 'red')
  await red.until(() => calls(/^test\b/) > before, 'its tests run')
  assert.ok(isFree(w.env, 1), 'red')
  fs.rmSync(path.join(w.fake, 'hold-test'))
  await passed(red)
  w.answers({ 'test.exit': '0', 'hold-repeat': '' })
  w.commit({ ...CODE, 'tests/tests/web_day.rs': '#[test]\nfn ac5_added() {\n    let day = 1;\n}\n' }, 'feat(new): the thing')
  const repeat = begun(w, 'repeat')
  await repeat.until(() => calls(/^test\b.*--repeat/) === 1, 'the repeated runs')
  assert.ok(isFree(w.env, 1), 'the repeated runs')
  fs.rmSync(path.join(w.fake, 'hold-repeat'))
  await repeat.ended

  const s = world('ac253e-specs', set(ONE))
  s.write('AGENTS.md', 'A clearer line.\n')
  s.sh(['git', 'add', 'AGENTS.md'])
  s.sh(['git', 'commit', '-q', '-m', 'docs(build): a clearer line', '-m', 'Why.'])
  s.answers({ 'hold-check': '' })
  const gate = begun(s, 'gate')
  await gate.until(() => checks(s) === 1, 'its check runs')
  assert.ok(isFree(s.env, 1), 'a check with nothing to build')
  fs.rmSync(path.join(s.fake, 'hold-check'))
  await passed(gate)
})

test("ac253e: a builder's own tests run with every turn held", async () => {
  const t = changeTree('ac253e-own')
  const env = envOf(t.dir, { PATH: `${path.join(t.work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true', HOME: path.join(t.dir, 'home'), XDG_STATE_HOME: path.join(t.dir, 'home/.local/state') })
  await hold(env, 1)
  const done = spawnSync('scripts/dev', ['test', '.claude/skills/pinax/test/one.test.mjs'], { cwd: t.work, env, encoding: 'utf8', timeout: 60000 })
  assert.equal(done.status, 0, done.stdout + done.stderr)
  assert.deepEqual(lines(t.dir, 'ran'), ['one'])
})

test('ac253e: a check whose turn has come starts at once, whatever the load', () => {
  const w = built('ac253e-load', ONE)
  w.env.NODE_OPTIONS = `--import data:text/javascript,${encodeURIComponent("import os from 'node:os'; import { syncBuiltinESMExports } from 'node:module'; os.loadavg = () => [999, 999, 999]; syncBuiltinESMExports()")}`
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.ok(isFree(w.env, 1) && fs.existsSync(turnFile(w.env, 1)), 'it had its turn')
  assert.doesNotMatch(gate.out + gate.err, WAITS)
})
