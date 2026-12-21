// The build loop's offline tests of its prices (ST96): every measure in dollars at today's rates, a report or a
// baseline priced at an earlier table read again at them. `scripts/dev test .claude/skills/pinax/test/prices.test.mjs`,
// and every file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP, world, request, usage, reportOf, landChange, tallied, changeOf, proposer, assessed, proposalsOf } from './harness.mjs'

const CONFIG = () => JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
const near = (a, b, why) => assert.ok(Number.isFinite(a) && Math.abs(a - b) <= 0.01, `${why}: ${a} against ${b}`)

// Dollars per million tokens: [input, output, cache read, 5-minute cache write, 1-hour cache write].
const RATES = {
  then: {
    'claude-opus-5-5': [5, 25, 0.5, 6.25, 10],
    'claude-sonnet-5-5': [3, 15, 0.3, 3.75, 6],
    'claude-haiku-5-5': [1, 5, 0.1, 1.25, 2],
    'claude-fable-5-2': [8, 40, 0.2, 10, 16],
  },
  today: {
    'claude-opus-5-5': [4, 20, 0.2, 5, 8],
    'claude-sonnet-5-5': [2, 10, 0.1, 2.5, 4],
    'claude-haiku-5-5': [0.1, 0.5, 0.01, 0.125, 0.2],
    'claude-fable-5-2': [8, 40, 0.2, 10, 16],
  },
}
// One build's work: the builder on Opus, its cache writes at the hour's rate; reviewers on Sonnet, Haiku and Fable, at
// five minutes'.
const WORK = {
  builder: { model: 'claude-opus-5-5', tokens: { input: 1000, output: 100000, cache_read: 10000000, cache_write: 200000 }, hour: true },
  'reviewer:general': { model: 'claude-sonnet-5-5', tokens: { input: 100, output: 10000, cache_read: 1000000, cache_write: 50000 }, hour: false },
  'reviewer:docs': { model: 'claude-haiku-5-5', tokens: { input: 100, output: 20000, cache_read: 2000000, cache_write: 80000 }, hour: false },
  'reviewer:spec': { model: 'claude-fable-5-2', tokens: { input: 100, output: 5000, cache_read: 500000, cache_write: 20000 }, hour: false },
}
const byKind = (when, { model, tokens, hour }) => {
  const [input, output, read, five, sixty] = RATES[when][model]
  return {
    input: (tokens.input * input) / 1e6,
    output: (tokens.output * output) / 1e6,
    cache_read: (tokens.cache_read * read) / 1e6,
    cache_write: (tokens.cache_write * (hour ? sixty : five)) / 1e6,
  }
}
const total = (kinds) => Object.values(kinds).reduce((a, b) => a + b, 0)
const dollarsAt = (when) => Object.values(WORK).reduce((n, w) => n + total(byKind(when, w)), 0)
// The work's carry: the builder's tool results written once to the hour's cache and read again 40 times.
const CARRY = { tokens: 50000, carried: 2000000 }
const carryAt = (when) => {
  const [, , read, , sixty] = RATES[when]['claude-opus-5-5']
  return (CARRY.tokens * sixty + CARRY.carried * read) / 1e6
}

