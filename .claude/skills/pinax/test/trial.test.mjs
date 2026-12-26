// The build loop's offline tests of a builder's trial that sets two models side by side (EP16's ST117): which model a
// story of it is built on, which builds count for each, when it ends, what the tally and health say of it, and the
// trials the config records. `scripts/dev test .claude/skills/pinax/test/trial.test.mjs`, and every file of the folder
// in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, world, epicJson, build, tallied, lineOf, landChange } from './harness.mjs'
import { publish } from './harness-records.mjs'

const CONFIG = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8').replace(/\s+/g, ' ')
const SONNET = 'claude-sonnet-5-6'
const OPUS = 'claude-opus-5-6'
const LOOP_ALONE = ['Build and verification']
const PRODUCT = ['Kernel', 'Build and verification']
const TRIAL = {
  name: 'pair',
  role: 'builder',
  model: SONNET,
  beside: OPUS,
  risks: ['low', 'medium'],
  effort: 'medium',
  builds: 8,
  product: { builds: 3, besides: 'tooling' },
  lead: 3,
}
const paired = (name, trial = {}) => world(name, { config: (c) => (c.models.trials = [{ ...TRIAL, ...trial }]) })

// The reader's answer: a story of the world's epic at a size, a risk and its contexts.
const asked = (w, { id = 'ST01', size = 'S', risk = 'medium', contexts = LOOP_ALONE } = {}) => {
  const said = epicJson()
  w.answers({ 'epic.json': { ...said, story: { ...said.story, id, risk, risk_reason: 'as declared', size, size_reason: 'as declared', contexts } } })
  return id
}
// What `start` sets the story's session at: its model, and the trial it runs in when it is in one.
const given = (w, story = {}) => {
  const id = asked(w, story)
  const done = w.loop('start', 'EP1', id, '--json')
  assert.equal(done.status, 0, done.out + done.err)
  const { model, effort, model_trial = null } = JSON.parse(done.out)
  return { model, effort, trial: model_trial }
}
const ON = (model) => ({ model, effort: 'medium', trial: 'pair' })
const OUTSIDE = { model: 'opus', effort: 'medium', trial: null }

// A build of the trial as its report has it: briefed on `model`, its requests as `ran` gives them.
let hour = 0
const built = (w, story, model, { size = 'S', contexts = LOOP_ALONE, status = 'landed', effort = 'medium', ran = [{ model, effort, requests: 3 }], machine = 'machine-a', trial = 'pair', at = new Date(Date.UTC(2026, 11, 1, hour++)).toISOString(), ...more } = {}) => {
  build(w, story, at, null, { size, risk: 'medium', ...more })
  const file = path.join(w.work, 'tmp', 'loop', story, 'report.json')
  const r = JSON.parse(fs.readFileSync(file, 'utf8'))
  Object.assign(r, { status, contexts, trials: trial ? [trial] : [], models: { builder: { model, effort: 'medium', ...(trial ? { model_trial: trial } : {}) } }, suite: [{ machine: { id: machine, cores: 8 } }] })
  Object.assign(r.usage.roles.builder, { model: ran[ran.length - 1].model, effort, ran })
  w.report(story, r)
  return r
}
const several = (w, model, prefix, builds) => builds.map((b, i) => (built(w, `${prefix}${i}`, model, b), `${prefix}${i}`))
const trialOf = (w) => {
  const done = w.loop('tally', '--json')
  assert.equal(done.status, 0, done.err)
  return JSON.parse(done.out).model_trials.find((m) => m.name === 'pair')
}
const sideOf = (m, model) => {
  const side = (m.sides || []).find((s) => s.model === model)
  assert.ok(side, `a side for ${model}: ${JSON.stringify(m)}`)
  return side
}

