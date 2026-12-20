// The build loop's offline tests of tally: `scripts/dev test .claude/skills/pinax/test/tally.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP, world, request, toolResult, usage, buildLines, reportOf, pushStory, landChange, build, series, tallied, changeOf, lineOf } from './harness.mjs'

// The measures the loop keeps of itself, as its config declares them (ST80's AC114).
const measuresOf = () => JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')).measures

test('every measure the tally prints is declared once in the config with the decision it serves, and where it has one, the point at which it retires', async () => {
  const declared = measuresOf()?.list || []
  assert.ok(declared.length >= 10, `the config declares the measures: ${JSON.stringify(measuresOf())}`)
  const keys = declared.map((m) => m.key)
  assert.equal(new Set(keys).size, keys.length, `each declared once: ${keys}`)
  for (const m of declared) {
    assert.ok(m.key && m.measure && m.decision, `each names its measure and its decision: ${JSON.stringify(m)}`)
    if (m.retires) assert.ok(m.retires.when && ['trial', 'cache', 'retro'].includes(m.retires.rule), `a retirement says when, by a rule the tally reads: ${JSON.stringify(m)}`)
  }
  // Every measure the tally can print has its entry: one with none is refused here.
  const { PRINTED } = await import(path.join(LOOP, 'tally.mjs'))
  assert.ok(Array.isArray(PRINTED) && PRINTED.length >= 10, `the tally names what it prints: ${PRINTED}`)
  for (const key of PRINTED) assert.ok(keys.includes(key), `the tally prints ${key}, which the config declares no decision for`)
  // The measures ST80's table deletes are gone.
  for (const gone of ['moves', 'remeasure', 'machine']) assert.ok(!PRINTED.includes(gone) && !keys.includes(gone), `${gone} is deleted`)
  // The trial and the cache measure retire on their own counts; the reading measures serve D-024's comparison and
  // retire never.
  const of = (key) => declared.find((m) => m.key === key) || {}
  assert.equal(of('trial').retires?.rule, 'trial')
  assert.equal(of('cache').retires?.rule, 'cache')
  assert.equal(of('reading').retires, undefined)
  assert.match(of('reading').decision, /^D-024: /)
})

