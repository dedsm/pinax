// The build loop's offline tests of the model and the effort each role runs at (EP16's ST98): the builder's table by
// risk and size, the effort trial gone, and the reviewers at high. `scripts/dev test .claude/skills/pinax/test/models.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, RED, world, epicJson, reportOf, builtToGate, tallied, usage, reviewBy } from './harness.mjs'
import { answering, claudeCalls } from './harness-claude.mjs'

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

test("ac98a: the builder runs on Opus at its risk's and size's effort, which the brief and start say", () => {
  const w = world('models-table')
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

test('ac98d: the effort trial is gone: no story is briefed into it, the tally prints no measure of it, its entry leaves the config', () => {
  assert.equal(CONFIG.models.builder.trial, undefined, 'no effort trial in the config')
  assert.ok(!CONFIG.measures.list.some((m) => m.key === 'trial'), 'no measure of it')
  const w = world('models-no-effort-trial')
  storyAt(w, 'high', 'S')
  const said = started(w)
  assert.ok(!('trial' in said), JSON.stringify(said))
  assert.deepEqual(briefed(w).record.models.builder, { model: 'opus', effort: 'medium' })
  // A report written while it ran, briefed into it, is still read and counted.
  const at = '2026-12-15T01:00:00Z'
  const old = reportOf('ST60', { at, start: at, end: at })
  old.models = { builder: { model: 'opus', effort: 'medium', trial: true } }
  old.usage.roles.builder.ran = [{ model: 'claude-opus-5-5', effort: 'medium', requests: 3 }]
  w.report('ST60', old)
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
  assert.doesNotMatch(health.err, /effort trial/)
})

// The frontmatter of an agent.
const frontmatter = (rel) => {
  const m = read(rel).match(/^---\n([\s\S]*?)\n---\n/)
  assert.ok(m, `${rel} has frontmatter`)
  return m[1]
}
// What the loop asked of a run by an argument.
const asked = (argv, name) => argv[argv.indexOf(name) + 1]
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
  const run = (kind, answer = {}) => {
    answering(w.fake, kind, [{ output: { findings: [] }, ...answer }])
    const done = w.loop('review', 'run', kind)
    assert.equal(done.status, 0, done.out + done.err)
    return { out: done.out, argv: claudeCalls(w.fake).pop().argv, review: reviews(w).pop() }
  }
  const { out, argv, review } = run('tests')
  assert.deepEqual([asked(argv, '--model'), asked(argv, '--effort')], ['opus', 'high'], 'started at the effort its agent sets')
  assert.deepEqual(review.ran, [{ model: 'claude-opus-5-5', effort: 'high', requests: 1 }])
  assert.doesNotMatch(out, /off its effort/)
  // A reviewer that ran at another effort is recorded, and its record says so.
  const off = run('tests', { effort: 'medium' })
  assert.deepEqual(off.review.ran, [{ model: 'claude-opus-5-5', effort: 'medium', requests: 1 }])
  assert.match(off.out, /ran off its effort \(high\): claude-opus-5-5 at medium 1/)
})

test('ac98e: after the gate, every reviewer kind runs at high on its own model', () => {
  const agent = '.claude/agents/pinax-reader.md'
  const w = world('models-reviewer-kinds', { config: (c) => (c.models.reviewers.general = 'sonnet') })
  // The harness plants the checkout's agent in every world, as origin/main holds it.
  builtToGate(w)
  const models = { general: 'sonnet', docs: CONFIG.models.reviewers.docs, closing: CONFIG.models.reviewers.closing }
  for (const [kind, model] of Object.entries(models)) {
    assert.doesNotMatch(reviewBy(w, w.records, kind, kind), /off its effort/, kind)
    const { argv } = claudeCalls(w.fake).pop()
    assert.deepEqual([asked(argv, '--model'), asked(argv, '--effort')], [model, 'high'], kind)
    assert.deepEqual(reviews(w).find((v) => v.kind === kind).ran, [{ model: `claude-${model}-5-5`, effort: 'high', requests: 1 }])
  }
})

test("ac98f: AGENTS.md, the loop's README and the epics' index say how the builder's model and effort are set and that the reviewers run at high", () => {
  for (const rel of ['AGENTS.md', '.claude/skills/pinax/README.md', 'docs/design/epics/index.md']) {
    const text = flat(read(rel))
    assert.match(text, /builder's (?:model and )?effort[^.]*(?:declared )?risk and (?:its )?size/i, `${rel}: the builder's effort by risk and size`)
    assert.match(text, /reviewers? [^.]*at high effort/i, `${rel}: the reviewers at high`)
    assert.doesNotMatch(text, /effort trial's for an XS or S story|its effort trial;/, `${rel}: no effort trial`)
  }
})
