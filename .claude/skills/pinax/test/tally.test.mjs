// The build loop's offline tests of tally: `scripts/dev test .claude/skills/pinax/test/tally.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP, world, request, toolResult, usage, buildLines, reportOf, landChange, build, series, tallied, changeOf, lineOf, builtToGate } from './harness.mjs'
import { LOOP_LONG } from './harness-long.mjs'

// The measures the loop keeps of itself, as its config declares them (ST80's AC114).
const measuresOf = () => JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')).measures

test('every measure the tally prints is declared once in the config with the decision it serves, and where it has one, the point at which it retires', async () => {
  const declared = measuresOf()?.list || []
  assert.ok(declared.length >= 10, `the config declares the measures: ${JSON.stringify(measuresOf())}`)
  const keys = declared.map((m) => m.key)
  assert.equal(new Set(keys).size, keys.length, `each declared once: ${keys}`)
  for (const m of declared) {
    assert.ok(m.key && m.measure && m.decision, `each names its measure and its decision: ${JSON.stringify(m)}`)
    if (m.retires) assert.ok(m.retires.when && ['retro'].includes(m.retires.rule), `a retirement says when, by a rule the tally reads: ${JSON.stringify(m)}`)
  }
  // Every measure the tally can print has its entry: one with none is refused here.
  const { PRINTED } = await import(path.join(LOOP, 'tally.mjs'))
  assert.ok(Array.isArray(PRINTED) && PRINTED.length >= 10, `the tally names what it prints: ${PRINTED}`)
  for (const key of PRINTED) assert.ok(keys.includes(key), `the tally prints ${key}, which the config declares no decision for`)
  // The measures ST80's table deletes are gone.
  for (const gone of ['moves', 'remeasure', 'machine']) assert.ok(!PRINTED.includes(gone) && !keys.includes(gone), `${gone} is deleted`)
  // The reading and cache measures retired with their verdicts (P55).
  for (const gone of ['reading', 'cache']) assert.ok(!PRINTED.includes(gone) && !keys.includes(gone), `${gone} is retired`)
  // The measures this change adds, each with its decision (D-030, P41, P46, P48).
  for (const key of ['fit', 'model_trials', 'carry', 'compactions', 'spec_runs']) assert.ok(PRINTED.includes(key) && keys.includes(key), `${key} is printed and declared`)
})

