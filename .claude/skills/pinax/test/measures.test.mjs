// The build loop's offline tests of the tally's measures of builds (D-030, P17, P22, P40, P41, P46, P48, P56):
// `scripts/dev test .claude/skills/pinax/test/measures.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world, reportOf, landChange, tallied, lineOf } from './harness.mjs'

// A landed build's report, at an hour of a day, its declared size and risk, its dollars, minutes and measured lines,
// with whatever else it is given.
const built = (w, story, hour, { size = 'M', risk = 'medium', dollars = 10, minutes = 30, lines = null, ...more } = {}) => {
  const at = `2026-12-10T${String(hour).padStart(2, '0')}:00:00Z`
  const r = reportOf(story, { size, dollars, at, start: at, end: at })
  r.usage.minutes = minutes
  if (lines !== null) r.size.lines = lines
  r.forecast = { risk: { predicted: { level: risk, declared: risk, reason: 'as declared' } } }
  w.report(story, { ...r, ...more })
}

test('health keeps a baseline per size and declared risk, each window against its own, a provisional one never crossed (P40)', () => {
  const w = world('health-windows', { config: (c) => (c.health.baseline['S high'] = { dollars: 1, minutes: 1, provisional: true, from: 'a guess' }) })
  for (let i = 0; i < 5; i++) built(w, `ST1${i}`, i, { risk: 'high', dollars: 30 })
  for (let i = 0; i < 5; i++) built(w, `ST2${i}`, 5 + i, { risk: 'low', dollars: 10 })
  built(w, 'ST30', 11, { size: 'S', risk: 'high', dollars: 9 })
  const { out, text } = tallied(w)
  assert.deepEqual(Object.keys(out.health).sort(), ['M high', 'M low', 'S high'])
  assert.equal(out.health['M high'].baseline.dollars, 30, 'the M high window against its own first builds')
  assert.equal(out.health['M low'].baseline.dollars, 10)
  assert.equal(out.health['S high'].baseline.provisional, true)
  assert.deepEqual(out.crossed, [], `a window crosses only past its own baseline, a provisional one never: ${JSON.stringify(out.crossed)}`)
  lineOf(text, 'loop health', 'M high 5 runs', 'M low 5 runs')
  lineOf(text, 'baseline M high: $30.00')
})

test('dollars are read against what the measured lines predict: a window of larger stories on the line crosses nothing (P48)', () => {
  const w = world('health-fit')
  for (let i = 0; i < 5; i++) built(w, `ST1${i}`, i, { risk: 'low', lines: 500, dollars: 10 })
  for (let i = 0; i < 5; i++) built(w, `ST2${i}`, 5 + i, { risk: 'low', lines: 2000, dollars: 25 })
  const { out, text } = tallied(w)
  assert.deepEqual([out.fit.a, out.fit.b], [5, 0.01], 'the least-squares line: $5 + $1 per 100 lines')
  const h = out.health['M low']
  assert.ok(h.ratio.raw_dollars > 1.25, `the raw median crossed: ${JSON.stringify(h.ratio)}`)
  assert.equal(h.ratio.by_lines, true)
  assert.equal(Math.round(h.ratio.dollars * 100) / 100, 1, 'against its lines it held')
  assert.ok(!out.crossed.some((c) => c.measure === 'dollars'), JSON.stringify(out.crossed))
  lineOf(text, 'dollars against lines: $5', '$1 per 100 lines')
  lineOf(text, 'M low', 'against its lines +0%')
})

test("health counts a build's own minutes, its CI wait aside, from its report or from its events (P22)", () => {
  const w = world('health-build-minutes')
  built(w, 'ST10', 1, { minutes: 50, usage: { ...reportOf('ST10', { dollars: 10 }).usage, minutes: 50, build_minutes: 20 } })
  // A report from before: its CI wait read from its story's events, from push to the ci verdict.
  built(w, 'ST11', 2, { risk: 'low', minutes: 50 })
  const events = [
    { step: 'push', at: '2026-12-10T02:00:00Z', end: '2026-12-10T02:01:00Z', exit: 0 },
    { step: 'ci', at: '2026-12-10T02:05:00Z', end: '2026-12-10T02:06:00Z', exit: 0, ok: null, running: true },
    { step: 'ci', at: '2026-12-10T02:20:00Z', end: '2026-12-10T02:21:00Z', exit: 0, ok: true },
  ]
  fs.writeFileSync(path.join(w.work, 'tmp/loop/ST11/events.jsonl'), events.map((e) => JSON.stringify(e)).join('\n'))
  const report = JSON.parse(fs.readFileSync(path.join(w.work, 'tmp/loop/ST11/report.json'), 'utf8'))
  report.span = { start: '2026-12-10T01:30:00Z', end: '2026-12-10T02:30:00Z', nested: [] }
  fs.writeFileSync(path.join(w.work, 'tmp/loop/ST11/report.json'), JSON.stringify(report))
  const { out } = tallied(w)
  assert.equal(out.health['M medium'].minutes, 20, 'the report says its own')
  assert.equal(out.health['M low'].minutes, 30, 'the 20 minutes from push to the verdict left out of 50')
})