// A build's report of WORK: as `report` writes it today (`reportOf`'s, at today's rates), or as it wrote it before this
// change, at the table of 2026-12-13, with its dollars by kind of token (from ST86) or without them (before it); its
// lines measured as given.
const reportAt = (story, when, { at, ranOn = null, size = 'M', kinds = true, lines = 20 } = {}) => {
  const r = reportOf(story, { size, at, start: at, end: at })
  r.size = { ...r.size, code: lines - 10, tests: 10 }
  const roles = Object.fromEntries(
    Object.entries(WORK).map(([role, w]) => {
      const k = byKind(when, w)
      return [role, { model: w.model, effort: 'high', tokens: w.tokens, dollars: Math.round(total(k) * 1e4) / 1e4, ...(kinds ? { by_kind: k } : {}), requests: 3, tools: {}, failures: 0 }]
    }),
  )
  const agents = Object.entries(WORK).map(([role, w], i) => ({ id: `agent-${i}`, label: role, role, model: w.model, tokens: w.tokens, dollars: roles[role].dollars, ...(kinds ? { by_kind: byKind(when, w) } : {}), start: at, end: at }))
  const dollars = Math.round(dollarsAt(when) * 100) / 100
  if (when === 'today') Object.assign(r.usage, { dollars, roles, agents })
  else {
    const { prices: _, ...before } = r.usage
    r.usage = { ...before, dollars, roles, agents }
  }
  const c = Math.round(carryAt(when) * 1e4) / 1e4
  r.carry = { ...CARRY, dollars: c, by_tool: { Read: { calls: 1, ...CARRY, dollars: c } }, by_step: { build: { calls: 1, ...CARRY, dollars: c } } }
  // The builder's steps (ST101): one step holding the builder's dollars by kind at the table it was priced at.
  const builder = byKind(when, WORK.builder)
  r.steps = { build: { requests: 3, dollars: Math.round(total(builder) * 1e4) / 1e4, by_kind: builder, context_mean: 1000, findings: 0 } }
  r.ran_on = ranOn
  r.review = { findings: 0, fixed: 0, rejected: 0, severities: {}, by_kind: { general: { findings: 0, severities: {} } } }
  r.ci = { red: 0 }
  return r
}

