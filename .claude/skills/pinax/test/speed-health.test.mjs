// The build loop's offline tests of the test suites' speed as health, the tally and the retro read it (ST104): a
// suite's CPU, its critical path and a test's CPU set only against the same machine, noisy measurements kept apart,
// counts and shares across machines; the costliest tests locally and on each CI runner kind, the tests each build
// added; the retro's question; and the M medium window's settled baseline (P67).
// `scripts/dev test .claude/skills/pinax/test/speed-health.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, world, reportOf, lineOf, retroBrief, retroBy, assessed, proposalsOf } from './harness.mjs'
import { HOST, eventsOf, keptIn, onMachine } from './harness-records.mjs'

const machine = (id, cores = 8) => ({ id, os: 'linux', arch: 'x64', cpu: `CPU of ${id}`, cores, kind: `linux x64, ${cores} cores`, power: { governor: 'schedutil', profile: 'balanced' }, clock_mhz: null })
const A = machine('host-a')
const B = machine('host-b')
// A suite as the gate keeps it, from its tests ([name, cpu]); with a `factor`, as a record from before holds it: each
// figure divided by it beside the one measured, and the critical path's divided alone.
const suiteOf = (tests, { factor = null, count = tests.length, files = null } = {}) => {
  const total = tests.reduce((n, [, c]) => n + c, 0)
  const divided = (cpu) => (factor ? { cpu_norm: cpu / factor } : {})
  const items = tests.map(([name, cpu]) => ({ name, seconds: cpu, cpu, ...divided(cpu), share: Math.round((cpu / total) * 1000) / 1000 }))
  const top = items.reduce((m, x) => (!m || x.cpu > m.cpu ? x : m), null)
  return { count, ...(files === null ? {} : { files }), cpu: total, ...divided(total), critical: { name: top.name, ...(factor ? divided(top.cpu) : { cpu: top.cpu }) }, tests: items }
}
// A landed build whose report carries its gate's suite: the machine, whether it was noisy, and its loop and workspace
// suites. Builds are an hour apart from ST10.
// `loop: null` is a build whose check skipped the loop's tests (no loop path changed): no loop suite.
const measured = (w, story, { browser = null, apart = false, on = A, noisy = false, load = null, began = load?.[0], loop = [['gate.test.mjs', 50], ['tally.test.mjs', 50]], cargo = [['pinax-spec::a one', 30]], factor = null, counts = {}, ci = null } = {}) => {
  const h = String(Number(story.slice(2))).padStart(2, '0')
  const r = reportOf(story, { size: 'M', dollars: 10, start: `2026-12-02T${h}:00:00Z`, end: `2026-12-02T${h}:30:00Z`, at: `2026-12-02T${h}:40:00Z` })
  r.suite = [
    {
      commit: 'a'.repeat(40),
      wall_seconds: 100,
      phases: [{ name: 'tests (no browser)', seconds: 60, cpu: 100, ...(load ? { load: { start: began, end: load[1] } } : {}) }],
      machine: { ...on, ...(load ? { load: load[0] } : {}), ...(factor ? { speed: { at: 1, seconds: factor / 10, reference: 0.1, factor } } : {}) },
      noisy,
      suites: { ...(loop ? { loop: suiteOf(loop, { factor, count: counts.loop ?? 40, files: loop.length }) } : {}), cargo: suiteOf(cargo, { factor, count: counts.cargo ?? 300 }) },
    },
  ]
  // The browser of the run, its CPU in its suite's (ST153), or a suite of its own, as the gate before it wrote the
  // record of the build that brought it.
  if (apart) r.suite[0].suites.browser = suiteOf([['the browser of the run', browser]], { factor, count: 1 })
  else if (browser) {
    const x = r.suite[0].suites.cargo
    Object.assign(x, { cpu: x.cpu + browser, browser: { seconds: 60, cpu: browser, share: 0.5 } })
  }
  if (ci) r.ci = { red: 0, runs: [{ name: 'ci', wall_seconds: 200, jobs: ci }] }
  w.report(story, r)
}
const SPEED = { threshold: 1.25, last: 10, consecutive: 2, least: 1 }
const speedWorld = (name) => world(name, { config: (c) => Object.assign(c.health, { speed: SPEED }) })
const healthOf = (w) => {
  const done = w.loop('health', '--json')
  assert.equal(done.status, 0, done.err)
  return { json: JSON.parse(done.out), text: done.err }
}
// A machine as the report of a check on it publishes it.
const published = (w, machine) => {
  eventsOf(w, 'ST01', { suite: { machine } })
  const done = w.loop('report', '--story', 'ST01', '--status', 'stopped')
  assert.equal(done.status, 0, done.out + done.err)
  return keptIn(w, 'ST01--session-1').suite.at(-1).machine
}
const flagsOf = (h) => (h.json.speed?.flags || []).map((f) => [f.kind, f.suite, f.name || null]).sort()

