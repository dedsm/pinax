// The build loop's offline tests of the model and the effort each role runs at (EP16's ST98): the builder's table by
// risk and size, a declared model trial filtered by risk with its verdict, the effort trial gone, and the reviewers at
// high. `scripts/dev test .claude/skills/pinax/test/models.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, RED, world, epicJson, build, builtToGate, tallied, lineOf, landChange, atBase, briefOf, usage } from './harness.mjs'

const CONFIG = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
const flat = (s) => s.replace(/\s+/g, ' ')

// The reader's answer for the world's story at a risk and a size.
const storyAt = (w, risk, size) => {
  const said = epicJson()
  w.answers({ 'epic.json': { ...said, story: { ...said.story, risk, risk_reason: `${risk}: as declared`, size, size_reason: `${size}: as declared` } } })
}
const started = (w) => {
  const done = w.loop('start', 'EP1', 'ST01', '--json')
  assert.equal(done.status, 0, done.out + done.err)
  return JSON.parse(done.out)
}
const briefed = (w) => {
  fs.rmSync(path.join(w.records, 'brief.json'), { force: true })
  const done = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(done.status, 0, done.out + done.err)
  return { record: JSON.parse(done.out), text: done.err }
}

test("ac98a: outside a model trial the builder runs on Opus at its risk's and size's effort, which the brief and start say", () => {
  const w = world('models-table', { config: (c) => (c.models.trials = []) })
  const table = [
    ['low', 'XS', 'medium'],
    ['low', 'M', 'medium'],
    ['medium', 'S', 'medium'],
    ['medium', 'M', 'medium'],
    ['high', 'XS', 'medium'],
    ['high', 'S', 'medium'],
    ['high', 'M', 'high'],
  ]
  for (const [risk, size, effort] of table) {
    storyAt(w, risk, size)
    const said = started(w)
    assert.deepEqual(said.argv, ['claude', '--model', 'opus', '--effort', effort, '/pinax:feat EP1 ST01'], `${size} at ${risk} risk`)
    const { record, text } = briefed(w)
    assert.deepEqual(record.models.builder, { model: 'opus', effort }, `${size} at ${risk} risk: ${JSON.stringify(record.models.builder)}`)
    assert.match(text, new RegExp(`^builder: opus at effort ${effort}; reviewers:`, 'm'), `${size} at ${risk} risk`)
  }
})

// P57's trial, as the config declares it.
const P57 = () => (CONFIG.models.trials || []).find((t) => t.role === 'builder')

test("ac98b: the config declares P57's trial: the builder on Sonnet for five builds of low or medium risk, at Opus's efforts before this change, every reviewer on its model", () => {
  const t = P57()
  assert.ok(t, `a declared builder trial: ${JSON.stringify(CONFIG.models.trials)}`)
  assert.equal(t.model, 'sonnet')
  assert.equal(t.builds, 5)
  assert.deepEqual(t.risks, ['low', 'medium'])
  assert.deepEqual(t.effort, { low: 'medium', medium: 'high' })
  assert.equal(t.sizes, undefined, 'every size')
  assert.ok(t.name && t.from, `named, with where it came from: ${JSON.stringify(t)}`)
  assert.deepEqual(CONFIG.models.trials.filter((x) => x !== t), [], 'no reviewer in a trial')
})