test('ac117a: a story goes to the model with fewer counted builds of its size, to the model tried when they are level, whichever machine built them', () => {
  const w = paired('trial-turns')
  assert.deepEqual(given(w), ON(SONNET), 'none counted: the model tried')
  // A stopped run counts for neither.
  built(w, 'ST10', SONNET, { status: 'stopped' })
  assert.deepEqual(given(w), ON(SONNET), 'a stopped run is not counted')
  // The first S build landed on another machine, which published it.
  const theirs = built(w, 'ST11', SONNET)
  fs.rmSync(path.join(w.work, 'tmp', 'loop', 'ST11'), { recursive: true })
  publish(w, { 'reports/ST11--run-0123456789abcdef.json': theirs })
  assert.deepEqual(given(w), ON(OPUS), 'the second S: the other model')
  assert.deepEqual(given(w, { size: 'XS' }), ON(SONNET), 'the first XS, whatever the S ones did')
  built(w, 'ST12', OPUS)
  assert.deepEqual(given(w), ON(SONNET), 'level again')
  built(w, 'ST13', SONNET)
  assert.deepEqual(given(w, { risk: 'high' }), OUTSIDE, 'a risk it does not take')
})

test('ac117a: a story being built in another checkout of the clone holds its turn, and one briefed again keeps its model', () => {
  const w = paired('trial-lanes')
  const lane = path.join(path.dirname(w.work), 'lane')
  w.sh(['git', 'worktree', 'add', '-q', '--detach', lane, 'origin/main'])
  const briefed = (id, cwd = w.work, story = {}) => {
    asked(w, { id, ...story })
    const said = JSON.parse(w.sh(['node', path.join(cwd, '.claude/skills/pinax/loop/loop.mjs'), 'brief', 'EP1', id, '--json'], cwd))
    return { model: said.models.builder.model, effort: said.models.builder.effort, trial: said.models.trials[0] || null }
  }
  // Two S stories briefed side by side, none counted.
  assert.deepEqual(briefed('ST02', lane), ON(SONNET), 'the first')
  assert.deepEqual(given(w, { id: 'ST03', size: 'XS' }), ON(SONNET), 'a story being built holds a turn of its own size alone')
  assert.deepEqual(briefed('ST01'), ON(OPUS), 'the second')
  built(w, 'ST10', SONNET)
  assert.deepEqual(given(w, { id: 'ST03' }), ON(OPUS), 'two on Sonnet, one of them being built, against one')
  // Each briefed again where a story new to the trial would be given the other model.
  built(w, 'ST11', SONNET)
  assert.deepEqual(briefed('ST02', lane), ON(SONNET), 'two on Sonnet beside it, one on Opus')
  several(w, OPUS, 'ST2', [{}, {}, {}])
  assert.deepEqual(briefed('ST01'), ON(OPUS), 'three on each beside it')
  // The first stops: its turn is free.
  several(w, SONNET, 'ST3', [{}, {}])
  assert.deepEqual(given(w, { id: 'ST03' }), ON(OPUS), 'five on Sonnet, one of them being built, against four')
  const stopped = { ...built(w, 'ST02', SONNET, { status: 'stopped', at: new Date(Date.now() + 60000).toISOString() }) }
  fs.rmSync(path.join(w.work, 'tmp', 'loop', 'ST02'), { recursive: true })
  fs.writeFileSync(path.join(lane, 'tmp', 'loop', 'ST02', 'report.json'), JSON.stringify(stopped))
  assert.deepEqual(given(w, { id: 'ST03' }), ON(SONNET), 'four on each')
  // The second lands, its brief still beside its report: it counts once.
  built(w, 'ST01', OPUS, { at: new Date(Date.now() + 60000).toISOString() })
  built(w, 'ST32', SONNET)
  assert.deepEqual(given(w, { id: 'ST03' }), ON(OPUS), 'five on Sonnet against four')
})