test("ac104e: health sets a suite's CPU, its critical path and a test's CPU against the same machine's median, and flags only growth that holds over consecutive builds", () => {
  const w = speedWorld('speed-health')
  for (const s of ['ST10', 'ST11', 'ST12', 'ST13', 'ST14']) measured(w, s)
  // One reading past the threshold: no flag.
  measured(w, 'ST15', { loop: [['gate.test.mjs', 90], ['tally.test.mjs', 60]] })
  const once = healthOf(w)
  assert.deepEqual(flagsOf(once), [], JSON.stringify(once.json.speed))
  assert.equal(once.json.speed?.latest, 'ST15')
  // A second build of the machine past it: the loop suite's CPU (150 against 100), its critical path (gate.test.mjs, 90
  // against 50) and that file's own CPU are flagged; tally.test.mjs (60 against 50) and the workspace's suite did not
  // grow past the threshold, nor did any share (gate.test.mjs's 0.6 against 0.5).
  measured(w, 'ST16', { loop: [['gate.test.mjs', 90], ['tally.test.mjs', 60]] })
  const twice = healthOf(w)
  assert.deepEqual(flagsOf(twice), [
    ['cpu', 'loop', null],
    ['critical', 'loop', 'gate.test.mjs'],
    ['test', 'loop', 'gate.test.mjs'],
  ])
  const flag = twice.json.speed.flags.find((f) => f.kind === 'cpu')
  assert.equal(flag.median, 100, 'the median over the machine\'s last builds')
  assert.deepEqual(flag.builds, ['ST15', 'ST16'], 'the consecutive builds that grew')
  lineOf(twice.text, 'test speed', 'ST16', 'host-a')
})

test("ac104e: a flag needs growth in consecutive builds of the machine, each set against the median of its last builds alone", () => {
  const w = world('speed-health-window', { config: (c) => Object.assign(c.health, { speed: { ...SPEED, last: 5 } }) })
  const at = (n) => [['gate.test.mjs', n / 2], ['tally.test.mjs', n / 2]]
  // Seven old builds at 300, past the window of five: a median over every build would be 300, and nothing grows.
  for (const s of ['ST01', 'ST02', 'ST03', 'ST04', 'ST05', 'ST06', 'ST07']) measured(w, s, { loop: at(300) })
  for (const s of ['ST08', 'ST09', 'ST10', 'ST11', 'ST12']) measured(w, s, { loop: at(100) })
  // Grown, not, grown: two growing builds, not in a row: no flag.
  measured(w, 'ST13', { loop: at(150) })
  measured(w, 'ST14', { loop: at(100) })
  measured(w, 'ST15', { loop: at(150) })
  const apart = healthOf(w)
  assert.deepEqual(flagsOf(apart).filter(([kind]) => kind === 'cpu'), [], JSON.stringify(apart.json.speed))
  // A second in a row: flagged against the median of the last five (100).
  measured(w, 'ST16', { loop: at(150) })
  const cpu = (healthOf(w).json.speed?.flags || []).find((f) => f.kind === 'cpu' && f.suite === 'loop')
  assert.ok(cpu)
  assert.equal(cpu.median, 100)
  assert.deepEqual(cpu.builds, ['ST15', 'ST16'])
})

