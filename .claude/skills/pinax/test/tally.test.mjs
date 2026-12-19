// The build loop's offline tests of tally: `scripts/dev test .claude/skills/pinax/test/tally.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP, world, request, usage, buildLines, reportOf, pushEpic, landChange, build, series, tallied, changeOf, lineOf, ranLine } from './harness.mjs'

test('the tally prices a move by the requests it would remove, not by its share of the calls', () => {
  const w = world('tally-moves')
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  w.report('E01', reportOf('E01', { start: at(0), end: at(460), at: at(470) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const move = JSON.parse(tally.out).moves.find((m) => m.role === 'builder')
  assert.ok(move, `a move for the builder: ${tally.err}`)
  // The one request that only read: its 200,000 cache-read tokens at $0.5/M and 400 output tokens at $25/M, less the
  // 1-hour cache write of the 500 tokens of facts it read ($10/M): $0.1 + $0.01 - $0.005. Its share of the calls
  // (1 of 2) times the builder's $10 would say $5.
  assert.equal(move.dollars, 0.105, move.arithmetic)
  assert.match(move.arithmetic, /\b1 of 3 requests\b/)
  assert.doesNotMatch(move.arithmetic, /\$5\.00/)
})

test("the tally records each build's longest wait and its cache writes at the 5-minute rate", () => {
  const w = world('tally-cache')
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  w.report('E01', reportOf('E01', { start: at(0), end: at(460), at: at(470) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const builds = JSON.parse(tally.out).cache?.builds || []
  const build = builds.find((b) => b.epic === 'E01')
  assert.ok(build, `the build's cache measure: ${JSON.stringify(builds)}`)
  assert.equal(build.longest_wait_seconds, 400)
  // 1,600 tokens written at the 1-hour rate ($10/M), against the 5-minute rate ($6.25/M).
  assert.deepEqual(build.cache_writes, { tokens: 1600, dollars: 0.016, at_5m: 0.01 })
  assert.match(tally.err, /cache lifetime over the last 1 build: 1 waited over 300 s \(longest 400 s\); builder cache writes \$0\.02, \$0\.01 at the 5-minute rate/)
})

test('health, the builds and the retro rhythm count landed epics only', () => {
  const w = world('landed-only')
  const run = (epic, status, dollars, minute) =>
    w.report(epic, reportOf(epic, { status, dollars, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z`, at: `2026-12-01T10:${minute}:40Z` }))
  run('E01', 'landed', 10, '01')
  run('E02', 'stopped', 100, '02')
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
  w.report('E01', reportOf('E01', { start: at(0), end: at(460), at: at(470) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const move = JSON.parse(tally.out).moves.find((m) => m.role === 'builder')
  assert.ok(move, `a move for the builder: ${tally.err}`)
  assert.match(move.arithmetic, /\b1 of 3 requests only read facts \(1 reads, 1 through the shell\)/)
})

test('the tally names a risk trigger predicted over or under its diff in two builds or more, and changes nothing', () => {
  const w = world('misses')
  const pair = (predicted, actual) => ({
    risk: {
      predicted: { level: predicted.length ? 'medium' : 'low', triggers: predicted.map((t) => ({ trigger: t, level: 'medium' })) },
      actual: { level: actual.length ? 'medium' : 'low', triggers: actual.map((t) => ({ trigger: t, level: 'medium' })) },
    },
  })
  const LOOPS = "the loop's own scripts"
  const DEV = 'the sandbox, the dev commands or CI'
  const SCOPE = 'the real-store guard or the store\'s selection'
  for (const [epic, hour, forecast] of [
    ['E101', '10', pair([LOOPS], [])],
    ['E102', '11', pair([LOOPS], [])],
    ['E103', '12', pair([LOOPS], [LOOPS])],
    ['E104', '13', pair([], [DEV])],
    ['E105', '14', pair([], [SCOPE])],
    ['E106', '15', pair([], [SCOPE])],
  ]) {
    const r = reportOf(epic, { at: `2026-12-13T${hour}:00:00Z`, start: `2026-12-13T${hour}:00:00Z`, end: `2026-12-13T${hour}:00:00Z` })
    r.forecast = forecast
    w.report(epic, r)
  }
  const before = w.sh(['git', 'status', '--porcelain'])
  const { out, text } = tallied(w)
  const named = Object.fromEntries((out.misses?.risk || []).map((m) => [m.name, m]))
  assert.deepEqual(named[LOOPS], { name: LOOPS, over: ['E101', 'E102'], under: [] })
  assert.deepEqual(named[SCOPE], { name: SCOPE, over: [], under: ['E105', 'E106'] })
  assert.ok(!named[DEV], `a miss in one build is not named: ${JSON.stringify(out.misses)}`)
  const line = lineOf(text, LOOPS, 'over')
  assert.ok(line.includes('E101, E102'), line)
  assert.ok(lineOf(text, SCOPE, 'under').includes('E105, E106'))
  assert.equal(w.sh(['git', 'status', '--porcelain']), before, 'the tally changed nothing')
})

test('the tally names a declared size or risk its re-ratings set lower or higher in two builds or more', () => {
  const w = world('declared-misses')
  const called = (risk, rerisk, size, resize) => ({
    risk: { predicted: { level: risk, declared: risk, reason: 'why' }, rerated: { level: rerisk, reason: 'why not' }, actual: { level: 'low', triggers: [] } },
    size: { declared: size, reason: 'why', rerated: { size: resize, reason: 'why not' }, lines: 10 },
  })
  for (const [epic, hour, forecast] of [
    ['E201', '10', called('high', 'medium', 'M', 'S')],
    ['E202', '11', called('high', 'low', 'M', 'S')],
    ['E203', '12', called('medium', 'medium', 'S', 'M')],
    ['E204', '13', called('low', 'medium', 'S', 'S')],
  ]) {
    const r = reportOf(epic, { at: `2026-12-14T${hour}:00:00Z`, start: `2026-12-14T${hour}:00:00Z`, end: `2026-12-14T${hour}:00:00Z` })
    r.forecast = forecast
    w.report(epic, r)
  }
  const before = w.sh(['git', 'status', '--porcelain'])
  const { out, text } = tallied(w)
  const declared = out.misses?.declared || []
  const of = (call, value) => declared.find((m) => m.call === call && m.declared === value)
  assert.deepEqual(of('risk', 'high'), { call: 'risk', declared: 'high', over: ['E201', 'E202'], under: [] })
  assert.deepEqual(of('size', 'M'), { call: 'size', declared: 'M', over: ['E201', 'E202'], under: [] })
  assert.ok(!of('risk', 'low') && !of('size', 'S'), `a call re-rated in one build is not named: ${JSON.stringify(declared)}`)
  assert.ok(lineOf(text, 'declared risk high', 'lower').includes('E201, E202'))
  assert.ok(lineOf(text, 'declared size M', 'lower').includes('E201, E202'))
  assert.equal(w.sh(['git', 'status', '--porcelain']), before, 'the tally changed nothing')
})

// A session's own transcript, under any name, in the world's records of Claude Code.
const sessionLog = (w, session, lines) => {
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'))
  fs.mkdirSync(folder, { recursive: true })
  fs.writeFileSync(path.join(folder, `${session}.jsonl`), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
}

// A landed build, its builder briefed at a model and an effort, and its requests by model and effort as it ran them: in
// its report, or, for a report written before it kept them (old), only in its session's transcript.
const OPUS_HIGH = [{ model: 'claude-opus-5-5', effort: 'high', requests: 3 }]

const ranBuild = (w, epic, at, { size = 'S', dollars = 10, briefed = { model: 'opus', effort: 'high' }, split = OPUS_HIGH, old = false, ranOn = null, status = 'landed' } = {}) => {
  const session = `session-${epic}`
  const r = reportOf(epic, { status, size, dollars, at, start: at, end: at })
  r.session = session
  r.usage.agents[0].id = session
  r.usage.roles.builder.model = split[0].model
  r.usage.roles.builder.requests = split.reduce((n, x) => n + x.requests, 0)
  r.models = { builder: briefed }
  r.ran_on = ranOn
  if (old) sessionLog(w, session, split.flatMap((x, i) => Array.from({ length: x.requests }, (_, k) => ranLine(`${epic}-${i}-${k}`, at, x.model, x.effort))))
  else r.usage.roles.builder.ran = split
  w.report(epic, r)
}

test('a build any of whose builder requests ran off the configured model is kept out of health and the baselines, and listed apart', () => {
  const w = world('ran-apart')
  // E53 ran wholly on Sonnet, its report written before reports kept the split: its transcript says so. E11 began on
  // Sonnet, its report keeping the split.
  ranBuild(w, 'E53', '2026-12-01T01:00:00Z', { dollars: 2, old: true, split: [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }] })
  ranBuild(w, 'E11', '2026-12-01T02:00:00Z', {
    dollars: 3,
    split: [
      { model: 'claude-sonnet-5-5', effort: 'high', requests: 1 },
      { model: 'claude-opus-5-5', effort: 'high', requests: 5 },
    ],
  })
  for (let i = 0; i < 5; i++) ranBuild(w, `E2${i}`, `2026-12-01T1${i}:00:00Z`, { dollars: 10 + i, old: i === 0 })
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  // Kept out: five runs, $10 to $14, whose first five set the S baseline at their median, $12.
  assert.match(JSON.parse(health.out).line, /S 5 runs \$12\.00 \(baseline \$12\.00, \+0%\)/)
  const { out, text } = tallied(w)
  assert.equal(out.runs, 5)
  assert.deepEqual(
    (out.apart || []).map((a) => [a.epic, a.split]),
    [
      ['E53', [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }]],
      [
        'E11',
        [
          { model: 'claude-sonnet-5-5', effort: 'high', requests: 1 },
          { model: 'claude-opus-5-5', effort: 'high', requests: 5 },
        ],
      ],
    ],
  )
  const line = lineOf(text, 'kept apart', 'E53')
  assert.ok(line.includes('claude-sonnet-5-5 at high 4') && line.includes('E11'), line)
})

test("a build off the configured model is kept out of the judge's verdicts on loop changes and the verdict on a role's model", () => {
  const w = world('ran-judge')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'E07')
  ranBuild(w, 'E1400', '2026-12-14T00:00:00Z', { size: 'M', dollars: 40, ranOn: head, split: [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }] })
  series(w, 14, 5, head, {}, 1)
  const { out } = tallied(w)
  const m = changeOf(out, 'E07').sizes.M
  assert.equal(m.after.builds, 5)
  assert.ok(!m.after.epics.includes('E1400') && !m.before.epics.includes('E1400'), JSON.stringify(m))
  assert.ok(!out.models.some((x) => x.role === 'builder'), `the builder's model never changed by design: ${JSON.stringify(out.models)}`)
})

test("the effort trial counts a build only when every builder request ran at its effort, and the brief keeps XS and S epics in it until that many have", () => {
  const w = world('ran-trial')
  const trial = { model: 'opus', effort: 'medium', trial: true }
  const high = [{ model: 'claude-opus-5-5', effort: 'high', requests: 3 }]
  const medium = [{ model: 'claude-opus-5-5', effort: 'medium', requests: 3 }]
  // E60 and E61 were briefed at medium in the trial and ran every request at high, as their transcripts show; E43 too,
  // its report keeping the split; E30 and E31 ran at medium.
  ranBuild(w, 'E60', '2026-12-02T01:00:00Z', { briefed: trial, split: high, old: true })
  ranBuild(w, 'E61', '2026-12-02T02:00:00Z', { briefed: trial, split: high, old: true })
  ranBuild(w, 'E43', '2026-12-02T03:00:00Z', { briefed: trial, split: high })
  ranBuild(w, 'E30', '2026-12-02T04:00:00Z', { briefed: trial, split: medium })
  ranBuild(w, 'E31', '2026-12-02T05:00:00Z', { briefed: trial, split: medium, old: true })
  const { out, text } = tallied(w)
  assert.equal(out.trial.builds, 2, JSON.stringify(out.trial))
  lineOf(text, 'trial of medium effort', '2 of 5 builds')
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  const said = lineOf(health.out, 'trial', 'off its effort')
  assert.ok(said.includes('3 of 5') && ['E60', 'E61', 'E43'].every((e) => said.includes(e)), said)
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.deepEqual(brief.models.builder, trial, 'two trial builds ran at its effort, of the five it counts')
})

test('the effort trial counts no build off the configured model, and the brief counts landed builds as the tally does', () => {
  const w = world('ran-trial-model')
  const trial = { model: 'opus', effort: 'medium', trial: true }
  const medium = [{ model: 'claude-opus-5-5', effort: 'medium', requests: 3 }]
  for (let i = 0; i < 4; i++) ranBuild(w, `E3${i}`, `2026-12-02T0${i}:00:00Z`, { briefed: trial, split: medium })
  // At the trial's effort, but on Sonnet; and a run at its effort that stopped.
  ranBuild(w, 'E40', '2026-12-02T05:00:00Z', { briefed: trial, split: [{ model: 'claude-sonnet-5-5', effort: 'medium', requests: 3 }] })
  ranBuild(w, 'E41', '2026-12-02T06:00:00Z', { briefed: trial, split: medium, status: 'stopped' })
  assert.equal(tallied(w).out.trial.builds, 4)
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.deepEqual(brief.models.builder, trial, 'four builds counted, of the five the trial counts')
})

test('a report predicts no triggers, and the tally counts trigger misses only in the reports that predicted some', () => {
  const w = world('no-predicted-triggers', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushEpic(w, { extra: { 'scripts/check.d/more': '#!/bin/sh\n' } })
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(r.forecast.risk.predicted.triggers, undefined, `no triggers predicted: ${JSON.stringify(r.forecast.risk.predicted)}`)

  // Two builds whose reports predicted no triggers, their diffs raising one: no miss. Two that predicted one their
  // diffs did not raise: a miss, as before.
  const t = world('no-predicted-misses')
  const DEV = 'the sandbox, the dev commands or CI'
  const LOOPS = "the loop's own scripts"
  const raised = (triggers) => ({ level: triggers.length ? 'medium' : 'low', triggers: triggers.map((x) => ({ trigger: x, level: 'medium' })) })
  for (const [epic, hour, predicted, actual] of [
    ['E201', '10', { level: 'low' }, raised([DEV])],
    ['E202', '11', { level: 'low' }, raised([DEV])],
    ['E203', '12', raised([LOOPS]), raised([])],
    ['E204', '13', raised([LOOPS]), raised([])],
  ]) {
    const each = reportOf(epic, { at: `2026-12-14T${hour}:00:00Z`, start: `2026-12-14T${hour}:00:00Z`, end: `2026-12-14T${hour}:00:00Z` })
    each.forecast = { risk: { predicted, actual } }
    t.report(epic, each)
  }
  const { out } = tallied(t)
  const named = Object.fromEntries((out.misses?.risk || []).map((m) => [m.name, m]))
  assert.ok(!named[DEV], `no miss where nothing was predicted: ${JSON.stringify(out.misses)}`)
  assert.deepEqual(named[LOOPS], { name: LOOPS, over: ['E203', 'E204'], under: [] })
})

test('the tally reads a report written before the span from its transcripts by the same span, never rewriting it; one whose transcripts are gone counts as written, named', () => {
  const w = world('recount')
  const t0 = Date.parse('2026-12-10T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  // E05's report, written before the span: charged from the end of another run's report, $0.12 and no minutes.
  const old = reportOf('E05', { dollars: 0.12, at: at(400), start: at(300), end: at(300) })
  old.session = 'session-E05'
  old.usage.agents[0].id = 'session-E05'
  old.usage.minutes = 0
  w.report('E05', old)
  fs.writeFileSync(path.join(w.work, 'tmp', 'loop', 'E05', 'events.jsonl'), `${JSON.stringify({ step: 'brief', at: at(0), end: at(1), exit: 0, session: 'session-E05' })}\n`)
  // Each request $0.85005 at Opus's prices: the build's three, from its brief on, and one from before it.
  const big = () => usage(1000000, 10000, 10000)
  sessionLog(w, 'session-E05', [request('x0', at(-600), big()), request('x1', at(60), big()), request('x2', at(120), big()), request('x3', at(300), big())])
  const file = path.join(w.work, 'tmp', 'loop', 'E05', 'report.json')
  const written = fs.readFileSync(file, 'utf8')
  // E06's report, written before the span, whose session's transcripts are gone.
  const gone = reportOf('E06', { size: 'M', dollars: 7, at: at(900), start: at(800), end: at(850) })
  gone.session = 'session-E06'
  w.report('E06', gone)
  const { out, text } = tallied(w)
  assert.match(out.line, /S 1 run \$2\.55/, 'E05 as its transcripts show it ran, from its brief')
  assert.match(out.line, /M 1 run \$7\.00/, 'E06 as it was written')
  assert.equal(out.health.S.minutes, 4)
  assert.deepEqual(out.as_written, ['E06'])
  lineOf(text, 'E06', 'as written')
  assert.equal(fs.readFileSync(file, 'utf8'), written, 'the report is never rewritten')
})

test("health names each baseline's date, the loop commit whose tally computed it and the builds it was taken from", () => {
  const recorded = { dollars: 8, minutes: 30, provisional: false, at: '2026-12-19', commit: '0123456789abcdef0123456789abcdef01234567', builds: ['E10', 'E11', 'E12', 'E13', 'E14'] }
  const w = world('baselines', { config: (c) => Object.assign(c.health.baseline, { S: recorded }) })
  w.report('E01', reportOf('E01', { dollars: 10, at: '2026-12-01T10:00:40Z', start: '2026-12-01T10:00:00Z', end: '2026-12-01T10:00:30Z' }))
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  const line = lineOf(health.out, 'baseline', '2026-12-19')
  for (const x of ['S', '$8.00', '30 min', '0123456789ab', 'E10, E11, E12, E13, E14']) assert.ok(line.includes(x), `${x} in ${line}`)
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
  const w = world('baseline-settles', { config: (c) => Object.assign(c.health.baseline, { S: { dollars: 8, minutes: 30, provisional: true, at: '2026-12-19', commit: '0123456789ab', builds: ['E10'] } }) })
  const run = (epic, dollars, minute) => w.report(epic, reportOf(epic, { dollars, at: `2026-12-01T10:${minute}:40Z`, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z` }))
  ;[4, 5, 6, 7].forEach((d, i) => run(`E2${i}`, d, `0${i}`))
  assert.match(JSON.parse(w.loop('health', '--json').out).line, /provisional baseline \$8\.00/)
  run('E24', 100, '04')
  run('E25', 200, '05')
  assert.match(JSON.parse(w.loop('health', '--json').out).line, /S 6 runs \$6\.50 \(baseline \$6\.00/, 'the median of its first five')
})