test('ac117b: a build counts only when every builder request ran on that very version at the trial\'s effort; the others are named with what they ran on', () => {
  const w = paired('trial-versions')
  built(w, 'ST10', SONNET)
  built(w, 'ST11', SONNET, { ran: [{ model: 'claude-sonnet-5-5', effort: 'medium', requests: 4 }] })
  built(w, 'ST12', SONNET, { ran: [{ model: SONNET, effort: 'medium', requests: 5 }, { model: 'claude-sonnet-5-5', effort: 'medium', requests: 1 }] })
  built(w, 'ST13', SONNET, { effort: 'high' })
  built(w, 'ST14', OPUS, { ran: [{ model: OPUS, effort: 'medium', requests: 6 }, { model: 'claude-opus-5-5', effort: 'medium', requests: 2 }] })
  built(w, 'ST15', OPUS)
  built(w, 'ST16', OPUS)
  const { out, text } = tallied(w)
  const m = out.model_trials[0]
  assert.deepEqual(sideOf(m, SONNET).builds, ['ST10'])
  assert.deepEqual(sideOf(m, OPUS).builds, ['ST15', 'ST16'])
  assert.deepEqual(m.uncounted.map((u) => u.story), ['ST11', 'ST12', 'ST13', 'ST14'])
  const line = lineOf(text, 'model trial pair', 'counted for neither')
  for (const said of ['ST11 (claude-sonnet-5-5 at medium 4)', 'ST12 (claude-sonnet-5-6 at medium 5, claude-sonnet-5-5 at medium 1)', 'ST13 (claude-sonnet-5-6 at high 3)', 'ST14 (claude-opus-5-6 at medium 6, claude-opus-5-5 at medium 2)']) assert.ok(line.includes(said), `${said}: ${line}`)
  // A build on Opus stays among the builds on the configured model, one on Sonnet out of them.
  assert.equal(out.runs, 3, 'ST14, ST15 and ST16 in health')
  assert.deepEqual(out.apart.map((a) => a.story), ['ST11', 'ST12', 'ST13'])
  assert.deepEqual(given(w), ON(SONNET), 'one S counted on Sonnet against two on Opus')
})

test("ac117c: need comes before the turn, a model short of the product's builds alone takes product stories alone, and a story neither needs is built as outside", () => {
  const w = paired('trial-needs')
  several(w, OPUS, 'ST2', [{ size: 'M', contexts: PRODUCT }, { contexts: PRODUCT }, { contexts: PRODUCT }, {}, {}, {}, {}, {}])
  several(w, SONNET, 'ST3', [{ size: 'M', contexts: PRODUCT }, { size: 'M' }, {}, {}, {}, {}])
  assert.deepEqual(given(w, { size: 'M' }), ON(SONNET), 'Opus has its builds: the next M is on Sonnet, though its turn is the other')
  several(w, SONNET, 'ST4', [{ contexts: PRODUCT }, {}])
  assert.deepEqual(given(w), OUTSIDE, "eight counted each: a story of the loop's alone is needed by neither")
  for (const contexts of [PRODUCT, ['Kernel']]) assert.deepEqual(given(w, { contexts }), ON(SONNET), "two of the product's three: a product story")
  let m = trialOf(w)
  assert.equal(m.verdict, 'running')
  assert.deepEqual(sideOf(m, SONNET).asked, { builds: 0, product: 1 })
  built(w, 'ST50', SONNET, { contexts: ['Kernel'] })
  assert.deepEqual(given(w, { contexts: PRODUCT }), OUTSIDE, 'neither needs it')
  // Finished: it says a decision is due, and makes none.
  const { out, text } = tallied(w)
  m = out.model_trials[0]
  assert.equal(m.verdict, 'due a decision')
  assert.equal(m.ended, null)
  lineOf(text, 'model trial pair', 'due a decision')
  lineOf(w.loop('health').out, 'model trial pair', 'due a decision')
})

test('ac117c: the model set beside the one tried takes a story it alone needs, whoever has the turn', () => {
  const w = paired('trial-needs-other')
  several(w, SONNET, 'ST2', [{ contexts: PRODUCT }, { contexts: PRODUCT }, { contexts: PRODUCT }, {}, {}, {}, {}, {}])
  several(w, OPUS, 'ST3', [{ size: 'XS' }, {}, {}, {}, {}, {}])
  assert.deepEqual(given(w, { size: 'XS' }), ON(OPUS), 'fewer XS builds on Sonnet, which has all it asks')
  assert.deepEqual(given(w, { size: 'M' }), ON(OPUS), 'level, and Sonnet has all it asks')
})