test('ac104e: a build on another machine is never set against this one', () => {
  const w = speedWorld('speed-health-machines')
  for (const s of ['ST10', 'ST11', 'ST12', 'ST13', 'ST14']) measured(w, s)
  // Another machine, three times slower: no median of its own yet, so nothing flagged.
  measured(w, 'ST15', { on: B, loop: [['gate.test.mjs', 150], ['tally.test.mjs', 150]] })
  measured(w, 'ST16', { on: B, loop: [['gate.test.mjs', 150], ['tally.test.mjs', 150]] })
  const h = healthOf(w)
  assert.deepEqual(flagsOf(h), [], JSON.stringify(h.json.speed))
  assert.equal(h.json.speed?.machine, B.id)
  lineOf(h.text, 'test speed', 'ST16', 'host-b')
})

test("ac116a: a machine's builds whose records name its processor and those whose do not are set against each other, and two machines' never are", () => {
  const w = speedWorld('speed-health-bare')
  // This machine's builds as its records from before hold it, by its host name with its processor and what it said of its
  // power state; then as a report names it now.
  const before = { ...A, id: HOST }
  const bare = published(w, before)
  assert.deepEqual([bare.cpu, bare.power], [undefined, undefined])
  for (const s of ['ST10', 'ST11', 'ST12']) measured(w, s, { on: before })
  const grown = [['gate.test.mjs', 90], ['tally.test.mjs', 60]]
  measured(w, 'ST13', { on: bare, loop: grown })
  measured(w, 'ST14', { on: bare, loop: grown })
  const flags = () => (JSON.parse(w.loop('health', '--json').out).speed?.flags || []).filter((f) => f.kind !== 'share')
  assert.deepEqual(flags().find((f) => f.kind === 'cpu')?.median, 100, 'set against its builds from before')
  // Another machine alike in all a record still holds.
  measured(w, 'ST15', { on: { ...bare, id: 'machine-0123456789abcdef' }, loop: [['gate.test.mjs', 300], ['tally.test.mjs', 60]] })
  measured(w, 'ST16', { on: { ...bare, id: 'machine-0123456789abcdef' }, loop: [['gate.test.mjs', 300], ['tally.test.mjs', 60]] })
  assert.deepEqual(flags(), [])
})

test('ac104e: a measurement under a load past the cores is kept, marked noisy, enters no baseline and raises no flag', () => {
  const w = speedWorld('speed-health-noisy')
  for (const s of ['ST10', 'ST11', 'ST12', 'ST13', 'ST14']) measured(w, s)
  // As many noisy builds as quiet ones, each past the threshold, two of them in a row: no flag.
  for (const s of ['ST15', 'ST16', 'ST17', 'ST18', 'ST19']) measured(w, s, { noisy: true, loop: [['gate.test.mjs', 300], ['tally.test.mjs', 300]] })
  const loaded = healthOf(w)
  assert.deepEqual(flagsOf(loaded), [])
  assert.equal(loaded.json.speed?.noisy, true)
  lineOf(loaded.text, 'test speed', 'ST19', 'noisy')
  // Two builds past the median of the quiet builds alone (100; with the noisy ones it would be 350, and 140 no growth):
  // flagged, the noisy builds no break in the run of consecutive builds and no part of the median.
  measured(w, 'ST20', { loop: [['gate.test.mjs', 80], ['tally.test.mjs', 60]] })
  measured(w, 'ST21', { loop: [['gate.test.mjs', 80], ['tally.test.mjs', 60]] })
  const after = healthOf(w)
  const cpu = (after.json.speed?.flags || []).find((f) => f.kind === 'cpu' && f.suite === 'loop')
  assert.ok(cpu, JSON.stringify(after.json.speed))
  assert.equal(cpu.median, 100)
  assert.deepEqual(cpu.builds, ['ST20', 'ST21'])
})

test("ac233a: a build whose tests ended under a load past the cores enters no median and raises no flag, a record from before that calls it quiet among them", () => {
  const w = speedWorld('speed-health-noisy-end')
  const at = (n) => [['gate.test.mjs', n / 2], ['tally.test.mjs', n / 2]]
  for (const s of ['ST10', 'ST11', 'ST12']) measured(w, s, { load: [2, 7] })
  for (const s of ['ST13', 'ST14', 'ST15', 'ST16']) measured(w, s, { load: [2, 54], loop: at(300) })
  const loaded = healthOf(w)
  assert.deepEqual(flagsOf(loaded), [], JSON.stringify(loaded.json.speed))
  assert.equal(loaded.json.speed?.noisy, true)
  lineOf(loaded.text, 'test speed', 'ST16', 'noisy')
  // Quiet as its tests ended, whatever they began under: judged as ever, against the quiet builds' median alone (100).
  for (const s of ['ST17', 'ST18']) measured(w, s, { load: [2, 8], began: 30, loop: at(150) })
  const cpu = healthOf(w).json.speed.flags.find((f) => f.kind === 'cpu' && f.suite === 'loop')
  assert.deepEqual([cpu?.median, cpu?.builds], [100, ['ST17', 'ST18']])
})