test('ac98b: a low or medium story goes to the declared trial at its effort for that risk; a high one never does; once counted, medium goes to Opus at medium', () => {
  assert.ok(P57(), 'the config declares a builder trial')
  const w = world('models-p57')
  const name = P57().name
  storyAt(w, 'low', 'S')
  assert.deepEqual(started(w).argv, ['claude', '--model', 'sonnet', '--effort', 'medium', '/pinax:feat EP1 ST01'])
  storyAt(w, 'medium', 'M')
  assert.deepEqual(started(w).argv, ['claude', '--model', 'sonnet', '--effort', 'high', '/pinax:feat EP1 ST01'])
  const { record, text } = briefed(w)
  assert.deepEqual(record.models.builder, { model: 'sonnet', effort: 'high', model_trial: name })
  assert.deepEqual(record.models.trials, [name])
  assert.match(text, new RegExp(`^builder: sonnet at effort high \\(the model trial ${name}\\)`, 'm'))
  storyAt(w, 'high', 'S')
  assert.deepEqual(started(w).argv, ['claude', '--model', 'opus', '--effort', 'medium', '/pinax:feat EP1 ST01'], 'high risk: not the trial')
  assert.deepEqual(briefed(w).record.models.trials, [])

  // Four builds landed on Sonnet and one stopped: the trial has counted four of its five.
  for (let i = 0; i < 4; i++) landedOn(w, `ST1${i}`, `2026-12-21T0${i}:00:00Z`, { model: 'sonnet', effort: 'high', trial: name })
  landedOn(w, 'ST15', '2026-12-21T05:00:00Z', { model: 'sonnet', effort: 'high', trial: name, status: 'stopped' })
  storyAt(w, 'medium', 'M')
  assert.equal(started(w).model, 'sonnet', 'a stopped run is not counted')
  // Five builds counted on Sonnet: a medium story is the table's again.
  landedOn(w, 'ST14', '2026-12-21T04:00:00Z', { model: 'sonnet', effort: 'high', trial: name })
  assert.deepEqual(started(w).argv, ['claude', '--model', 'opus', '--effort', 'medium', '/pinax:feat EP1 ST01'], 'the trial has its builds')
})

test('ac98b: a trial that names its risks takes no story of another risk, even one it names', () => {
  const trial = { name: 'fable-low', role: 'builder', model: 'fable', risks: ['low'], effort: { low: 'xhigh' }, stories: ['ST01'] }
  const w = world('models-risks', { config: (c) => (c.models.trials = [trial]) })
  storyAt(w, 'low', 'S')
  assert.deepEqual(started(w).argv, ['claude', '--model', 'fable', '--effort', 'xhigh', '/pinax:feat EP1 ST01'])
  storyAt(w, 'medium', 'S')
  assert.deepEqual(started(w).argv, ['claude', '--model', 'opus', '--effort', 'medium', '/pinax:feat EP1 ST01'])
  const { record } = briefed(w)
  assert.equal(record.models.builder.model_trial, undefined)
  assert.deepEqual(record.models.trials, [])
})

// A landed build as its report has it: its window, its builder as the brief set it and as it ran (every request on that
// model at that effort), its trial when the brief put it in one, and its quality.
function landedOn(w, story, at, { model = 'opus', effort = 'high', trial = null, effortTrial = false, size = 'M', risk = 'medium', dollars = 12, minutes = 60, severities = {}, ciRed = 0, status = 'landed', byKind = null } = {}) {
  build(w, story, at, null, { size, risk, dollars, minutes, severities, ciRed, byKind })
  const file = path.join(w.work, 'tmp', 'loop', story, 'report.json')
  const r = JSON.parse(fs.readFileSync(file, 'utf8'))
  r.status = status
  r.models = { builder: { model, effort, ...(trial ? { model_trial: trial } : {}), ...(effortTrial ? { trial: true } : {}) } }
  if (trial) r.trials = [trial]
  r.usage.roles.builder.model = `claude-${model}-5-5`
  r.usage.roles.builder.ran = [{ model: `claude-${model}-5-5`, effort, requests: 3 }]
  w.report(story, r)
}

