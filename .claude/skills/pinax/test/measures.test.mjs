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

test('the effort trial reaches its verdict against every earlier build at the default effort, by findings of medium or higher (P17)', () => {
  const w = world('trial-verdict', { config: (c) => (c.models.builder.trial.builds = 2) })
  built(w, 'ST10', 1, { review: { findings: 3, severities: { high: 1, medium: 1, low: 1 } } })
  built(w, 'ST11', 2, { review: { findings: 2, severities: { medium: 2 } } })
  for (const [story, hour] of [['ST12', 3], ['ST13', 4]]) {
    built(w, story, hour, { size: 'S', lines: 100, review: { findings: 1, severities: { low: 1 } }, models: { builder: { model: 'opus', effort: 'medium', trial: true } } })
    const file = path.join(w.work, 'tmp/loop', story, 'report.json')
    const r = JSON.parse(fs.readFileSync(file, 'utf8'))
    r.usage.roles.builder.ran = [{ model: 'claude-opus-5-5', effort: 'medium', requests: 3 }]
    fs.writeFileSync(file, JSON.stringify(r))
  }
  const { out, text } = tallied(w)
  assert.equal(out.trial.verdict, 'held', JSON.stringify(out.trial))
  assert.deepEqual([out.trial.severe_per_build, out.trial.earlier, out.trial.earlier_builds], [0, 2, 2])
  assert.equal(out.trial.per_100_lines.trial, 1)
  assert.equal(out.measures.find((m) => m.key === 'trial').due, true, 'counted and judged: due for deletion')
  lineOf(text, 'keep medium builder effort')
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
  const early = text.split('\n').filter((l) => /too early/.test(l))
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