test('the runs of a change to the specs alone are listed apart, never in health (P46)', () => {
  const w = world('spec-runs')
  built(w, 'ST10', 1, { dollars: 10 })
  const spec = reportOf('spec-abc', { dollars: 4, at: '2026-12-10T02:00:00Z', start: '2026-12-10T01:50:00Z', end: '2026-12-10T02:00:00Z' })
  spec.usage.roles['reviewer:spec'] = { model: 'claude-opus-5-5', dollars: 1, tokens: {}, requests: 1, tools: {} }
  w.report('spec-abc', spec)
  const { out, text } = tallied(w)
  assert.equal(out.runs, 1, 'health counts the build alone')
  assert.deepEqual(out.spec_runs.map((r) => [r.story, r.dollars]), [['spec-abc', 4]])
  assert.deepEqual(out.spec_runs[0].roles, { builder: 4, 'reviewer:spec': 1 })
  lineOf(text, 'changes to the specs alone, apart from the builds: 1 runs, $4.00')
})

test('ac124d: the four reports of specs-only runs measured wrongly stay as written, and the tally leaves them out of what stories cost, naming each and why', () => {
  const w = world('ac124d-left-out')
  built(w, 'ST10', 1, { dollars: 10 })
  const wrong = { 'spec-88f3729d56bc': 178.2, 'spec-2dc9ff9ef9ee': 52.56, 'spec-8bda9925a775': 19.13, 'spec-109de865f7c4': 418.4 }
  for (const [story, dollars] of Object.entries({ ...wrong, 'spec-0123456789ab': 4 })) {
    w.report(story, reportOf(story, { dollars, at: '2026-12-10T02:00:00Z', start: '2026-12-10T01:50:00Z', end: '2026-12-10T02:00:00Z' }))
  }
  const bytes = () => Object.keys(wrong).map((story) => fs.readFileSync(path.join(w.work, 'tmp/loop', story, 'report.json'), 'utf8'))
  const before = bytes()
  const { out, text } = tallied(w)
  assert.deepEqual(out.spec_runs.map((r) => [r.story, r.dollars]), [['spec-0123456789ab', 4]], 'the other run alone is counted')
  lineOf(text, 'changes to the specs alone, apart from the builds: 1 runs, $4.00')
  assert.deepEqual(bytes(), before, 'the reports as they were written')
  assert.deepEqual(out.spec_runs_left_out.map((r) => r.story).sort(), Object.keys(wrong).sort())
  for (const r of out.spec_runs_left_out) {
    assert.ok(String(r.why).trim().length > 20, `${r.story} says why: ${r.why}`)
    lineOf(text, 'left out', r.story, r.why)
  }
  // The one read by the first edit of its paths, however old, has a cause of its own.
  const why = Object.fromEntries(out.spec_runs_left_out.map((r) => [r.story, r.why]))
  assert.notEqual(why['spec-109de865f7c4'], why['spec-88f3729d56bc'])
})

test("the tally lists the builds whose context was compacted, and what the builder's reads cost to carry (P41, D-030)", () => {
  const w = world('compacted')
  const compactions = [{ at: '2026-12-10T01:20:00Z', step: 'gate', trigger: 'auto', pre_tokens: 366000, context_after: 41000, requests_after: 12, cache_read_after: 500000, findings_after: 3 }]
  const carry = { tokens: 1000, carried: 50000, dollars: 0.05, by_tool: { Bash: { calls: 2, tokens: 1000, carried: 50000, dollars: 0.05 } }, by_step: { gate: { calls: 2, tokens: 1000, carried: 50000, dollars: 0.05 } } }
  built(w, 'ST10', 1, { compactions, carry })
  const { out, text } = tallied(w)
  assert.deepEqual(out.compacted.map((b) => b.story), ['ST10'])
  lineOf(text, 'compacted ST10', 'at gate', '366,000 tokens to 41,000', '3 findings recorded after')
  assert.equal(out.carry.builds, 1)
  lineOf(text, 'carry by tool: Bash $0.05')
  lineOf(text, 'carry by step: gate $0.05')
})