test('ac181a: health compares the CPU as measured, whatever factor a record from before divided it by', () => {
  const w = speedWorld('speed-health-measured')
  // The same CPU in each, divided by factors that swing as they did: divided, the last two would have doubled.
  for (const [s, factor] of [['ST10', 1], ['ST11', 0.9], ['ST12', 1], ['ST13', 0.5], ['ST14', 0.4]]) measured(w, s, { factor })
  const steady = healthOf(w)
  assert.deepEqual(flagsOf(steady), [], JSON.stringify(steady.json.speed))
  lineOf(steady.text, 'test speed', 'loop 100 CPU s (median 100)', 'critical path gate.test.mjs 50 CPU s')
  // Two builds of today's records, grown by half: set against those from before, by what each measured.
  for (const s of ['ST15', 'ST16']) measured(w, s, { loop: [['gate.test.mjs', 90], ['tally.test.mjs', 60]] })
  const grown = healthOf(w)
  assert.deepEqual(flagsOf(grown), [
    ['cpu', 'loop', null],
    ['critical', 'loop', 'gate.test.mjs'],
    ['test', 'loop', 'gate.test.mjs'],
  ])
  const flag = (kind) => grown.json.speed.flags.find((f) => f.kind === kind)
  assert.deepEqual([flag('cpu').value, flag('cpu').median, flag('critical').value, flag('critical').median], [150, 100, 90, 50])
  const tally = JSON.parse(w.loop('tally', '--json').out).speed
  assert.doesNotMatch(JSON.stringify([grown.json.speed, tally]), /norm/, 'no divided figure is given')
})