test("ac98c: the tally gives the trial's verdict by the judge's quality signals against Opus's builds of the same windows at the trial's effort, its dollars and minutes beside theirs", () => {
  const name = 'sonnet-builder'
  const trial = { name, role: 'builder', model: 'sonnet', risks: ['low', 'medium'], effort: { low: 'medium', medium: 'high' }, builds: 3 }
  const w = world('models-verdict', { config: (c) => (c.models.trials = [trial]) })
  // Opus's builds: two of the trial's windows at the trial's effort for their risk; the rest at another effort, in the
  // effort trial, of another risk or of another size. Their findings, red runs and defects are theirs, never the trial's.
  landedOn(w, 'ST01', '2026-12-20T01:00:00Z', { size: 'M', risk: 'medium', effort: 'high', dollars: 12, minutes: 60, severities: { high: 1 } })
  landedOn(w, 'ST02', '2026-12-20T02:00:00Z', { size: 'S', risk: 'low', effort: 'medium', dollars: 8, minutes: 30 })
  landedOn(w, 'ST03', '2026-12-20T03:00:00Z', { size: 'M', risk: 'medium', effort: 'medium', dollars: 50 })
  landedOn(w, 'ST04', '2026-12-20T04:00:00Z', { size: 'S', risk: 'low', effort: 'medium', effortTrial: true, dollars: 50 })
  landedOn(w, 'ST05', '2026-12-20T05:00:00Z', { size: 'M', risk: 'high', effort: 'high', dollars: 50, severities: { critical: 1 }, ciRed: 1 })
  landChange(w, 'ST21', 'crates/pinax-kernel/src/a.rs', { fixes: 'ST05' })
  landedOn(w, 'ST06', '2026-12-20T06:00:00Z', { size: 'XS', risk: 'low', effort: 'medium', dollars: 50 })
  // The trial's builds on Sonnet, clean but for a medium and a low finding.
  landedOn(w, 'ST11', '2026-12-21T01:00:00Z', { model: 'sonnet', trial: name, size: 'M', risk: 'medium', effort: 'high', dollars: 6, minutes: 40, severities: { medium: 1, low: 1 } })
  landedOn(w, 'ST12', '2026-12-21T02:00:00Z', { model: 'sonnet', trial: name, size: 'S', risk: 'low', effort: 'medium', dollars: 4, minutes: 20 })
  const of = () => tallied(w).out.model_trials.find((m) => m.name === name)
  let m = of()
  assert.deepEqual(m.builds.map((b) => b.story), ['ST11', 'ST12'])
  assert.equal(m.verdict, 'running', JSON.stringify(m))
  assert.deepEqual(m.against.stories, ['ST01', 'ST02'], 'the counted builds of its windows on Opus at its effort for their risk')
  assert.deepEqual([m.dollars, m.against.dollars], [5, 10])
  assert.deepEqual([m.minutes, m.against.minutes], [30, 45])
  // Still running and clean: a medium story goes to it.
  storyAt(w, 'medium', 'M')
  assert.equal(started(w).model, 'sonnet')

  landedOn(w, 'ST13', '2026-12-21T03:00:00Z', { model: 'sonnet', trial: name, size: 'M', risk: 'medium', effort: 'high', dollars: 6, minutes: 40 })
  m = of()
  assert.equal(m.verdict, 'held', JSON.stringify(m))
  assert.deepEqual(m.regressions, [])
  const line = lineOf(tallied(w).text, `model trial ${name}`, '3 of 3 builds')
  assert.ok(line.includes('held') && line.includes('$6.00 and 40 min a build against $10.00 and 45 min'), line)

  // Another reviewer's high finding is not the judge's: the general reviewer's alone counts, as the judge counts it.
  landedOn(w, 'ST13', '2026-12-21T03:00:00Z', { model: 'sonnet', trial: name, effort: 'high', dollars: 6, minutes: 40, severities: { high: 1 }, byKind: { general: { findings: 0, severities: {} }, security: { findings: 1, severities: { high: 1 } } } })
  assert.equal(of().verdict, 'held', 'a security reviewer\'s high finding')
  // A critical or high finding, a red run on the pushed head, a later defect: each ends it as a regression.
  landedOn(w, 'ST13', '2026-12-21T03:00:00Z', { model: 'sonnet', trial: name, effort: 'high', severities: { high: 1 } })
  m = of()
  assert.equal(m.verdict, 'regressed', JSON.stringify(m))
  assert.deepEqual(m.regressions, [{ signal: 'severe', stories: ['ST13'] }])
  lineOf(tallied(w).text, `model trial ${name}`, 'regressed')
  landedOn(w, 'ST13', '2026-12-21T03:00:00Z', { model: 'sonnet', trial: name, effort: 'high', severities: { critical: 1 } })
  assert.deepEqual(of().regressions, [{ signal: 'severe', stories: ['ST13'] }])
  landedOn(w, 'ST13', '2026-12-21T03:00:00Z', { model: 'sonnet', trial: name, effort: 'high', ciRed: 1 })
  assert.deepEqual(of().regressions, [{ signal: 'ci_red', stories: ['ST13'] }])
  landedOn(w, 'ST13', '2026-12-21T03:00:00Z', { model: 'sonnet', trial: name, effort: 'high' })
  landChange(w, 'ST20', 'crates/pinax-new/src/lib.rs', { fixes: 'ST12' })
  m = of()
  assert.equal(m.verdict, 'regressed')
  assert.deepEqual(m.regressions, [{ signal: 'defects', stories: ['ST12'] }])

  // Ended before it counted its builds: no story goes to it.
  fs.rmSync(path.join(w.work, 'tmp', 'loop', 'ST13'), { recursive: true })
  assert.equal(of().verdict, 'regressed')
  storyAt(w, 'medium', 'M')
  assert.deepEqual(started(w).argv, ['claude', '--model', 'opus', '--effort', 'medium', '/pinax:feat EP1 ST01'], 'a regressed trial takes no story')
})