test('a build briefed into a declared model trial and run on its model is counted there, never kept apart; one off-model and in no trial is (D-030)', () => {
  const trial = { name: 'fable-builder', role: 'builder', model: 'fable', builds: 2 }
  const w = world('model-trial', { config: (c) => (c.models.trials = [trial]) })
  built(w, 'ST10', 1, { dollars: 10 })
  const fable = (story, hour, trials) => {
    built(w, story, hour, { dollars: 20, trials, models: { builder: { model: 'fable', effort: 'high', ...(trials.length ? { model_trial: 'fable-builder' } : {}) } } })
    const file = path.join(w.work, 'tmp/loop', story, 'report.json')
    const r = JSON.parse(fs.readFileSync(file, 'utf8'))
    r.usage.roles.builder.model = 'claude-fable-5-2'
    r.usage.roles.builder.ran = [{ model: 'claude-fable-5-2', effort: 'high', requests: 3 }]
    fs.writeFileSync(file, JSON.stringify(r))
  }
  fable('ST11', 2, ['fable-builder'])
  fable('ST12', 3, [])
  const { out, text } = tallied(w)
  assert.deepEqual(out.model_trials[0].builds.map((b) => b.story), ['ST11'])
  assert.deepEqual(out.apart.map((a) => a.story), ['ST12'], 'off-model and in no trial: apart')
  assert.equal(out.runs, 1, 'neither counts in health')
  lineOf(text, 'model trial fable-builder (builder on fable): 1 of 2 builds', 'ST11 (M medium) $20.00')
})

test("a story's fix of its own red CI head is no defect; its fix of another story's landed code is (P56)", () => {
  const w = world('defects-own')
  landChange(w, 'ST20', 'crates/pinax-kernel/src/a.rs', { fixes: 'ST20' })
  landChange(w, 'ST21', 'crates/pinax-kernel/src/b.rs', { fixes: 'ST19' })
  const { out } = tallied(w)
  assert.deepEqual(out.defects.map((d) => [d.story, d.fixes]), [['ST21', 'ST19']])
})

test('the judge writes one line per window of builds, the changes sharing it named once (A4)', () => {
  const w = world('judge-one-line')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  built(w, 'ST10', 1, { ran_on: start })
  const one = landChange(w, 'ST07').head
  const two = landChange(w, 'ST08', '.claude/skills/pinax/skills/review/SKILL.md').head
  for (let i = 0; i < 3; i++) built(w, `ST3${i}`, 20 + i, { ran_on: two })
  const { out, text } = tallied(w)
  assert.ok(out.changes.some((c) => c.commit === one) && out.changes.some((c) => c.commit === two))
  const early = text.split('\n').filter((l) => /too early/.test(l) && !l.startsWith('loop health'))
  assert.equal(early.length, 1, `one line for the window both share: ${early.join('\n')}`)
  assert.match(early[0], /^M medium: 3 builds on loop changes [0-9a-f]{12} \(ST07\), [0-9a-f]{12} \(ST08\), 1 before: too early/)
})

test("a step's output piped whole, however long: the loop exits once stdout has drained (A5)", () => {
  const w = world('pipe-drain')
  const paths = Array.from({ length: 4000 }, (_, i) => `.claude/skills/pinax/loop/a-file-of-the-loop-${i}.mjs`)
  const got = w.loop('retro', 'facts', ...paths, '--json')
  assert.equal(got.status, 0, got.err)
  assert.ok(got.out.length > 200000, `a long output: ${got.out.length}`)
  assert.equal(JSON.parse(got.out).facts.length, 4000, 'all of it, parsed')
})

// A build's steps as its report records them (AC101a): the requests, the dollars by kind of token, the mean context and
// the findings answered, each step's.
const stepOf = (requests, dollars, context_mean, findings, by_kind = { input: 0, output: dollars * 0.1, cache_read: dollars * 0.6, cache_write: dollars * 0.3 }) => ({ requests, dollars, by_kind, context_mean, findings })

