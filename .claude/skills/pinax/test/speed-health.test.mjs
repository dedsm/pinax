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
import { CHECKOUT, LOOP, world, reportOf, lineOf, proposer, assessed, proposalsOf } from './harness.mjs'

const machine = (id, cores = 8) => ({ id, os: 'linux', arch: 'x64', cpu: `CPU of ${id}`, cores, kind: `linux x64, ${cores} cores`, power: { governor: null, profile: null }, clock_mhz: null, speed: { at: 1, seconds: 0.25, reference: 0.25, factor: 1 } })
const A = machine('host-a')
const B = machine('host-b')
// A suite as the gate keeps it, from its tests ([name, cpu_norm] or [name, cpu_norm, cpu]), its CPU as measured `factor`
// times the divided figure.
const suiteOf = (tests, { factor = 1, count = tests.length, files = null } = {}) => {
  const total = tests.reduce((n, [, c]) => n + c, 0)
  const items = tests.map(([name, norm, cpu = norm * factor]) => ({ name, seconds: norm, cpu, cpu_norm: norm, share: Math.round((norm / total) * 1000) / 1000 }))
  const top = items.reduce((m, x) => (!m || x.cpu_norm > m.cpu_norm ? x : m), null)
  return { count, ...(files === null ? {} : { files }), cpu: total * factor, cpu_norm: total, critical: { name: top.name, cpu_norm: top.cpu_norm }, tests: items }
}
// A landed build whose report carries its gate's suite: the machine, whether it was noisy, and its loop and workspace
// suites. Builds are an hour apart from ST10.
// `loop: null` is a build whose check skipped the loop's tests (no loop path changed): no loop suite.
const measured = (w, story, { browser = null, apart = false, on = A, noisy = false, loop = [['gate.test.mjs', 50], ['tally.test.mjs', 50]], cargo = [['pinax-spec::a one', 30]], factor = 1, counts = {}, ci = null } = {}) => {
  const h = String(Number(story.slice(2))).padStart(2, '0')
  const r = reportOf(story, { size: 'M', dollars: 10, start: `2026-12-02T${h}:00:00Z`, end: `2026-12-02T${h}:30:00Z`, at: `2026-12-02T${h}:40:00Z` })
  r.suite = [
    {
      commit: 'a'.repeat(40),
      wall_seconds: 100,
      phases: [{ name: 'tests', seconds: 60, cpu: 100 }],
      machine: { ...on, speed: { ...on.speed, factor } },
      noisy,
      suites: { ...(loop ? { loop: suiteOf(loop, { factor, count: counts.loop ?? 40, files: loop.length }) } : {}), cargo: suiteOf(cargo, { factor, count: counts.cargo ?? 300 }) },
    },
  ]
  // The browser of the run, its CPU in its suite's (ST153), or a suite of its own, as the gate before it wrote the
  // record of the build that brought it.
  if (apart) r.suite[0].suites.browser = suiteOf([['the browser of the run', browser]], { factor, count: 1 })
  else if (browser) {
    const x = r.suite[0].suites.cargo
    Object.assign(x, { cpu: x.cpu + browser * factor, cpu_norm: x.cpu_norm + browser, browser: { seconds: 60, cpu: browser * factor, cpu_norm: browser, share: 0.5 } })
  }
  if (ci) r.ci = { red: 0, runs: [{ name: 'ci', wall_seconds: 200, jobs: ci }] }
  w.report(story, r)
}
const SPEED = { threshold: 1.25, last: 10, consecutive: 2, least: 1 }
const speedWorld = (name) => world(name, { config: (c) => Object.assign(c.health, { speed: SPEED }) })
const healthOf = (w) => {
  const done = w.loop('health', '--json')
  assert.equal(done.status, 0, done.err)
  return { json: JSON.parse(done.out), text: w.loop('health').out }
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
  const { cpu: _cpu, power: _power, clock_mhz: _clock, ...bare } = A
  const w = speedWorld('speed-health-bare')
  for (const s of ['ST10', 'ST11', 'ST12']) measured(w, s)
  const grown = [['gate.test.mjs', 90], ['tally.test.mjs', 60]]
  measured(w, 'ST13', { on: bare, loop: grown })
  measured(w, 'ST14', { on: bare, loop: grown })
  const flags = () => (JSON.parse(w.loop('health', '--json').out).speed?.flags || []).filter((f) => f.kind !== 'share')
  assert.deepEqual(flags().find((f) => f.kind === 'cpu')?.median, 100, 'set against its builds from before')
  // Another machine alike in all a record still holds.
  measured(w, 'ST15', { on: { ...bare, id: 'host-c' }, loop: [['gate.test.mjs', 300], ['tally.test.mjs', 60]] })
  measured(w, 'ST16', { on: { ...bare, id: 'host-c' }, loop: [['gate.test.mjs', 300], ['tally.test.mjs', 60]] })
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

test("ac104b: health reads the CPU divided by each run's speed factor, so a slower power state moves no flag", () => {
  const w = speedWorld('speed-health-factor')
  for (const s of ['ST10', 'ST11', 'ST12', 'ST13', 'ST14']) measured(w, s)
  // Measured at twice the CPU, the workload twice as slow: the same divided figure.
  measured(w, 'ST15', { factor: 2 })
  measured(w, 'ST16', { factor: 2 })
  const h = healthOf(w)
  assert.equal(h.json.speed?.latest, 'ST16', 'health set the build against its machine')
  assert.equal(h.json.speed?.machine, 'host-a')
  assert.deepEqual(flagsOf(h), [])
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
  // ST10 measured at four times the CPU of its divided figure, ST11 at one, ST12 at two: by raw CPU gate.test.mjs (200
  // and 50) would rank before speed.test.mjs (70); divided, it does not.
  measured(w, 'ST10', {
    factor: 4,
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
    factor: 2,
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
    { suite: 'cargo', name: 'pinax-spec::b new', cpu_norm: 4 },
    { suite: 'loop', name: 'speed.test.mjs', cpu_norm: 70 },
  ])
  // What ST12 added, its CPU divided by its factor of 2.
  assert.deepEqual((speed.added || []).find((a) => a.story === 'ST12')?.tests, [{ suite: 'cargo', name: 'pinax-spec::c newer', cpu_norm: 3 }])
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
  assert.deepEqual(h.json.speed.browser, { cpu_norm: 40, median: 40 })
  assert.deepEqual(h.json.speed.counts.cargo, { count: 300, before: 300, against: 'ST12' })
  assert.deepEqual(flagsOf(h), [])
  const speed = JSON.parse(w.loop('tally', '--json').out).speed
  assert.deepEqual(speed.browser, { cpu_norm: 40, median: 40 }, "the tally reads it as the browser's")
  assert.doesNotMatch(JSON.stringify([speed.costliest, speed.added]), /browser/, 'no test of either list')
  for (const s of ['ST14', 'ST15']) measured(w, s, { browser: 52 })
  assert.deepEqual(flagsOf(healthOf(w)), [['browser', 'cargo', null]], 'grown past its own median, its suite not')
  lineOf(healthOf(w).text, 'test speed', 'cargo the browser of the run 52 CPU s past 125% of its median 40')
})

test("ac153f: a record that holds the browser as a suite of one test is read as the browser of its suite", () => {
  const w = speedWorld('speed-browser-apart')
  measured(w, 'ST10', { browser: 40, apart: true })
  const speed = JSON.parse(w.loop('tally', '--json').out).speed
  assert.equal(speed.browser?.cpu_norm, 40)
  assert.deepEqual(Object.keys(speed.counts), Object.keys(speed.counts).filter((suite) => suite !== 'browser'), 'no suite of its own')
  assert.doesNotMatch(JSON.stringify([speed.costliest, speed.added]), /browser/, 'no test of either list')
  lineOf(healthOf(w).text, 'test speed', 'cargo 70 CPU s, no median of its machine yet, the browser of the run 40 of them')
})

test("ac104g: the retro's brief asks for the test suites' speed every retro, and retro record refuses a block that answers neither", () => {
  const w = speedWorld('speed-retro')
  measured(w, 'ST10')
  const brief = w.loop('retro', 'brief', '--json')
  assert.equal(brief.status, 0, brief.err)
  const text = fs.readFileSync(JSON.parse(brief.out).path, 'utf8')
  const at = text.indexOf("## The test suites' speed")
  assert.ok(at >= 0, text)
  const section = text.slice(at, text.indexOf('\n## ', at + 1) < 0 ? undefined : text.indexOf('\n## ', at + 1))
  assert.match(section, /"test_speed"/, 'the block it asks for')
  assert.match(section, /arithmetic/, 'a proposal with its arithmetic from the measure')
  assert.match(section, /reason/, "or the measure's reason none is needed")
  // Neither: nothing recorded.
  const none = w.loop('retro', 'record', proposer(w, 'p1', [assessed('a script', ['.claude/skills/pinax/loop/gate.mjs'])], null))
  assert.equal(none.status, 1, none.out + none.err)
  assert.match(none.out + none.err, /test suites' speed/)
  assert.equal(proposalsOf(w), null, 'no proposal recorded')
  // A proposal the block does not hold: refused too.
  const stray = w.loop('retro', 'record', proposer(w, 'p2', [assessed('a script', ['.claude/skills/pinax/loop/gate.mjs'])], { proposal: 'no such title' }))
  assert.equal(stray.status, 1, stray.out)
  // A proposal of the block, or the measure's reason none is needed: recorded with the answer.
  const named = w.loop('retro', 'record', proposer(w, 'p3', [assessed('split gate.test.mjs', ['.claude/skills/pinax/test/gate.test.mjs'])], { proposal: 'split gate.test.mjs' }), '--json')
  assert.equal(named.status, 0, named.out + named.err)
  assert.deepEqual(JSON.parse(named.out).test_speed, { proposal: 'P1' })
  const reason = w.loop('retro', 'record', proposer(w, 'p4', []), '--json')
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