test('ac98d: the effort trial is gone: no story is briefed into it, the tally prints no measure of it, its entry leaves the config', () => {
  assert.equal(CONFIG.models.builder.trial, undefined, 'no effort trial in the config')
  assert.ok(!CONFIG.measures.list.some((m) => m.key === 'trial'), 'no measure of it')
  const w = world('models-no-effort-trial', { config: (c) => (c.models.trials = []) })
  storyAt(w, 'high', 'S')
  const said = started(w)
  assert.ok(!('trial' in said), JSON.stringify(said))
  assert.deepEqual(briefed(w).record.models.builder, { model: 'opus', effort: 'medium' })
  // A report written while it ran, briefed into it, is still read and counted.
  landedOn(w, 'ST60', '2026-12-15T01:00:00Z', { size: 'S', risk: 'low', effort: 'medium', effortTrial: true })
  const { out, text } = tallied(w)
  assert.equal(out.trial, undefined)
  assert.ok(!out.measures.some((m) => m.key === 'trial'))
  assert.doesNotMatch(text, /effort trial|trial of medium effort/)
  assert.deepEqual(out.passed_over, [])
  assert.equal(out.landed, 1)
  assert.equal(out.runs, 1, 'counted with the builds on the configured model')
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  assert.equal(JSON.parse(health.out).trial, undefined)
  assert.doesNotMatch(w.loop('health').out, /effort trial/)
})