test("ac101b: the tally sums the builder's steps over the counted builds by size, under a measure whose entry names the decision it serves", () => {
  const w = world('steps-sum')
  built(w, 'ST10', 1, { size: 'S', steps: { brief: stepOf(10, 0.5, 50000, 0), gate: stepOf(10, 1.5, 100000, 2) } })
  built(w, 'ST11', 2, { size: 'S', steps: { gate: stepOf(20, 2.5, 200000, 1) } })
  built(w, 'ST12', 3, { size: 'M', steps: { gate: stepOf(5, 1, 80000, 4) } })
  // A run that stopped and a change to the specs alone, each with steps: neither is a counted build.
  built(w, 'ST13', 4, { size: 'S', status: 'stopped', steps: { gate: stepOf(100, 50, 100000, 9) } })
  w.report('spec-abc', { ...reportOf('spec-abc', { dollars: 4, at: '2026-12-10T05:00:00Z', start: '2026-12-10T04:50:00Z', end: '2026-12-10T05:00:00Z' }), steps: { gate: stepOf(100, 50, 100000, 9) } })
  const { out, text } = tallied(w)
  assert.ok(out.steps?.by_size, `the tally sums the steps: ${Object.keys(out)}`)
  const s = out.steps.by_size.S
  assert.equal(s.builds, 2)
  assert.deepEqual(out.steps.not_measured, [], 'a stopped run or a change to the specs is neither summed nor named')
  assert.deepEqual([s.steps.gate.requests, s.steps.gate.dollars, s.steps.gate.findings], [30, 4, 3])
  assert.equal(Math.round(s.steps.gate.context_mean), 166667, 'the mean over every request, not over builds')
  assert.deepEqual([s.steps.brief.requests, s.steps.brief.findings], [10, 0])
  const kinds = s.steps.gate.by_kind
  assert.deepEqual(['input', 'output', 'cache_read', 'cache_write'].map((k) => Math.round(kinds[k] * 100) / 100), [0, 0.4, 2.4, 1.2])
  assert.deepEqual([out.steps.by_size.M.builds, out.steps.by_size.M.steps.gate.requests], [1, 5], 'each size apart')
  lineOf(text, 'steps S', '2 builds', 'gate 30 requests', '$4.00', 'mean context 166,667', '3 findings')
  lineOf(text, 'steps M', '1 build', 'gate 5 requests')
  // The measure's entry in the config names the decision it serves, and the tally prints the measure under it.
  const entry = out.measures.find((m) => m.key === 'steps')
  assert.ok(entry, `the config declares the steps measure: ${JSON.stringify(out.measures.map((m) => m.key))}`)
  assert.match(entry.decision, /who fixes findings.*at what context/)
  assert.match(entry.decision, /when to compact/)
  assert.ok(!out.undeclared.includes('steps'), 'declared')
  const lines = text.split('\n')
  const heading = lines.findIndex((l) => l === `== ${entry.decision}`)
  const under = heading < 0 ? [] : lines.slice(heading + 1)
  const own = under.slice(0, Math.max(0, under.findIndex((l) => l.startsWith('== '))) || under.length)
  assert.ok(own.some((l) => l.startsWith('steps S')), `printed under its decision: ${text}`)
})

test("ac101c: a report written before the steps were recorded is read, its steps shown as not measured", () => {
  const w = world('steps-before')
  built(w, 'ST10', 1, { size: 'S', steps: { gate: stepOf(10, 1, 100000, 1) } })
  built(w, 'ST11', 2, { size: 'S' })
  const { out, text } = tallied(w)
  assert.ok(out.steps?.by_size, `the tally sums the steps: ${Object.keys(out)}`)
  assert.deepEqual(out.steps.not_measured, ['ST11'])
  assert.equal(out.steps.by_size.S.builds, 1, 'the measured build alone is summed')
  assert.equal(out.steps.by_size.S.steps.gate.requests, 10)
  lineOf(text, 'steps', 'not measured', 'ST11')
  // With no build measured, the tally says so rather than printing zeros.
  const none = world('steps-none')
  built(none, 'ST10', 1, { size: 'S' })
  const bare = tallied(none)
  assert.ok(bare.out.steps?.by_size, 'the tally sums the steps')
  assert.deepEqual(bare.out.steps.by_size, {})
  assert.deepEqual(bare.out.steps.not_measured, ['ST10'])
  lineOf(bare.text, 'steps', 'not measured', 'ST10')
})