test("ac117c: it ends early only on a later defect in a build on the model tried, or when that model's builds with a critical or high finding outnumber the other's by three", () => {
  const w = paired('trial-ends')
  const [first] = several(w, SONNET, 'ST2', [{ severities: { high: 2 }, ciRed: 2 }, { severities: { critical: 1 } }, { severities: { medium: 4 } }])
  const [other] = several(w, OPUS, 'ST3', [{}, {}, {}])
  // A high finding of another reviewer than the general one is none of these.
  built(w, 'ST23', SONNET, { severities: { high: 1 }, byKind: { general: { findings: 0, severities: {} }, security: { findings: 1, severities: { high: 1 } } } })
  landChange(w, 'ST90', 'crates/pinax-new/src/a.rs', { fixes: other })
  assert.equal(trialOf(w).verdict, 'running', "two more, red CI runs and the other model's defect end nothing")
  assert.deepEqual(given(w), ON(OPUS), 'it still takes stories, four S builds on Sonnet against three')
  built(w, 'ST22', SONNET, { severities: { high: 1 } })
  const m = trialOf(w)
  assert.equal(m.verdict, 'ended')
  assert.deepEqual([m.ended.rule, m.ended.stories], ['severe', ['ST20', 'ST21', 'ST22']])
  assert.deepEqual(given(w), OUTSIDE, 'an ended trial takes no story')
  lineOf(w.loop('health').out, 'model trial pair', 'ended', 'critical or high finding', 'outnumber', 'ST20, ST21, ST22')
  // One on the other model: ahead by two alone.
  built(w, 'ST32', OPUS, { severities: { high: 1 } })
  assert.equal(trialOf(w).verdict, 'running')
  landChange(w, 'ST91', 'crates/pinax-new/src/b.rs', { fixes: first })
  const { out, text } = tallied(w)
  assert.equal(out.model_trials[0].verdict, 'ended')
  assert.deepEqual([out.model_trials[0].ended.rule, out.model_trials[0].ended.stories], ['defects', [first]])
  lineOf(text, 'model trial pair', 'ended', `a later defect in ${first}`)
  assert.deepEqual(given(w), OUTSIDE)
})

test('ac117a: a story being built outside the trial stays outside it when it is briefed again', () => {
  const w = paired('trial-outside', { builds: 1, product: { builds: 0, besides: 'tooling' } })
  built(w, 'ST10', SONNET)
  built(w, 'ST11', OPUS)
  const briefed = () => {
    asked(w)
    const done = w.loop('brief', 'EP1', 'ST01', '--json')
    assert.equal(done.status, 0, done.out + done.err)
    return JSON.parse(done.out).models
  }
  assert.deepEqual(briefed().trials, [], 'neither needs it')
  fs.rmSync(path.join(w.work, 'tmp', 'loop', 'ST10'), { recursive: true })
  assert.deepEqual(given(w, { id: 'ST03' }), ON(SONNET), 'Sonnet needs a story now')
  const again = briefed()
  assert.deepEqual([again.builder, again.trials], [{ model: 'opus', effort: 'medium' }, []], 'the session it has runs on Opus')
})

test('ac117e: a trial of two models that a decision ended is shown with its verdict over the builds it read, and takes no story', () => {
  const w = paired('trial-decided', { ended: { verdict: 'held', at: '2027-01-10', builds: ['ST20', 'ST30'], why: 'as decided' } })
  several(w, SONNET, 'ST2', [{ severities: { high: 1 } }, {}])
  several(w, OPUS, 'ST3', [{}])
  landChange(w, 'ST90', 'crates/pinax-new/src/a.rs', { fixes: 'ST20' })
  assert.deepEqual(given(w), OUTSIDE)
  const { out, text } = tallied(w)
  const m = out.model_trials[0]
  assert.deepEqual([m.verdict, m.ended], ['held', null])
  assert.deepEqual(m.sides.map((s) => s.builds), [['ST20'], ['ST30']])
  lineOf(text, 'model trial pair', 'held, by the decision of 2027-01-10')
  assert.doesNotMatch(text, /model trial pair.*(?:still asked|due a decision|takes no more)/)
  // A decision that names no builds read them all.
  const all = paired('trial-decided-all', { ended: { verdict: 'held', at: '2027-01-10', why: 'as decided' } })
  several(all, SONNET, 'ST2', [{}, {}])
  assert.deepEqual([trialOf(all).verdict, sideOf(trialOf(all), SONNET).builds], ['held', ['ST20', 'ST21']])
})

