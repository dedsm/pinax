// The build loop's offline tests of a loop that declares no trial of models (D-087): every story on the configured
// builder, every reviewer on its configured model, and what the past trials left in the records still read.
// `scripts/dev test .claude/skills/pinax/test/no-trial.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP, declaring, lineOf, reportOf, retroBrief, reviewBy, tallied, world } from './harness.mjs'
import { claudeCalls } from './harness-claude.mjs'
import { BRANCH } from './harness-records.mjs'

const CONFIG = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
// A trial of the builder and one of the general reviewer, as the settings once declared them, each naming the story.
const TRIALS = [
  { name: 'sonnet-builder', role: 'builder', model: 'sonnet', effort: 'high', stories: ['ST01'] },
  { name: 'fable-general', role: 'reviewer:general', model: 'fable', stories: ['ST01'] },
]
const json = (w, ...args) => {
  const done = w.loop(...args, '--json')
  assert.equal(done.status, 0, done.out + done.err)
  return { out: JSON.parse(done.out), said: done.out + done.err }
}

test('AC215b: the settings declare no trial of models', () => {
  // What makes a release names its own trial, which is of no model.
  const { release, ...loop } = CONFIG
  assert.ok(release)
  assert.doesNotMatch(JSON.stringify(loop), /trial/i)
})

test('AC215b: a story whose earlier brief put it in a trial is started and briefed on the configured builder, its reviewers on theirs, and nothing printed or kept speaks of one', () => {
  const w = world('ac215b-briefed', { at: 'gated', story: declaring('medium: it changes the loop', 'M: two behaviours'), config: (c) => (c.models.trials = TRIALS) })
  const file = path.join(w.records, 'brief.json')
  const before = JSON.parse(fs.readFileSync(file, 'utf8'))
  fs.writeFileSync(file, JSON.stringify({ ...before, models: { ...before.models, builder: { model: 'sonnet', effort: 'high', model_trial: 'sonnet-builder' }, trials: ['sonnet-builder', 'fable-general'] } }))
  // Reported as it stands, before anything briefs it again: the report keeps none of what the old brief said of one.
  // Read without the world's own path, which holds this file's name.
  const kept = (name) => fs.readFileSync(path.join(w.records, name), 'utf8').replaceAll(w.work, '')
  json(w, 'report', '--status', 'stopped')
  assert.doesNotMatch(kept('report.json'), /trial/i)
  const start = json(w, 'start', 'EP1', 'ST01')
  assert.deepEqual(start.out.argv.slice(0, 5), ['claude', '--model', CONFIG.models.builder.model, '--effort', CONFIG.models.builder.effort.medium])
  const brief = json(w, 'brief', 'EP1', 'ST01')
  assert.deepEqual(brief.out.models.builder, { model: CONFIG.models.builder.model, effort: CONFIG.models.builder.effort.medium })
  for (const r of brief.out.models.reviewers) assert.equal(r.model, CONFIG.models.reviewers[r.kind], r.kind)
  reviewBy(w, w.records, 'general', 'g1')
  const [call] = claudeCalls(w.fake).filter((c) => c.kind === 'general')
  assert.equal(call.argv[call.argv.indexOf('--model') + 1], CONFIG.models.reviewers.general)
  const report = json(w, 'report', '--status', 'stopped')
  for (const [name, { said }] of Object.entries({ start, brief, report, tally: json(w, 'tally'), health: json(w, 'health') })) assert.doesNotMatch(said, /trial/i, name)
  const briefed = fs.readdirSync(w.records).filter((n) => /^review-brief-general-/.test(n))
  assert.ok(briefed.length)
  for (const name of ['brief.json', 'report.json', ...briefed]) assert.doesNotMatch(kept(name), /trial/i, name)
})

test('AC215b: a past report of a trial is read: one that ran on another model is listed apart with what it ran on, one on the configured model counts in its baseline and in health', () => {
  const w = world('ac215b-past', { config: (c) => (c.health.baseline = {}) })
  const past = (story, hour, model, dollars) => {
    const at = `2026-12-20T1${hour}:00:00Z`
    const r = reportOf(story, { size: 'M', dollars, at, start: at, end: at })
    r.forecast = { risk: { predicted: { level: 'medium', declared: 'medium', reason: 'as declared' } } }
    r.models = { builder: { model: model.split('-')[1], effort: 'high', model_trial: 'two-models' } }
    r.usage.roles.builder.model = model
    r.usage.roles.builder.ran = [{ model, effort: 'high', requests: 3 }]
    w.report(story, { ...r, trials: ['two-models'] })
  }
  past('ST80', 0, 'claude-sonnet-5-6', 90)
  for (let i = 1; i <= 5; i++) past(`ST8${i}`, i, 'claude-opus-5-6', 10 + i)
  const { out, text } = tallied(w)
  assert.deepEqual(out.apart.map((a) => [a.story, a.split]), [['ST80', [{ model: 'claude-sonnet-5-6', effort: 'high', requests: 3 }]]])
  assert.match(lineOf(text, 'kept apart', 'ST80'), /claude-sonnet-5-6 at high 3/)
  assert.equal(out.runs, 5)
  assert.deepEqual([out.health['M medium'].runs, out.health['M medium'].dollars, out.health['M medium'].baseline.dollars], [5, 13, 13])
  assert.doesNotMatch(text, /trial/i)
  assert.match(json(w, 'health').out.line, /M medium 5 runs \$13\.00/)
})

test('AC215b: a brief and a start fetch no records from the remote; the tally, health and the retro do', () => {
  const w = world('ac215b-fetch', { gitLog: true })
  const fetched = () => w.gitCalls.pop().calls.some((c) => /\b(?:fetch|ls-remote)\b/.test(c.argv) && c.argv.includes(BRANCH))
  json(w, 'start', 'EP1', 'ST01')
  assert.equal(fetched(), false, 'start')
  json(w, 'brief', 'EP1', 'ST01')
  assert.equal(fetched(), false, 'brief')
  json(w, 'tally')
  assert.equal(fetched(), true, 'tally')
  json(w, 'health')
  assert.equal(fetched(), true, 'health')
  retroBrief(w)
  assert.equal(fetched(), true, 'retro')
})