test("ac96a: the config's prices hold today's rates, with the day they were read and where", () => {
  const prices = CONFIG().prices
  assert.match(String(prices.read), /^\d{4}-\d{2}-\d{2}$/, `the day they were read: ${prices.read}`)
  assert.ok(prices.read > '2026-12-13', `read after the table of 2026-12-13: ${prices.read}`)
  assert.match(String(prices.from), /^https:\/\//, `where they were read: ${prices.from}`)
  const rates = ([input, output, cache_read, cache_write_5m, cache_write_1h]) => ({ input, output, cache_read, cache_write_5m, cache_write_1h })
  const at = (model) => Object.fromEntries(Object.entries(prices.models[model] || {}).filter(([k]) => k in rates([])))
  assert.deepEqual(at('claude-opus-5-5'), rates([4, 20, 0.2, 5, 8]))
  assert.deepEqual(at('claude-sonnet-5-5'), rates([2, 10, 0.1, 2.5, 4]))
  assert.deepEqual(at('claude-haiku-5-5'), rates([0.1, 0.5, 0.01, 0.125, 0.2]))
  assert.deepEqual(at('claude-fable-5-2'), rates([8, 40, 0.2, 10, 16]), "Fable 5.2's as it is")
})

test("ac96b: a run's report prices at today's rates: a million Opus 5.5 cached reads is $0.20 in it", () => {
  const w = world('prices-report')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript([request('m1', at(0), { ...usage(1000000, 0, 0), input_tokens: 0 })])
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(r.usage.roles.builder.tokens.cache_read, 1000000)
  near(r.usage.roles.builder.by_kind.cache_read, 0.2, 'the cached reads at $0.20 a million')
  near(r.usage.dollars, 0.2, "the run's dollars")
  // Read again as it was written: landed, the tally finds the same $0.20, not priced a second time.
  w.report('ST02', { ...r, story: 'ST02', status: 'landed' })
  const { out } = tallied(w)
  near(out.roles.find((x) => x.role === 'builder')?.dollars, 0.2, "the tally's reading of the report")
})

test('ac96c: the tally, health and the judge read a report written before this change at today\'s rates, the same dollars as a new report of the same tokens', () => {
  const then = dollarsAt('then')
  const today = dollarsAt('today')
  assert.ok(then > today * 1.5, `the tables differ: ${then} against ${today}`)
  const w = world('prices-before')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  // Five builds before a loop change, as earlier reports wrote them: their dollars by kind (ST86's) or without them,
  // their lines apart, so the tally fits dollars to lines (P48). The first compacted once.
  for (let i = 0; i < 5; i++) {
    const r = reportAt(`ST13${i}`, 'then', { at: `2026-12-13T1${i}:00:00Z`, ranOn: start, kinds: i % 2 === 0, lines: 20 + 10 * i })
    if (!i) r.compactions = [{ at: `2026-12-13T10:00:00Z`, step: 'build', trigger: 'auto', pre_tokens: 1, context_after: 1, requests_after: 1, cache_read_after: 1 }]
    w.report(`ST13${i}`, r)
  }
  // A change to the specs alone, as an earlier report wrote it.
  w.report('spec-0123456789ab', reportAt('spec-0123456789ab', 'then', { at: '2026-12-13T16:00:00Z' }))
  const { head } = landChange(w, 'ST07')
  // Five after it, as `report` writes them today: the same tokens, cache writes and lines.
  for (let i = 0; i < 5; i++) w.report(`ST14${i}`, reportAt(`ST14${i}`, 'today', { at: `2026-12-14T1${i}:00:00Z`, ranOn: head, lines: 20 + 10 * i }))

  const { out, text } = tallied(w)
  // Health: every build of the window at today's rates, the median a new report's.
  near(out.health.M.dollars, today, "health's dollars")
  near(out.health.M.per_predicted, 1, "health's dollars against what their lines predict")
  // The judge: the builds before the change and after it cost the same.
  const m = changeOf(out, 'ST07').sizes.M
  near(m.before.dollars, today, 'the builds before the change')
  near(m.after.dollars, today, 'the builds after it')
  near(m.before.per_predicted, 1, 'the builds before it against their lines')
  near(m.after.per_predicted, 1, 'the builds after it against their lines')
  assert.ok(!(m.regressions || []).includes('dollars'), `no regression in dollars: ${JSON.stringify(m)}`)
  // The tally: each role's dollars and their kinds, and the carry, over ten builds of the same work.
  const builder = out.roles.find((x) => x.role === 'builder')
  near(builder.dollars, 10 * total(byKind('today', WORK.builder)), "the builder's dollars")
  for (const [k, v] of Object.entries(byKind('today', WORK.builder))) near(builder.by_kind[k], 10 * v, `the builder's ${k}`)
  const reviewer = out.roles.find((x) => x.role === 'reviewer:general')
  near(reviewer.dollars, 10 * total(byKind('today', WORK['reviewer:general'])), "the reviewer's dollars")
  near(out.carry.dollars, 10 * carryAt('today'), 'the carry')
  assert.ok(out.steps?.by_size?.M, `the tally sums the steps: ${Object.keys(out)}`)
  near(out.steps.by_size.M.steps.build.dollars, 10 * total(byKind('today', WORK.builder)), "the builder's steps")
  for (const [k, v] of Object.entries(byKind('today', WORK.builder))) near(out.steps.by_size.M.steps.build.by_kind[k], 10 * v, `the steps' ${k}`)
  near(out.compacted.find((b) => b.story === 'ST130')?.dollars, today, 'a compacted build')
  const spec = out.spec_runs.find((x) => x.story === 'spec-0123456789ab')
  near(spec?.dollars, today, 'a change to the specs alone')
  near(spec.roles['reviewer:docs'], total(byKind('today', WORK['reviewer:docs'])), "its Haiku reviewer's dollars")
  near(spec.roles['reviewer:spec'], total(byKind('then', WORK['reviewer:spec'])), "its Fable reviewer's, unchanged")
  assert.ok(!text.includes(`$${then.toFixed(2)}`), `no dollars at the old table: ${text}`)
})

test("ac96d: each of health's fixed baselines names the prices it was measured at, and health reads it at today's rates", () => {
  // The config's: each names its table, and one measured at an earlier table holds its dollars by model and kind.
  const cfg = CONFIG()
  const tables = [cfg.prices.read, ...(cfg.prices.earlier || []).map((t) => t.read)].sort()
  for (const [key, b] of Object.entries(cfg.health.baseline)) {
    assert.match(String(b.prices), /^\d{4}-\d{2}-\d{2}$/, `${key}'s baseline names the prices it was measured at: ${JSON.stringify(b)}`)
    // The table its builds were priced at: the last one read by the day it was taken.
    assert.equal(b.prices, tables.filter((t) => t <= b.at).pop(), `${key}'s baseline, taken ${b.at}, names the table then in force`)
    if (b.prices === cfg.prices.read) continue
    const kinds = Object.entries(b.by_kind || {})
    assert.ok(kinds.length, `${key}'s baseline, at ${b.prices}, holds its dollars by model and kind: ${JSON.stringify(b)}`)
    for (const [model, k] of kinds) assert.ok(cfg.prices.models[model], `${key}'s ${model} is priced today`)
    near(kinds.reduce((n, [, k]) => n + total(k), 0), b.dollars, `${key}'s kinds sum to its dollars`)
  }

  // A baseline measured at the table of 2026-12-13, of builds that did WORK; three builds of it at today's rates.
  const split = Object.fromEntries(Object.values(WORK).map((x) => [x.model, byKind('then', x)]))
  const baseline = { dollars: Math.round(dollarsAt('then') * 100) / 100, minutes: 8, provisional: false, prices: '2026-12-13', by_kind: split, at: '2026-12-13', commit: '0123456789ab', builds: ['ST01', 'ST02'], from: 'two builds' }
  // And a provisional one, S, read beside its one build.
  const provisional = { ...baseline, provisional: true, builds: ['ST01'] }
  const w = world('prices-baseline', { config: (c) => Object.assign(c.health.baseline, { M: baseline, S: provisional }) })
  for (let i = 0; i < 3; i++) w.report(`ST15${i}`, reportAt(`ST15${i}`, 'today', { at: `2026-12-15T1${i}:00:00Z` }))
  w.report('ST160', reportAt('ST160', 'today', { at: '2026-12-16T10:00:00Z', size: 'S' }))
  const { out } = tallied(w)
  for (const key of ['M', 'S']) {
    const h = out.health[key]
    near(h.baseline.dollars, dollarsAt('today'), `${key}'s baseline at today's rates`)
    near(h.ratio.raw_dollars, 1, `a build of ${key} that cost what its baseline's builds cost is read as costing the same`)
  }
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  const { line, baselines } = JSON.parse(health.out)
  assert.ok(line.includes(`baseline $${dollarsAt('today').toFixed(2)}, +0%`), `health's line: ${line}`)
  for (const key of ['M', 'S']) near(baselines.find((b) => b.size === key)?.dollars, dollarsAt('today'), `health's baseline ${key}`)
})

test("ac96c: the judge reads a proposal's expected change in dollars, set at the earlier table, at today's rates beside what it measured", () => {
  const w = world('prices-expected')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  for (let i = 0; i < 5; i++) w.report(`ST13${i}`, reportAt(`ST13${i}`, 'then', { at: `2026-12-13T1${i}:00:00Z`, ranOn: start }))
  // One proposal recorded before this change, expecting $2 less a build at the table of 2026-12-13, and one recorded
  // today, expecting $1 less at today's.
  const before = { ...assessed('Trim the brief', ['.claude/skills/pinax/skills/retro/SKILL.md']), expectations: [{ size: 'M', measure: 'dollars', change: -2 }] }
  assert.equal(w.loop('retro', 'record', proposer(w, 'p1', [before])).status, 0)
  const file = path.join(w.work, 'docs/design/proposals.json')
  const list = JSON.parse(fs.readFileSync(file, 'utf8'))
  list.proposals = list.proposals.map(({ prices: _, ...p }) => p)
  fs.writeFileSync(file, JSON.stringify(list, null, 2))
  const today = { ...assessed('Trim the review', ['.claude/skills/pinax/skills/retro/SKILL.md']), expectations: [{ size: 'M', measure: 'dollars', change: -1 }] }
  assert.equal(w.loop('retro', 'record', proposer(w, 'p2', [today])).status, 0)
  for (const p of proposalsOf(w)) assert.equal(w.loop('retro', 'decide', p.id, '--accept', 'ST07').status, 0)
  const { head } = landChange(w, 'ST07')
  for (let i = 0; i < 5; i++) w.report(`ST14${i}`, reportAt(`ST14${i}`, 'today', { at: `2026-12-14T1${i}:00:00Z`, ranOn: head }))

  const { out } = tallied(w)
  const dollars = changeOf(out, 'ST07').sizes.M.expectations.find((e) => e.measure === 'dollars')
  near(dollars.expected, -2 * (dollarsAt('today') / dollarsAt('then')) - 1, 'the expected change at today\'s rates')
  near(dollars.measured, 0, 'what it measured: the same work, the same dollars')
})