test('ac117c: a trial that sets aside a context the declaration does not hold is refused, never read as all the product\'s', () => {
  const w = paired('trial-context', { product: { builds: 3, besides: 'no-such-context' } })
  asked(w)
  const done = w.loop('start', 'EP1', 'ST01')
  assert.equal(done.status, 2, done.out + done.err)
  assert.match(done.out + done.err, /no-such-context/)
})

test('ac117d: the tally and health set the two models side by side, build minutes only between builds of one machine', () => {
  const w = paired('trial-state')
  several(w, SONNET, 'ST2', [
    { dollars: 4, minutes: 20, contexts: PRODUCT, severities: { high: 1 } },
    { dollars: 6, minutes: 30, ciRed: 1 },
    { dollars: 11, minutes: 100 },
    { dollars: 9, minutes: 90, size: 'M', machine: 'machine-b' },
  ])
  several(w, OPUS, 'ST3', [{ dollars: 8, minutes: 40 }, { dollars: 12, minutes: 70, size: 'M' }])
  landChange(w, 'ST90', 'crates/pinax-new/src/a.rs', { fixes: 'ST30' })
  const { out, text } = tallied(w)
  const m = out.model_trials[0]
  assert.equal(m.verdict, 'running')
  const [sonnet, opus] = [sideOf(m, SONNET), sideOf(m, OPUS)]
  assert.deepEqual(sonnet.asked, { builds: 4, product: 2 })
  assert.deepEqual(opus.asked, { builds: 6, product: 3 })
  assert.deepEqual([sonnet.product, opus.product], [['ST20'], []])
  assert.deepEqual([sonnet.dollars, opus.dollars], [{ S: 6, M: 9 }, { S: 8, M: 12 }])
  assert.deepEqual([sonnet.severe, sonnet.ci_red, sonnet.defects], [{ count: 1, per_build: 0.25 }, { count: 1, per_build: 0.25 }, { count: 0, per_build: 0 }])
  assert.deepEqual([opus.severe, opus.ci_red, opus.defects], [{ count: 0, per_build: 0 }, { count: 0, per_build: 0 }, { count: 1, per_build: 0.5 }])
  assert.deepEqual(m.minutes, [{ machine: 'machine-a', size: 'S', [SONNET]: 30, [OPUS]: 40 }], 'the M builds ran on two machines')
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  for (const said of [text, health.out]) {
    lineOf(said, 'model trial pair', 'running', 'medium effort')
    lineOf(said, 'model trial pair', SONNET, '4 of 8 builds', '4 still asked', "1 of 3 the product's", '2 still asked', '$6.00 S', '$9.00 M', 'critical or high findings in 1 (0.25 a build)', 'red CI runs 1 (0.25 a build)', 'later defects 0')
    lineOf(said, 'model trial pair', OPUS, '2 of 8 builds', "0 of 3 the product's", '$8.00 S', '$12.00 M', 'critical or high findings in 0', 'red CI runs 0', 'later defects 1 (0.5 a build)')
    const minutes = lineOf(said, 'model trial pair', 'build minutes', 'machine-a')
    assert.ok(minutes.includes('30') && minutes.includes('40') && !/90|70/.test(minutes), minutes)
  }
})

// A trial of the config, its builds planted: each on the model `on` gives, as its reports have them.
const SEVEN = ['ST100', 'ST101', 'ST102', 'ST103', 'ST112', 'ST113', 'ST114']
const ON_SONNET = ['ST111', 'ST118', 'ST129', 'ST134', 'ST151', 'ST137']
const ON_OPUS = ['ST125', 'ST122', 'ST127', 'ST135', 'ST142']