test('the tally prints each measure under its decision, names one past its retirement as due for deletion, and one with no entry as declaring none', () => {
  const w = world('tally-measures', {
    config: (c) => {
      // The CI measure retires at the first retro after ST10 here; the proposals' count has no entry.
      assert.ok(c.measures?.list?.some((m) => m.key === 'ci'), 'the config declares its measures')
      c.measures.list.find((m) => m.key === 'ci').retires = { when: 'the first retro after ST10 decides CI', rule: 'retro', after: 'ST10' }
      c.measures.list = c.measures.list.filter((m) => m.key !== 'proposals')
    },
  })
  // Landed before the retro below, and reported again after it.
  w.report('ST10', { ...reportOf('ST10', { start: '2026-12-01T10:00:00Z', end: '2026-12-01T10:30:00Z', at: '2026-12-03T10:31:00Z' }), landed_at: '2026-12-01T10:31:00Z' })
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  let out = JSON.parse(tally.out)
  const cache = (out.measures || []).find((m) => m.key === 'ci')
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
  assert.ok(lines.slice(at + 1, next < 0 ? undefined : next).some((l) => /^CI/.test(l)), `the CI line under its decision: ${text}`)
  assert.ok(heading('no decision declared') >= 0, `a measure with no entry printed under none: ${text}`)
  assert.ok(lines.slice(heading('no decision declared') + 1).some((l) => /^proposals: /.test(l)), text)

  // A retro after ST10: the CI measure is past its retirement, named due for deletion.
  const shared = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop')
  fs.mkdirSync(shared, { recursive: true })
  fs.appendFileSync(path.join(shared, 'retros.jsonl'), `${JSON.stringify({ at: '2026-12-02T10:00:00Z', landed: 1, crossed: [], proposals: [] })}\n`)
  const after = w.loop('tally', '--json')
  out = JSON.parse(after.out)
  assert.equal(out.measures.find((m) => m.key === 'ci').due, true)
  lineOf(after.err, 'due for deletion', cache.measure, 'the first retro after ST10')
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

test('a report predicts no triggers, and the tally names no trigger miss', () => {
  const w = world('no-predicted-triggers', { at: 'pushed', code: { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'scripts/check.d/more': '#!/bin/sh\n' }, config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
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

const long = (lines) => 'x\n'.repeat(lines)
// The files given land on the base in a merge of as many commits as `commits`, at a time given.
const mergedAt = (w, at, files, commits = 1) => {
  Object.assign(w.env, { GIT_COMMITTER_DATE: at, GIT_AUTHOR_DATE: at })
  w.sh(['git', 'checkout', '-q', '-b', 'side'])
  for (let i = commits; i > 0; i--) {
    for (const [rel, text] of Object.entries(files)) w.write(rel, `${text}${'y\n'.repeat(i - 1)}`)
    w.sh(['git', 'add', ...Object.keys(files)])
    w.sh(['git', 'commit', '-q', '-m', 'feat: a part'])
  }
  w.sh(['git', 'checkout', '-q', 'main'])
  w.sh(['git', 'merge', '-q', '--no-ff', '-m', 'feat: a story', 'side'])
  w.sh(['git', 'branch', '-q', '-D', 'side'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  delete w.env.GIT_COMMITTER_DATE
  delete w.env.GIT_AUTHOR_DATE
}
const heldRetro = (w, record) => {
  const shared = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop')
  fs.mkdirSync(shared, { recursive: true })
  fs.appendFileSync(path.join(shared, 'retros.jsonl'), `${JSON.stringify({ landed: 0, crossed: [], proposals: [], ...record })}\n`)
}

test('AC214g: the tally lists each file of code over its limit, the longest first, with its lines, its limit and the merges that changed it since the last retro', () => {
  const w = world('ac214g-long')
  mergedAt(w, '2098-01-01T00:00:00Z', { 'crates/pinax-kernel/src/long.rs': long(1001), 'web/src/wide.tsx': long(1002), 'tests/tests/long.rs': long(1600) })
  heldRetro(w, { at: '2098-02-01T00:00:00Z' })
  mergedAt(w, '2098-03-01T00:00:00Z', { 'crates/pinax-kernel/src/long.rs': long(1100) }, 3)
  mergedAt(w, '2098-03-02T00:00:00Z', {
    'crates/pinax-kernel/src/long.rs': long(1200),
    'scripts/long': long(1501),
    'tools/archcheck/src/long.rs': long(1010),
    'xtask/src/long.rs': long(1011),
    '.claude/skills/pinax/test/long.test.mjs': long(1511),
    'tests/src/long.rs': long(1512),
  })
  // None is over: each at its limit, or no code written by hand.
  mergedAt(w, '2098-03-03T00:00:00Z', {
    'crates/pinax-kernel/src/at.rs': long(1000),
    'tests/tests/at.rs': long(1500),
    'tests/src/at.rs': long(1500),
    'scripts/at': long(1500),
    '.claude/skills/pinax/test/at.test.mjs': long(1500),
    'web/src/generated.ts': long(4000),
    'crates/pinax-kernel/clippy.toml': long(4000),
    'Cargo.lock': long(4000),
    'web/package-lock.json': long(4000),
    'scripts/test-times.json': long(4000),
    'tests/fixtures/golden/long.snap': long(4000),
    'docs/design/long.md': long(4000),
    'README.md': long(4000),
  })
  // What is not on the base is not counted.
  w.write('crates/pinax-kernel/src/mine.rs', long(3000))
  const { out, text } = tallied(w)
  const expected = [
    ...LOOP_LONG.map((f) => ({ ...f, merges: 0 })),
    { path: 'tests/tests/long.rs', lines: 1600, limit: 1500, merges: 0 },
    { path: 'tests/src/long.rs', lines: 1512, limit: 1500, merges: 1 },
    { path: '.claude/skills/pinax/test/long.test.mjs', lines: 1511, limit: 1500, merges: 1 },
    { path: 'xtask/src/long.rs', lines: 1011, limit: 1000, merges: 1 },
    { path: 'tools/archcheck/src/long.rs', lines: 1010, limit: 1000, merges: 1 },
    { path: 'scripts/long', lines: 1501, limit: 1500, merges: 1 },
    { path: 'crates/pinax-kernel/src/long.rs', lines: 1200, limit: 1000, merges: 2 },
    { path: 'web/src/wide.tsx', lines: 1002, limit: 1000, merges: 0 },
  ].sort((a, b) => b.lines - a.lines)
  assert.deepEqual(out.long_files?.asked, expected)
  assert.deepEqual(out.long_files.standing, [])
  const measure = measuresOf().list.find((m) => m.key === 'long_files')
  assert.equal(measuresOf().list.filter((m) => m.decision === measure.decision).length, 1, 'a decision of its own')
  const lines = text.split('\n')
  const at = lines.indexOf(`== ${measure.decision}`)
  assert.ok(at >= 0, `its heading: ${text}`)
  const next = lines.findIndex((l, i) => i > at && l.startsWith('== '))
  const listed = lines.slice(at + 1, next < 0 ? undefined : next)
  assert.equal(listed.length, expected.length, listed.join('\n'))
  expected.forEach((f, i) => assert.ok([f.path, `${f.lines} lines`, `${f.limit}`, `${f.merges} merge`].every((x) => listed[i].includes(x)), `${f.path}: ${listed[i]}`))
  // Nothing else warns of it.
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  assert.doesNotMatch(health.out + health.err, /long\.rs|wide\.tsx|long file/)
})

test('AC214g: a gate says nothing of a file over its limit', () => {
  const w = world('ac214g-gate', { at: 'tested' })
  const said = builtToGate(w, { 'crates/pinax-kernel/src/long.rs': long(1200) })
  assert.doesNotMatch(said, /long\.rs|long file|over its limit/)
})

test('AC214g: with no file over its limit the tally says so', () => {
  const w = world('ac214g-none', {
    config: (c) => {
      assert.ok(c.long_files?.limits?.length, 'the config declares the limits')
      for (const limit of c.long_files.limits) limit.lines = 100000
    },
  })
  const { out, text } = tallied(w)
  assert.deepEqual(out.long_files, { asked: [], standing: [] })
  lineOf(text, 'long files: none over')
})

// A request whose tool calls are those given, each a [name, input] pair; a tool's result follows each call.
const calling = (id, at, calls) => [
  request(id, at, usage(1000, 10, 10), calls.map(([name, input], i) => ({ type: 'tool_use', id: `${id}-t${i}`, name, input }))),
  ...calls.map((_, i) => toolResult(`${id}-t${i}`, at, 'x')),
]
const READ = ['Read', { file_path: 'crates/x.rs' }]