test('ac181a: no text of the loop or the check speaks of a speed factor', () => {
  for (const rel of ['AGENTS.md', '.claude/skills/pinax/README.md', '.claude/skills/pinax/skills/drive/SKILL.md', '.claude/skills/pinax/skills/retro/SKILL.md', '.claude/skills/pinax/loop/config.json', 'scripts/dev', 'scripts/machine.mjs', 'scripts/test-times']) {
    assert.doesNotMatch(fs.readFileSync(path.join(CHECKOUT, rel), 'utf8').replace(/[\s#/]+/g, ' '), /speed factor/, rel)
  }
})

test('ac181b: the costliest tests are ranked by the builds of one machine in one power state alone', () => {
  const w = speedWorld('speed-tally-state')
  const ranked = () => JSON.parse(w.loop('tally', '--json').out).speed.costliest.local.loop.map((x) => [x.name, x.cpu])
  // Another state, another machine and one of no known state, each slower, then the state the last builds ran in.
  measured(w, 'ST10', { on: { ...A, power: FAST }, loop: TRIPLED })
  measured(w, 'ST11', { on: B, loop: [['gone.test.mjs', 900], ['gate.test.mjs', 150]] })
  measured(w, 'ST12', { on: { ...A, power: null }, loop: TRIPLED })
  measured(w, 'ST13')
  measured(w, 'ST14', { loop: [['gate.test.mjs', 60], ['tally.test.mjs', 40]] })
  assert.deepEqual(ranked(), [['gate.test.mjs', 55], ['tally.test.mjs', 45]])
  // A build that ran no loop test leaves the last that did to say which.
  measured(w, 'ST15', { on: B, loop: null })
  assert.deepEqual(ranked(), [['gate.test.mjs', 55], ['tally.test.mjs', 45]])
  // One whose state is not known is ranked by itself.
  measured(w, 'ST16', { on: { ...A, power: null }, loop: [['gate.test.mjs', 7], ['tally.test.mjs', 8]] })
  assert.deepEqual(ranked(), [['tally.test.mjs', 8], ['gate.test.mjs', 7]])
})

test("ac181a: the retro's brief asks of the CPU as measured", () => {
  const w = speedWorld('speed-retro-measured')
  measured(w, 'ST10')
  const { text } = retroBrief(w)
  assert.match(text, /## The test suites' speed/)
  assert.doesNotMatch(text, /speed factor|divided by/)
})

const FAST = { governor: 'performance', profile: 'performance' }
const TRIPLED = [['gate.test.mjs', 150], ['tally.test.mjs', 150]]
const GROWN = [['gate.test.mjs', 90], ['tally.test.mjs', 60]]
const growthOf = (h) => flagsOf(h).filter(([kind]) => kind !== 'share')

test('ac181b: a build is set only against builds of the same machine in the same power state', () => {
  const w = speedWorld('speed-health-state')
  for (const s of ['ST10', 'ST11', 'ST12', 'ST13', 'ST14']) measured(w, s)
  // The same machine in another state, at three times the CPU: no median of its own yet, and no growth.
  for (const s of ['ST15', 'ST16']) measured(w, s, { on: { ...A, power: FAST }, loop: TRIPLED })
  assert.deepEqual(growthOf(healthOf(w)), [])
  // One of the two that say a state differs, and so does the state.
  for (const s of ['ST17', 'ST18']) measured(w, s, { on: { ...A, power: { ...A.power, profile: 'low-power' } }, loop: TRIPLED })
  assert.deepEqual(growthOf(healthOf(w)), [])
  // Back in the first: set against its builds alone.
  for (const s of ['ST19', 'ST20']) measured(w, s, { loop: GROWN })
  const back = healthOf(w)
  const cpu = back.json.speed.flags.find((f) => f.kind === 'cpu')
  assert.deepEqual([cpu?.median, cpu?.builds], [100, ['ST19', 'ST20']], JSON.stringify(back.json.speed))
})

test('ac181b: a machine that says one half of its power state has a state its builds are set against', () => {
  const w = speedWorld('speed-health-half')
  const half = { ...A, power: { governor: 'schedutil', profile: null } }
  for (const s of ['ST10', 'ST11', 'ST12']) measured(w, s, { on: half })
  for (const s of ['ST13', 'ST14']) measured(w, s, { on: half, loop: GROWN })
  const cpu = healthOf(w).json.speed.flags.find((f) => f.kind === 'cpu')
  assert.deepEqual([cpu?.median, cpu?.builds], [100, ['ST13', 'ST14']])
})

test('ac181b: a build whose power state is not known is set against none, and none against it', () => {
  const w = speedWorld('speed-health-stateless')
  const { power: _power, ...bare } = A
  const unread = { ...A, power: { governor: null, profile: null } }
  // As a machine that says none gives it, and as the records published before told it.
  for (const s of ['ST10', 'ST11', 'ST12']) measured(w, s, { on: unread })
  for (const s of ['ST13', 'ST14']) measured(w, s, { on: bare })
  for (const s of ['ST15', 'ST16']) measured(w, s, { on: unread, loop: GROWN })
  assert.deepEqual(growthOf(healthOf(w)), [])
  for (const s of ['ST17', 'ST18']) measured(w, s, { on: bare, loop: GROWN })
  const h = healthOf(w)
  assert.deepEqual(growthOf(h), [])
  lineOf(h.text, 'test speed', 'power state', 'not known')
  // A state that is known has none of them for its median.
  for (const s of ['ST19', 'ST20']) measured(w, s, { loop: GROWN })
  assert.deepEqual(growthOf(healthOf(w)), [])
})

test('ac181b: health sets builds against each other by the identity their published records give the state', () => {
  const w = speedWorld('speed-health-published')
  const [slow, fast] = [published(w, A), published(w, { ...A, power: FAST })]
  for (const s of ['ST10', 'ST11', 'ST12']) measured(w, s, { on: slow })
  for (const s of ['ST13', 'ST14']) measured(w, s, { on: fast, loop: TRIPLED })
  assert.deepEqual(growthOf(healthOf(w)), [], 'another state')
  for (const s of ['ST15', 'ST16']) measured(w, s, { on: slow, loop: GROWN })
  // Read on another machine, which cannot make the identity itself.
  for (const at of [null, 'far']) {
    if (at) onMachine(w, at)
    const cpu = healthOf(w).json.speed.flags.find((f) => f.kind === 'cpu')
    assert.deepEqual([cpu?.median, cpu?.builds], [100, ['ST15', 'ST16']], `read ${at || 'here'}`)
  }
})

test('ac104e: counts and shares are compared across machines', () => {
  const w = speedWorld('speed-health-shares')
  for (const s of ['ST10', 'ST11', 'ST12', 'ST13', 'ST14']) measured(w, s)
  // On other machines: gate.test.mjs's share of the loop suite's CPU grows from 0.5 to 0.8 in two builds, its CPU
  // never set against host-a's; the loop suite gains tests.
  measured(w, 'ST15', { on: B, loop: [['gate.test.mjs', 80], ['tally.test.mjs', 20]], counts: { loop: 41 } })
  measured(w, 'ST16', { on: machine('host-c'), loop: [['gate.test.mjs', 80], ['tally.test.mjs', 20]], counts: { loop: 43 } })
  const h = healthOf(w)
  assert.deepEqual(flagsOf(h), [['share', 'loop', 'gate.test.mjs']])
  assert.deepEqual(h.json.speed?.counts?.loop, { count: 43, before: 41, against: 'ST15' })
  lineOf(h.text, 'test speed', 'loop 43 tests (+2)')
})

test("ac104f: the tally ranks the costliest tests and files by local CPU and, apart, by CI's wall on each runner kind, and names the tests each build added with their cost", () => {
  const w = speedWorld('speed-tally')
  const job = (name, runner, tests) => ({ name, wall_seconds: 100, runner, tests: tests.map(([suite, n, seconds]) => ({ suite, name: n, seconds })) })
  // ST10's record is from before, its CPU also divided by a factor that made gate.test.mjs 250 (against the 70 of
  // speed.test.mjs): it is ranked by the 50 measured.
  measured(w, 'ST10', {
    factor: 0.2,
    loop: [['gate.test.mjs', 50], ['tally.test.mjs', 20]],
    ci: [job('check (linux, 1/2)', 'linux x64, 4 cores', [['cargo', 'pinax-spec::a one', 2]]), job('loop tests (macos, 1/2)', 'darwin arm64, 3 cores', [['loop', 'tally.test.mjs', 40], ['loop', 'gate.test.mjs', 10]])],
  })
  measured(w, 'ST11', {
    loop: [['gate.test.mjs', 50], ['tally.test.mjs', 20], ['speed.test.mjs', 70]],
    cargo: [['pinax-spec::a one', 30], ['pinax-spec::b new', 4]],
    // tally.test.mjs on the linux runners too, at another wall: never combined with its walls on the darwin ones.
    ci: [job('check (linux, 2/2)', 'linux x64, 4 cores', [['cargo', 'pinax-spec::b new', 9]]), job('loop tests (linux, 1/1)', 'linux x64, 4 cores', [['loop', 'tally.test.mjs', 5]])],
  })
  measured(w, 'ST12', {
    loop: [['gate.test.mjs', 50], ['tally.test.mjs', 20], ['speed.test.mjs', 70]],
    cargo: [['pinax-spec::a one', 30], ['pinax-spec::b new', 4], ['pinax-spec::c newer', 3]],
  })
  const done = w.loop('tally', '--json')
  assert.equal(done.status, 0, done.err)
  const speed = JSON.parse(done.out).speed || {}
  assert.deepEqual(
    speed.costliest?.local?.loop?.map((x) => x.name),
    ['speed.test.mjs', 'gate.test.mjs', 'tally.test.mjs'],
  )
  assert.deepEqual(speed.costliest?.local?.cargo?.map((x) => x.name), ['pinax-spec::a one', 'pinax-spec::b new', 'pinax-spec::c newer'])
  // CI's walls by runner kind, each kind's ranked apart.
  assert.deepEqual(Object.keys(speed.costliest?.ci || {}).sort(), ['darwin arm64, 3 cores', 'linux x64, 4 cores'])
  assert.deepEqual(speed.costliest.ci['darwin arm64, 3 cores'].map((x) => [x.name, x.seconds]), [['tally.test.mjs', 40], ['gate.test.mjs', 10]])
  assert.deepEqual(speed.costliest.ci['linux x64, 4 cores'].map((x) => [x.name, x.seconds]), [['pinax-spec::b new', 9], ['tally.test.mjs', 5], ['pinax-spec::a one', 2]])
  // What ST11 added, with its cost.
  const added = (speed.added || []).find((a) => a.story === 'ST11')
  assert.deepEqual(added?.tests, [
    { suite: 'cargo', name: 'pinax-spec::b new', cpu: 4 },
    { suite: 'loop', name: 'speed.test.mjs', cpu: 70 },
  ])
  // What ST12 added.
  assert.deepEqual((speed.added || []).find((a) => a.story === 'ST12')?.tests, [{ suite: 'cargo', name: 'pinax-spec::c newer', cpu: 3 }])
  // A build whose check skipped the loop's tests adds none, and the next that ran them is set against the last that did.
  measured(w, 'ST13', { loop: null, cargo: [['pinax-spec::a one', 30], ['pinax-spec::b new', 4], ['pinax-spec::c newer', 3]] })
  measured(w, 'ST14', { loop: [['gate.test.mjs', 50], ['tally.test.mjs', 20], ['speed.test.mjs', 70]], cargo: [['pinax-spec::a one', 30], ['pinax-spec::b new', 4], ['pinax-spec::c newer', 3]] })
  const later = JSON.parse(w.loop('tally', '--json').out).speed?.added || []
  assert.deepEqual(later.filter((a) => ['ST13', 'ST14'].includes(a.story)), [], JSON.stringify(later))
  const text = w.loop('tally').out
  lineOf(text, 'costliest', 'speed.test.mjs')
  lineOf(text, 'ST11 added', 'speed.test.mjs')
})

test("ac153f: health names the browser of the run apart in its suite's CPU, flags its growth, and the tally never takes it for a test", () => {
  const w = speedWorld('speed-browser')
  measured(w, 'ST10')
  for (const s of ['ST11', 'ST12', 'ST13']) measured(w, s, { browser: 40 })
  const h = healthOf(w)
  lineOf(h.text, 'test speed', 'cargo 70 CPU s (median 70), the browser of the run 40 of them (median 40), critical path pinax-spec::a one')
  assert.deepEqual(h.json.speed.browser, { cpu: 40, median: 40 })
  assert.deepEqual(h.json.speed.counts.cargo, { count: 300, before: 300, against: 'ST12' })
  assert.deepEqual(flagsOf(h), [])
  const speed = JSON.parse(w.loop('tally', '--json').out).speed
  assert.deepEqual(speed.browser, { cpu: 40, median: 40 }, "the tally reads it as the browser's")
  assert.doesNotMatch(JSON.stringify([speed.costliest, speed.added]), /browser/, 'no test of either list')
  for (const s of ['ST14', 'ST15']) measured(w, s, { browser: 52 })
  assert.deepEqual(flagsOf(healthOf(w)), [['browser', 'cargo', null]], 'grown past its own median, its suite not')
  lineOf(healthOf(w).text, 'test speed', 'cargo the browser of the run 52 CPU s past 125% of its median 40')
})

test("ac153f: a record that holds the browser as a suite of one test is read as the browser of its suite", () => {
  const w = speedWorld('speed-browser-apart')
  measured(w, 'ST10', { browser: 40, apart: true, factor: 2 })
  const speed = JSON.parse(w.loop('tally', '--json').out).speed
  assert.equal(speed.browser?.cpu, 40)
  assert.deepEqual(Object.keys(speed.counts), Object.keys(speed.counts).filter((suite) => suite !== 'browser'), 'no suite of its own')
  assert.doesNotMatch(JSON.stringify([speed.costliest, speed.added]), /browser/, 'no test of either list')
  lineOf(healthOf(w).text, 'test speed', 'cargo 70 CPU s, no median of its machine yet, the browser of the run 40 of them')
})

test("ac104g: the retro's brief asks for the test suites' speed every retro, and one that answers neither is not recorded", () => {
  const w = speedWorld('speed-retro')
  measured(w, 'ST10')
  const { text } = retroBrief(w)
  const at = text.indexOf("## The test suites' speed")
  assert.ok(at >= 0, text)
  const section = text.slice(at, text.indexOf('\n## ', at + 1) < 0 ? undefined : text.indexOf('\n## ', at + 1))
  assert.match(section, /"test_speed"/, 'the block it asks for')
  assert.match(section, /arithmetic/, 'a proposal with its arithmetic from the measure')
  assert.match(section, /reason/, "or the measure's reason none is needed")
  // Neither: nothing recorded.
  const none = retroBy(w, [assessed('a script', ['.claude/skills/pinax/loop/gate.mjs'])], null)
  assert.equal(none.status, 1, none.out + none.err)
  assert.match(none.out + none.err, /test suites' speed/)
  assert.equal(proposalsOf(w), null, 'no proposal recorded')
  // A proposal the block does not hold: refused too.
  const stray = retroBy(w, [assessed('a script', ['.claude/skills/pinax/loop/gate.mjs'])], { proposal: 'no such title' })
  assert.equal(stray.status, 1, stray.out)
  // A proposal of the block, or the measure's reason none is needed: recorded with the answer.
  const named = retroBy(w, [assessed('split gate.test.mjs', ['.claude/skills/pinax/test/gate.test.mjs'])], { proposal: 'split gate.test.mjs' })
  assert.equal(named.status, 0, named.out + named.err)
  assert.deepEqual(JSON.parse(named.out).test_speed, { proposal: 'P1' })
  const reason = retroBy(w, [])
  assert.equal(reason.status, 0, reason.out + reason.err)
  assert.match(JSON.parse(reason.out).test_speed?.none || '', /no suite/)
})

test('ac104i: the M medium window holds a settled baseline from its last ten counted builds at their declared risk, which health reads', () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  const b = cfg.health.baseline['M medium']
  assert.ok(b, 'an M medium entry')
  assert.equal(b.provisional, false)
  assert.deepEqual(b.builds, ['ST72', 'ST74', 'ST78', 'ST81', 'ST79', 'ST82', 'ST80', 'ST86', 'ST97', 'ST98'])
  for (const left of ['ST27', 'ST30']) assert.ok(!b.builds.includes(left), `${left}, a declared-medium miss, left out`)
  assert.equal(b.dollars, 10.39)
  assert.equal(b.minutes, 32.8)
  assert.equal(b.prices, cfg.prices.read, "at today's rates")
  assert.equal(b.decision, 'P67', 'the decision that set it')
  // Health sets a run against a settled entry, never the window's first builds.
  const w = world('speed-baseline', { config: (c) => Object.assign(c.health.baseline, { 'M medium': { ...b } }) })
  for (const [i, dollars] of [3, 4, 5, 4, 3, 12].entries()) {
    const r = reportOf(`ST2${i}`, { size: 'M', dollars, start: `2026-12-03T0${i}:00:00Z`, end: `2026-12-03T0${i}:30:00Z`, at: `2026-12-03T0${i}:40:00Z` })
    r.forecast = { risk: { predicted: { level: 'medium', declared: 'medium', reason: 'as declared' } } }
    w.report(r.story, r)
  }
  const h = w.loop('health', '--json')
  assert.equal(h.status, 0, h.err)
  const base = JSON.parse(h.out).baselines.find((x) => x.size === 'M medium')
  assert.equal(base.dollars, 10.39, JSON.stringify(base))
  assert.deepEqual(base.builds, b.builds)
  const text = w.loop('health').out
  lineOf(text, 'baseline M medium', '$10.39', 'P67')
  // The window's runs set against it: their median $4, -62% of $10.39, in health and in the tally.
  assert.match(text, /M medium 6 runs \$4\.00 \(baseline \$10\.39, -62%/)
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  assert.equal(JSON.parse(tally.out).health['M medium'].baseline.dollars, 10.39)
  // The README's health paragraph names each settled window and the decision that set it, by its date (a living
  // document names no story or proposal id: the config's entry does, as `decision`).
  const readme = fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/README.md'), 'utf8')
  const settled = Object.entries(cfg.health.baseline).filter(([, x]) => x.provisional === false)
  assert.ok(settled.length >= 2)
  for (const [key, x] of settled) {
    assert.ok(x.decision, `${key}'s settled entry names the decision that set it`)
    assert.match(readme, new RegExp(`\`${key}\`, settled by [^\\n]*${x.at}`), `the README names ${key}'s settled baseline and the decision of ${x.at}`)
  }
})