test("ac117e: the config keeps the trial of the family's as ended, inconclusive", () => {
  const was = CONFIG.models.trials.find((t) => t.role === 'builder' && t.model === 'sonnet')
  assert.ok(was, 'the trial is kept')
  assert.equal(was.ended?.verdict, 'inconclusive')
  assert.equal(was.ended.at, '2026-12-22')
  assert.deepEqual(was.ended.builds, SEVEN)
  const w = world('trial-config')
  for (const story of SEVEN) built(w, story, 'sonnet', { trial: was.name, effort: 'high', ran: [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 3 }], severities: story === 'ST103' ? { high: 1 } : {} })
  const { out, text } = tallied(w)
  const m = out.model_trials.find((x) => x.name === was.name)
  assert.equal(m.verdict, 'inconclusive')
  assert.deepEqual(m.builds.map((b) => b.story), SEVEN)
  const line = lineOf(text, `model trial ${was.name} `, 'inconclusive', '2026-12-22', '7 builds')
  assert.doesNotMatch(line, /regressed|end the trial/)
  assert.deepEqual(out.apart, [], 'its builds are its own')
})

test('ac181c: the trial of Sonnet 5.6 beside Opus 5.6 is recorded as ended, with the builds it read and why, and health asks for no decision on it', () => {
  const pair = CONFIG.models.trials.find((t) => t.role === 'builder' && t.model === SONNET && t.beside === OPUS)
  assert.ok(pair, 'the trial is kept')
  assert.equal(pair.ended?.at, '2026-12-26')
  assert.deepEqual([...pair.ended.builds].sort(), [...ON_SONNET, ...ON_OPUS].sort())
  assert.equal(pair.ended.verdict, 'inconclusive')
  assert.match(pair.ended.why, /later defect in ST137/)
  assert.match(pair.ended.why, /no second change of what is measured/)
  const w = world('trial-config-ended')
  for (const [model, stories] of [[SONNET, ON_SONNET], [OPUS, ON_OPUS]]) for (const story of stories) built(w, story, model, { trial: pair.name })
  landChange(w, 'ST190', 'crates/pinax-new/src/a.rs', { fixes: 'ST137' })
  const { out, text } = tallied(w)
  const m = out.model_trials.find((x) => x.name === pair.name)
  assert.deepEqual([m.verdict, m.decided, m.ended], [pair.ended.verdict, '2026-12-26', null])
  assert.deepEqual(m.sides.map((s) => [...s.builds].sort()), [[...ON_SONNET].sort(), [...ON_OPUS].sort()])
  lineOf(text, `model trial ${pair.name} `, 'by the decision of 2026-12-26')
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  assert.doesNotMatch(health.out, /model trial|due a decision/)
})

test('ac181c: every story is briefed to the configured builder, Opus, as the config is', () => {
  assert.equal(CONFIG.models.builder.model, 'opus')
  const w = world('trial-config-opus')
  for (const size of ['XS', 'S', 'M']) {
    for (const risk of ['low', 'medium', 'high']) {
      for (const contexts of [LOOP_ALONE, PRODUCT]) {
        const said = given(w, { size, risk, contexts })
        assert.deepEqual([said.model, said.trial], ['opus', null], `${size}, ${risk}, ${contexts}`)
      }
    }
  }
})

test('ac117f: the decision record, the README, AGENTS.md and the retro skill say how a trial of two models gives a story its model and what ends it', () => {
  const record = read('docs/design/decisions/d-030-records-by-tree-an-ordinary-squash-and-an-audit.md')
  assert.match(record, /two models[^.]*in turn/i, 'the record: in turn')
  for (const rel of ['docs/design/decisions/d-030-records-by-tree-an-ordinary-squash-and-an-audit.md', '.claude/skills/pinax/README.md', 'AGENTS.md', '.claude/skills/pinax/skills/retro/SKILL.md']) {
    const text = read(rel)
    assert.match(text, /two models/i, `${rel}: a trial of two models`)
    assert.match(text, /fewer (?:counted )?builds of (?:the story's|its) (?:declared )?size/i, `${rel}: how a story gets its model`)
    assert.match(text, /later defect[^.]*general reviewer[^.]*outnumber[^.]*by (?:3|three)/i, `${rel}: what ends it`)
    assert.match(text, /(?:model tried|to the model tried) when (?:they are )?level/i, `${rel}: a level turn`)
    assert.match(text, /being built/i, `${rel}: a story being built holds its turn`)
  }
})