test('the tally prints each measure under its decision, names one past its retirement as due for deletion, and one with no entry as declaring none', () => {
  const w = world('tally-measures', {
    config: (c) => {
      // The cache measure retires at the first retro after ST10 here; the proposals' count has no entry.
      assert.ok(c.measures?.list?.some((m) => m.key === 'cache'), 'the config declares its measures')
      c.measures.list.find((m) => m.key === 'cache').retires = { when: 'the first retro after ST10 decides the cache lifetime', rule: 'retro', after: 'ST10' }
      c.measures.list = c.measures.list.filter((m) => m.key !== 'proposals')
    },
  })
  w.report('ST10', reportOf('ST10', { start: '2026-12-01T10:00:00Z', end: '2026-12-01T10:30:00Z', at: '2026-12-01T10:31:00Z' }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  let out = JSON.parse(tally.out)
  const cache = (out.measures || []).find((m) => m.key === 'cache')
  assert.ok(cache, `the tally lists its measures: ${JSON.stringify(out.measures)}`)
  assert.equal(cache.due, false, 'no retro after ST10 yet')
  assert.deepEqual(out.undeclared, ['proposals'])
  const text = tally.err
  // Each line under its decision's heading: the cache line after the cache's decision and before the next heading.
  const heading = (decision) => text.split('\n').findIndex((l) => l === `== ${decision}`)
  const at = heading(cache.decision)
  assert.ok(at >= 0, `a heading for ${cache.decision}: ${text}`)
  const lines = text.split('\n')
  const next = lines.findIndex((l, i) => i > at && l.startsWith('== '))
  assert.ok(lines.slice(at + 1, next < 0 ? undefined : next).some((l) => /^cache lifetime/.test(l)), `the cache line under its decision: ${text}`)
  assert.ok(heading('no decision declared') >= 0, `a measure with no entry printed under none: ${text}`)
  assert.ok(lines.slice(heading('no decision declared') + 1).some((l) => /^proposals: /.test(l)), text)

  // A retro after ST10: the cache measure is past its retirement, named due for deletion.
  const shared = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop')
  fs.mkdirSync(shared, { recursive: true })
  fs.appendFileSync(path.join(shared, 'retros.jsonl'), `${JSON.stringify({ at: '2026-12-02T10:00:00Z', landed: 1, crossed: [], proposals: [] })}\n`)
  const after = w.loop('tally', '--json')
  out = JSON.parse(after.out)
  assert.equal(out.measures.find((m) => m.key === 'cache').due, true)
  lineOf(after.err, 'due for deletion', cache.measure, 'the first retro after ST10')
})

test("the tally records each build's longest wait and its cache writes at the 5-minute rate", () => {
  const w = world('tally-cache')
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  w.report('ST01', reportOf('ST01', { start: at(0), end: at(460), at: at(470) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const builds = JSON.parse(tally.out).cache?.builds || []
  const build = builds.find((b) => b.story === 'ST01')
  assert.ok(build, `the build's cache measure: ${JSON.stringify(builds)}`)
  assert.equal(build.longest_wait_seconds, 400)
  // 1,600 tokens written at the 1-hour rate ($10/M), against the 5-minute rate ($6.25/M).
  assert.deepEqual(build.cache_writes, { tokens: 1600, dollars: 0.016, at_5m: 0.01 })
  assert.match(tally.err, /cache lifetime over the last 1 build: 1 waited over 300 s \(longest 400 s\); builder cache writes \$0\.02, \$0\.01 at the 5-minute rate/)
})

test('health, the builds and the retro rhythm count landed stories only', () => {
  const w = world('landed-only')
  const run = (story, status, dollars, minute) =>
    w.report(story, reportOf(story, { status, dollars, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z`, at: `2026-12-01T10:${minute}:40Z` }))
  run('ST01', 'landed', 10, '01')
  run('ST02', 'stopped', 100, '02')
  run('spec-0123456789ab', 'landed', 50, '03')
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  assert.match(JSON.parse(health.out).line, /over the last 1 runs: S 1 run \$10\.00/)
  const tally = JSON.parse(w.loop('tally', '--json').out)
  assert.equal(tally.runs, 1, 'one build: a stopped run and a specs-only one are none')
  assert.equal(tally.landed, 1)
  assert.equal(tally.retro.landed_since, 1)
})

test('the tally counts a file read through rtk read as a read', () => {
  const w = world('rtk-read')
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  const lines = buildLines(at)
  lines[0] = request('m1', at(0), usage(200000, 400, 1000), [{ type: 'tool_use', id: 't1', name: 'Bash', input: { command: 'rtk read crates/x.rs' } }])
  w.transcript(lines)
  w.report('ST01', reportOf('ST01', { start: at(0), end: at(460), at: at(470) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const out = JSON.parse(tally.out)
  const builder = out.roles.find((r) => r.role === 'builder')
  assert.equal(builder?.reads?.calls, 1, JSON.stringify(builder?.reads))
  assert.equal(builder.reads.shell, 1)
  // The price of a move that gives a role its facts from a script is deleted (ST80): decided, it informs nothing.
  assert.equal(out.moves, undefined)
  assert.equal(builder.scriptable, undefined)
  assert.doesNotMatch(tally.err, /reading facts|^move: /m)
})

test('the tally names a declared size or risk its re-ratings set lower or higher in two builds or more', () => {
  const w = world('declared-misses')
  const called = (risk, rerisk, size, resize) => ({
    risk: { predicted: { level: risk, declared: risk, reason: 'why' }, rerated: { level: rerisk, reason: 'why not' }, actual: { level: 'low', triggers: [] } },
    size: { declared: size, reason: 'why', rerated: { size: resize, reason: 'why not' }, lines: 10 },
  })
  for (const [story, hour, forecast] of [
    ['ST201', '10', called('high', 'medium', 'M', 'S')],
    ['ST202', '11', called('high', 'low', 'M', 'S')],
    ['ST203', '12', called('medium', 'medium', 'S', 'M')],
    ['ST204', '13', called('low', 'medium', 'S', 'S')],
  ]) {
    const r = reportOf(story, { at: `2026-12-14T${hour}:00:00Z`, start: `2026-12-14T${hour}:00:00Z`, end: `2026-12-14T${hour}:00:00Z` })
    r.forecast = forecast
    w.report(story, r)
  }
  const before = w.sh(['git', 'status', '--porcelain'])
  const { out, text } = tallied(w)
  const declared = out.misses?.declared || []
  const of = (call, value) => declared.find((m) => m.call === call && m.declared === value)
  assert.deepEqual(of('risk', 'high'), { call: 'risk', declared: 'high', over: ['ST201', 'ST202'], under: [] })
  assert.deepEqual(of('size', 'M'), { call: 'size', declared: 'M', over: ['ST201', 'ST202'], under: [] })
  assert.ok(!of('risk', 'low') && !of('size', 'S'), `a call re-rated in one build is not named: ${JSON.stringify(declared)}`)
  assert.ok(lineOf(text, 'declared risk high', 'lower').includes('ST201, ST202'))
  assert.ok(lineOf(text, 'declared size M', 'lower').includes('ST201, ST202'))
  assert.equal(w.sh(['git', 'status', '--porcelain']), before, 'the tally changed nothing')
})

// A landed build, its builder briefed at a model and an effort, and its requests by model and effort as it ran them, as
// its report keeps them.
const OPUS_HIGH = [{ model: 'claude-opus-5-5', effort: 'high', requests: 3 }]

const ranBuild = (w, story, at, { size = 'S', dollars = 10, briefed = { model: 'opus', effort: 'high' }, split = OPUS_HIGH, ranOn = null, status = 'landed' } = {}) => {
  const session = `session-${story}`
  const r = reportOf(story, { status, size, dollars, at, start: at, end: at })
  r.session = session
  r.usage.agents[0].id = session
  r.usage.roles.builder.model = split[0].model
  r.usage.roles.builder.requests = split.reduce((n, x) => n + x.requests, 0)
  r.models = { builder: briefed }
  r.ran_on = ranOn
  r.usage.roles.builder.ran = split
  w.report(story, r)
}

test('a build any of whose builder requests ran off the configured model is kept out of health and the baselines, and listed apart', () => {
  const w = world('ran-apart')
  // ST53 ran wholly on Sonnet; ST11 began on Sonnet. Each report keeps the split.
  ranBuild(w, 'ST53', '2026-12-01T01:00:00Z', { dollars: 2, split: [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }] })
  ranBuild(w, 'ST11', '2026-12-01T02:00:00Z', {
    dollars: 3,
    split: [
      { model: 'claude-sonnet-5-5', effort: 'high', requests: 1 },
      { model: 'claude-opus-5-5', effort: 'high', requests: 5 },
    ],
  })
  for (let i = 0; i < 5; i++) ranBuild(w, `ST2${i}`, `2026-12-01T1${i}:00:00Z`, { dollars: 10 + i })
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  // Kept out: five runs, $10 to $14, whose first five set the S baseline at their median, $12.
  assert.match(JSON.parse(health.out).line, /S 5 runs \$12\.00 \(baseline \$12\.00, \+0%\)/)
  const { out, text } = tallied(w)
  assert.equal(out.runs, 5)
  assert.deepEqual(
    (out.apart || []).map((a) => [a.story, a.split]),
    [
      ['ST53', [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }]],
      [
        'ST11',
        [
          { model: 'claude-sonnet-5-5', effort: 'high', requests: 1 },
          { model: 'claude-opus-5-5', effort: 'high', requests: 5 },
        ],
      ],
    ],
  )
  const line = lineOf(text, 'kept apart', 'ST53')
  assert.ok(line.includes('claude-sonnet-5-5 at high 4') && line.includes('ST11'), line)
})

test("a build off the configured model is kept out of the judge's verdicts on loop changes and the verdict on a role's model", () => {
  const w = world('ran-judge')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'ST07')
  ranBuild(w, 'ST1400', '2026-12-14T00:00:00Z', { size: 'M', dollars: 40, ranOn: head, split: [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }] })
  series(w, 14, 5, head, {}, 1)
  const { out } = tallied(w)
  const m = changeOf(out, 'ST07').sizes.M
  assert.equal(m.after.builds, 5)
  assert.ok(!m.after.stories.includes('ST1400') && !m.before.stories.includes('ST1400'), JSON.stringify(m))
  assert.ok(!out.models.some((x) => x.role === 'builder'), `the builder's model never changed by design: ${JSON.stringify(out.models)}`)
})

test("the effort trial counts a build only when every builder request ran at its effort, and the brief keeps XS and S stories in it until that many have", () => {
  const w = world('ran-trial')
  const trial = { model: 'opus', effort: 'medium', trial: true }
  const high = [{ model: 'claude-opus-5-5', effort: 'high', requests: 3 }]
  const medium = [{ model: 'claude-opus-5-5', effort: 'medium', requests: 3 }]
  // ST60, ST61 and ST43 were briefed at medium in the trial and ran every request at high; ST30 and ST31 ran at medium.
  ranBuild(w, 'ST60', '2026-12-02T01:00:00Z', { briefed: trial, split: high })
  ranBuild(w, 'ST61', '2026-12-02T02:00:00Z', { briefed: trial, split: high })
  ranBuild(w, 'ST43', '2026-12-02T03:00:00Z', { briefed: trial, split: high })
  ranBuild(w, 'ST30', '2026-12-02T04:00:00Z', { briefed: trial, split: medium })
  ranBuild(w, 'ST31', '2026-12-02T05:00:00Z', { briefed: trial, split: medium })
  const { out, text } = tallied(w)
  assert.equal(out.trial.builds, 2, JSON.stringify(out.trial))
  lineOf(text, 'trial of medium effort', '2 of 5 builds')
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  const said = lineOf(health.out, 'trial', 'off its effort')
  assert.ok(said.includes('3 of 5') && ['ST60', 'ST61', 'ST43'].every((e) => said.includes(e)), said)
  const brief = JSON.parse(w.loop('brief', 'EP1', 'ST01', '--json').out)
  assert.deepEqual(brief.models.builder, trial, 'two trial builds ran at its effort, of the five it counts')
})

test('the effort trial counts no build off the configured model, and the brief counts landed builds as the tally does', () => {
  const w = world('ran-trial-model')
  const trial = { model: 'opus', effort: 'medium', trial: true }
  const medium = [{ model: 'claude-opus-5-5', effort: 'medium', requests: 3 }]
  for (let i = 0; i < 4; i++) ranBuild(w, `ST3${i}`, `2026-12-02T0${i}:00:00Z`, { briefed: trial, split: medium })
  // At the trial's effort, but on Sonnet; and a run at its effort that stopped.
  ranBuild(w, 'ST40', '2026-12-02T05:00:00Z', { briefed: trial, split: [{ model: 'claude-sonnet-5-5', effort: 'medium', requests: 3 }] })
  ranBuild(w, 'ST41', '2026-12-02T06:00:00Z', { briefed: trial, split: medium, status: 'stopped' })
  assert.equal(tallied(w).out.trial.builds, 4)
  const brief = JSON.parse(w.loop('brief', 'EP1', 'ST01', '--json').out)
  assert.deepEqual(brief.models.builder, trial, 'four builds counted, of the five the trial counts')
})

test('a report predicts no triggers, and the tally names no trigger miss', () => {
  const w = world('no-predicted-triggers', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushStory(w, { extra: { 'scripts/check.d/more': '#!/bin/sh\n' } })
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('land').status, 0)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(r.forecast.risk.predicted.triggers, undefined, `no triggers predicted: ${JSON.stringify(r.forecast.risk.predicted)}`)

  // A risk trigger predicted over or under its diff, in reports from before stories declared their calls, is no
  // measure (ST80): reports that predicted some name no miss.
  const t = world('no-predicted-misses')
  const LOOPS = "the loop's own scripts"
  const raised = (triggers) => ({ level: triggers.length ? 'medium' : 'low', triggers: triggers.map((x) => ({ trigger: x, level: 'medium' })) })
  for (const [story, hour] of [['ST203', '12'], ['ST204', '13']]) {
    const each = reportOf(story, { at: `2026-12-14T${hour}:00:00Z`, start: `2026-12-14T${hour}:00:00Z`, end: `2026-12-14T${hour}:00:00Z` })
    each.forecast = { risk: { predicted: raised([LOOPS]), actual: raised([]) } }
    t.report(story, each)
  }
  const { out, text } = tallied(t)
  assert.equal(out.misses?.risk, undefined, JSON.stringify(out.misses))
  assert.doesNotMatch(text, /the risk trigger/)
})

test("health names each baseline's date, the loop commit whose tally computed it and the builds it was taken from", () => {
  const recorded = { dollars: 8, minutes: 30, provisional: false, at: '2026-11-30', commit: '0123456789abcdef0123456789abcdef01234567', builds: ['ST10', 'ST11', 'ST12', 'ST13', 'ST14'] }
  const w = world('baselines', { config: (c) => Object.assign(c.health.baseline, { S: recorded }) })
  w.report('ST01', reportOf('ST01', { dollars: 10, at: '2026-12-01T10:00:40Z', start: '2026-12-01T10:00:00Z', end: '2026-12-01T10:00:30Z' }))
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  const line = lineOf(health.out, 'baseline', '2026-11-30')
  for (const x of ['S', '$8.00', '30 min', '0123456789ab', 'ST10, ST11, ST12, ST13, ST14']) assert.ok(line.includes(x), `${x} in ${line}`)
  // The checkout's own baselines are recorded so, each a decision taken at a date.
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  for (const [size, b] of Object.entries(cfg.health.baseline)) {
    assert.match(String(b.at), /^\d{4}-\d{2}-\d{2}$/, `${size}'s baseline names its date`)
    assert.match(String(b.commit), /^[0-9a-f]{12,40}$/, `${size}'s baseline names the loop commit whose tally computed it`)
    assert.ok(Array.isArray(b.builds), `${size}'s baseline names its builds`)
    assert.equal(b.provisional, b.builds.length < cfg.health.settle, `${size}'s baseline is provisional while it has fewer than ${cfg.health.settle} builds`)
  }
})

test('a provisional baseline settles at the median of its first five builds once it has them', () => {
  const w = world('baseline-settles', { config: (c) => Object.assign(c.health.baseline, { S: { dollars: 8, minutes: 30, provisional: true, at: '2026-12-19', commit: '0123456789ab', builds: ['ST10'] } }) })
  const run = (story, dollars, minute) => w.report(story, reportOf(story, { dollars, at: `2026-12-01T10:${minute}:40Z`, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z` }))
  ;[4, 5, 6, 7].forEach((d, i) => run(`ST2${i}`, d, `0${i}`))
  assert.match(JSON.parse(w.loop('health', '--json').out).line, /provisional baseline \$8\.00/)
  run('ST24', 100, '04')
  run('ST25', 200, '05')
  assert.match(JSON.parse(w.loop('health', '--json').out).line, /S 6 runs \$6\.50 \(baseline \$6\.00/, 'the median of its first five')
})

// A request whose tool calls are those given, each a [name, input] pair; a tool's result follows each call.
const calling = (id, at, calls) => [
  request(id, at, usage(1000, 10, 10), calls.map(([name, input], i) => ({ type: 'tool_use', id: `${id}-t${i}`, name, input }))),
  ...calls.map((_, i) => toolResult(`${id}-t${i}`, at, 'x')),
]
const READ = ['Read', { file_path: 'crates/x.rs' }]

test('the tally counts, for each role of each build, the read requests that directly follow another read request', () => {
  const w = world('reads-together')
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  // The builder: a read, two reads together (after a read), the tests, a shell read (after a command), two reads (after a
  // read), an edit, a read beside an edit (no read request), the end: 4 read requests, 2 of them right after another.
  w.transcript([
    ...calling('m1', at(0), [READ]),
    ...calling('m2', at(2), [READ, ['Grep', { pattern: 'x' }]]),
    ...calling('m3', at(4), [['Bash', { command: 'scripts/dev test tests/tests/a.rs' }]]),
    ...calling('m4', at(6), [['Bash', { command: "sed -n '1,20p' crates/x.rs" }]]),
    ...calling('m5', at(8), [READ, READ]),
    ...calling('m6', at(10), [['Edit', { file_path: 'crates/x.rs' }]]),
    ...calling('m7', at(12), [READ, ['Edit', { file_path: 'crates/x.rs' }]]),
    request('m8', at(14), usage(1000, 10, 10)),
  ])
  // The general reviewer: two reads one a request, then its findings: 2 read requests, 1 right after another.
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
  fs.mkdirSync(folder, { recursive: true })
  const reviewer = [...calling('g1', at(20), [READ]), ...calling('g2', at(22), [READ]), request('g3', at(24), usage(1000, 10, 10))]
  fs.writeFileSync(path.join(folder, 'agent-a1.jsonl'), `${reviewer.map((l) => JSON.stringify(l)).join('\n')}\n`)
  const r = reportOf('ST01', { start: at(0), end: at(15), at: at(30) })
  r.usage.agents.push({ id: 'a1', label: 'review: general', role: 'general', model: 'claude-opus-5-5', start: at(20), end: at(25) })
  r.usage.roles.general = { model: 'claude-opus-5-5', tokens: { input: 30, output: 30, cache_read: 3000, cache_write: 30 }, dollars: 1, requests: 3, tools: { Read: 2 }, failures: 0 }
  w.report('ST01', r)

  const { out, text } = tallied(w)
  const build = (out.reads_together || []).find((b) => b.story === 'ST01')
  assert.ok(build, `the build's reads together: ${JSON.stringify(out.reads_together)}`)
  assert.deepEqual(build.roles, { builder: { reads: 4, after_read: 2 }, general: { reads: 2, after_read: 1 } })
  const builder = out.roles.find((x) => x.role === 'builder')
  assert.deepEqual(builder.together, { builds: 1, reads: 4, after_read: 2 })
  lineOf(text, 'role builder', '2 of 4 read requests right after another')
  lineOf(text, 'role general', '1 of 2 read requests right after another')
})

test('the tally sets the read requests that follow another by loop change, beside dollars', () => {
  const w = world('reads-together-judged')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  const before = series(w, 13, 5, start)
  const { head } = landChange(w, 'ST07')
  const after = series(w, 14, 5, head)
  // Before the change each builder read four files one a request (3 right after another); on it, in two requests (1).
  const builder = (story, at, groups) => [...groups.flatMap((n, j) => calling(`${story}-r${j}`, at, Array(n).fill(READ))), request(`${story}-end`, at, usage(1000, 10, 10))]
  w.transcript([
    ...before.map((s, i) => builder(s, `2026-12-13T${String(i).padStart(2, '0')}:00:00Z`, [1, 1, 1, 1])).flat(),
    ...after.map((s, i) => builder(s, `2026-12-14T${String(i).padStart(2, '0')}:00:00Z`, [2, 2])).flat(),
  ])
  const { out, text } = tallied(w)
  const m = changeOf(out, 'ST07').sizes.M
  assert.deepEqual([m.before.dollars, m.after.dollars], [12, 12])
  assert.deepEqual([m.before.reads_after_reads, m.after.reads_after_reads], [3, 1], JSON.stringify(m))
  // The verdict's line and the reading measure's, each under its own decision (ST80).
  lineOf(text, 'ST07', 'dollars $12.00 before')
  lineOf(text, 'ST07', 'reads after reads 3 a build before, 1 after')
})

test('the trial retires once it has counted its builds, and the cache measure once it has measured the cache rule\'s builds', () => {
  const dueOf = (w, key) => (JSON.parse(w.loop('tally', '--json').out).measures || []).find((m) => m.key === key)?.due
  // The trial counts five builds and none ran: not due. One that counts none has counted them all.
  assert.equal(dueOf(world('trial-running'), 'trial'), false)
  assert.equal(dueOf(world('trial-counted', { config: (c) => (c.models.builder.trial.builds = 0) }), 'trial'), true)
  // The cache rule asks for one build here: none measured, not due; one measured, due.
  const w = world('cache-counted', { config: (c) => (c.cache.builds = 1) })
  assert.equal(dueOf(w, 'cache'), false)
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  w.report('ST01', reportOf('ST01', { start: at(0), end: at(460), at: at(470) }))
  assert.equal(dueOf(w, 'cache'), true)
  lineOf(w.loop('tally').out, 'due for deletion', 'the cache measure')
})