// The frontmatter of an agent.
const frontmatter = (rel) => {
  const m = read(rel).match(/^---\n([\s\S]*?)\n---\n/)
  assert.ok(m, `${rel} has frontmatter`)
  return m[1]
}
// A reviewer's transcript, its requests at the effort given.
const reviewerAt = (w, id, briefFile, effort, model = 'claude-opus-5-5') => {
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
  fs.mkdirSync(folder, { recursive: true })
  const at = new Date().toISOString()
  const text = `Checked.\n\`\`\`json\n${JSON.stringify({ findings: [] })}\n\`\`\``
  const lines = [
    { type: 'user', timestamp: at, message: { role: 'user', content: `Read ${briefFile} and do what it says.` } },
    { type: 'assistant', timestamp: at, effort, message: { id: `m-${id}-1`, model, content: [{ type: 'text', text: 'Reading.' }], usage: usage(100, 10, 10) } },
    { type: 'assistant', timestamp: at, effort, message: { id: `m-${id}-2`, model, content: [{ type: 'text', text }], usage: usage(100, 10, 10) } },
  ]
  fs.writeFileSync(path.join(folder, `agent-${id}.jsonl`), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
  fs.writeFileSync(path.join(folder, `agent-${id}.meta.json`), JSON.stringify({ agentType: 'pinax-reader' }))
}
const reviews = (w) =>
  fs
    .readdirSync(w.records)
    .filter((n) => /^review-[0-9a-f]+\.json$/.test(n))
    .flatMap((n) => JSON.parse(fs.readFileSync(path.join(w.records, n), 'utf8')).reviews)

test("ac98e: every reviewer the loop starts runs as pinax-reader at high effort, whatever the session's, and a review's record shows its requests by model and effort", () => {
  const agent = '.claude/agents/pinax-reader.md'
  assert.match(frontmatter(agent), /^effort: high$/m, 'the agent every reviewer runs as sets its effort')
  assert.doesNotMatch(frontmatter(agent), /^model:/m, 'its model is the one each brief names')
  const w = world('models-reviewer-effort')
  // The harness plants the checkout's agent in every world, as origin/main holds it.
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  const made = w.loop('review', 'brief', 'tests')
  assert.equal(made.status, 0, made.out + made.err)
  assert.match(made.out, /pinax-reader on opus at effort high/, 'the brief says the effort its agent sets')
  reviewerAt(w, 't1', briefOf(w.records, 'tests'), 'high')
  const recorded = w.loop('review', 'record', 'tests', 't1')
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
  assert.deepEqual(reviews(w).find((v) => v.agent === 't1').ran, [{ model: 'claude-opus-5-5', effort: 'high', requests: 2 }])
  assert.doesNotMatch(recorded.out, /off its effort/)
  // A reviewer that ran at another effort is recorded, and its record says so.
  reviewerAt(w, 't2', briefOf(w.records, 'tests'), 'medium')
  const off = w.loop('review', 'record', 'tests', 't2')
  assert.equal(off.status, 0, off.out + off.err)
  assert.deepEqual(reviews(w).find((v) => v.agent === 't2').ran, [{ model: 'claude-opus-5-5', effort: 'medium', requests: 2 }])
  assert.match(off.out, /ran off its effort \(high\): claude-opus-5-5 at medium 2/)
})

test('ac98e: after the gate, every reviewer kind is briefed at high on its own model, a Sonnet reviewer recorded at high too', () => {
  const agent = '.claude/agents/pinax-reader.md'
  const w = world('models-reviewer-kinds', { config: (c) => (c.models.reviewers.general = 'sonnet') })
  // The harness plants the checkout's agent in every world, as origin/main holds it.
  builtToGate(w)
  const models = { general: 'sonnet', docs: CONFIG.models.reviewers.docs, audit: CONFIG.models.reviewers.audit }
  for (const [kind, model] of Object.entries(models)) {
    const made = w.loop('review', 'brief', kind)
    assert.equal(made.status, 0, made.out + made.err)
    assert.match(made.out, new RegExp(`pinax-reader on ${model} at effort high`), `${kind}: ${made.out}`)
  }
  reviewerAt(w, 'd1', briefOf(w.records, 'docs'), 'high', 'claude-sonnet-5-5')
  const recorded = w.loop('review', 'record', 'docs', 'd1')
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
  assert.deepEqual(reviews(w).find((v) => v.agent === 'd1').ran, [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 2 }])
  assert.doesNotMatch(recorded.out, /off its effort/)
})

test("ac98f: AGENTS.md, the loop's README and the epics' index say how the builder's model and effort are set, that a trial can name its risks, and that the reviewers run at high", () => {
  for (const rel of ['AGENTS.md', '.claude/skills/pinax/README.md', 'docs/design/epics/index.md']) {
    const text = flat(read(rel))
    assert.match(text, /builder's (?:model and )?effort[^.]*(?:declared )?risk and (?:its )?size/i, `${rel}: the builder's effort by risk and size`)
    assert.match(text, /reviewers? [^.]*at high effort/i, `${rel}: the reviewers at high`)
    assert.doesNotMatch(text, /effort trial's for an XS or S story|its effort trial;/, `${rel}: no effort trial`)
  }
  for (const rel of ['AGENTS.md', '.claude/skills/pinax/README.md', 'docs/design/epics/index.md']) {
    assert.match(flat(read(rel)), /model trial[^.]*names? (?:the |its )?risks/i, `${rel}: a declared trial can name its risks`)
  }
})
