// The build loop's offline tests of a loop that keeps no judge of its own changes and no measure of a role's model or a
// story's spec (D-087): `scripts/dev test .claude/skills/pinax/test/no-judge.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, LOOP_FILE, assessed, landChange, lineOf, proposalsOf, reportOf, retroBrief, retroBy, tallied, world } from './harness.mjs'

const CONFIG = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
// Five builds of a day as reports from before this story hold them: the loop each ran on, its findings by kind, its red
// heads and its spec's weight beside its cost.
const past = (w, day, ranOn, { dollars, model = 'claude-opus-5-5', high = 0 }) =>
  Array.from({ length: 5 }, (_, i) => {
    const story = `ST${day}0${i}`
    const at = `2026-12-${day}T0${i}:00:00Z`
    const r = reportOf(story, { size: 'M', dollars, at, start: at, end: at })
    r.size = { ...r.size, code: 100 * (i + 1), tests: 100, tests_only: false }
    r.usage.roles.builder.model = model
    r.usage.roles['reviewer:general'] = { ...r.usage.roles.builder, model, failures: high }
    const severities = high ? { high } : {}
    w.report(story, { ...r, ran_on: ranOn, ci: { red: high, red_heads: [] }, spec: { done_check_chars: 90, gaps: [] }, review: { findings: high, fixed: high, rejected: 0, severities, by_kind: { general: { findings: high, severities } } } })
    return story
  })
// The lines under each heading of the tally that holds the words.
const headingsOf = (text, words) => {
  let heading = null
  return text.split('\n').flatMap((l) => {
    if (l.startsWith('== ')) heading = l.slice(3)
    return l.includes(words) && !l.startsWith('== ') ? [heading] : []
  })
}
const keysOf = (x) => (x && typeof x === 'object' ? [...(Array.isArray(x) ? [] : Object.keys(x)), ...Object.values(x).flatMap(keysOf)] : [])
const DEFECTS = 'what a retro proposes against the defects that reach main'

test("AC215a: over builds on both sides of a landed loop change, dearer and worse after it, the tally judges no change and sets no proposal's expectation beside what was measured", () => {
  const w = world('ac215a-tally')
  const file = LOOP_FILE('gate.mjs')
  past(w, 13, w.sh(['git', 'rev-parse', 'origin/main']), { dollars: 12 })
  const held = retroBy(w, [assessed('Trim the brief', [file])])
  assert.equal(held.status, 0, held.out + held.err)
  const [{ id }] = proposalsOf(w)
  assert.equal(w.loop('retro', 'decide', id, '--accept', 'ST07').status, 0)
  const { head } = landChange(w, 'ST07', file)
  const after = past(w, 14, head, { dollars: 30, high: 1 })
  const fix = landChange(w, 'ST20', 'crates/pinax-kernel/src/fix.rs', { fixes: after[0] }).first

  const { out, text } = tallied(w)
  assert.equal(out.runs, 10, 'every build is counted')
  for (const key of ['changes', 'verdict', 'regressions', 'expected', 'shared']) assert.ok(!keysOf(out).includes(key), `the tally's record holds no ${key}`)
  for (const said of [/regression/, /too early, each side/, /loop change/, /\bheld \(/, /\bjudge\b/, /expected/]) assert.doesNotMatch(text, said)
  for (const said of [text, JSON.stringify(out)]) assert.ok(!said.includes(head.slice(0, 12)), 'the change that landed is named nowhere')
  assert.ok(!out.measures.some((m) => m.key === 'judge'))
  // The proposal stands as it was taken, what it expected with it: the retro never proposes it again.
  const kept = out.proposals.find((p) => p.id === id)
  assert.deepEqual([kept.state, kept.story, kept.expectations.length], ['accepted', 'ST07', 2])
  assert.ok(kept.expectations.every((e) => Object.keys(e).sort().join() === 'change,measure,size'))

  // The later defects are printed as before, under what they are for; dollars against lines where a retro is due alone.
  assert.deepEqual(out.defects.map((d) => [d.commit, d.story, d.fixes]), [[fix, 'ST20', after[0]]])
  assert.equal(lineOf(text, 'defects found in landed code'), `defects found in landed code: ${after[0]} (fixed by ${fix.slice(0, 12)} in ST20)`)
  assert.deepEqual(headingsOf(text, 'defects found in landed code'), [DEFECTS])
  assert.deepEqual(headingsOf(text, 'dollars against lines'), ['when a retro is due'])

  // The proposer is given the same: neither its brief nor the tally beside it weighs the change that landed.
  const given = retroBrief(w)
  for (const said of [given.text, JSON.stringify(given.tally)]) {
    assert.ok(!said.includes(head.slice(0, 12)))
    assert.doesNotMatch(said, /regress|too early, each side|\bverdicts?\b|\bthe judge\b|expected (?:against|beside)/)
  }
})

test("AC215a: the retro's brief and what a file enforces speak of no judge", () => {
  const w = world('ac215a-retro')
  const { text } = retroBrief(w)
  assert.doesNotMatch(text, /judge[sd]? each|`changes`|\bthe judge\b/)
  assert.match(text, /`misses`/, 'what is measured of the declared sizes and risks is still told')
  assert.ok(!Object.keys(CONFIG.retro.guarantees).some((g) => /judge/.test(g)))
  assert.equal(CONFIG.retro.judge, undefined)
  const facts = w.loop('retro', 'facts', LOOP_FILE('tally.mjs'), '--json')
  assert.deepEqual(JSON.parse(facts.out).facts, [{ path: LOOP_FILE('tally.mjs'), loop: true, guarantees: [] }])
})

test("a fix of landed code is linked by its Fixes-story: trailer to the story that landed it, and counted once against its build however many commits it took", () => {
  const w = world('defects-linked')
  const one = landChange(w, 'ST20', 'crates/pinax-kernel/src/fix.rs', { fixes: 'ST11' }).first
  const two = landChange(w, 'ST21', 'crates/pinax-kernel/src/fix2.rs', { fixes: 'ST12', commits: 2 }).first
  assert.deepEqual(tallied(w).out.defects.map((d) => [d.commit, d.story, d.fixes]).sort(), [[one, 'ST20', 'ST11'], [two, 'ST21', 'ST12']].sort())
})

test('AGENTS.md and the feat skill say how a fix of landed code names its story', () => {
  const commits = read('AGENTS.md').split('\n## ').find((s) => s.startsWith('Commits'))
  assert.ok(commits && commits.includes('Fixes-story: <'), "AGENTS.md's Commits names the Fixes-story: trailer")
  assert.ok(read('.claude/skills/pinax/skills/feat/SKILL.md').includes('Fixes-story: <'), 'the feat skill names the trailer')
})

test("AC215e: a role's model changed and stories of every spec weight give no measure of either, and a report left out for its shape or its prices is still named with why", () => {
  const w = world('ac215e-measures')
  past(w, 13, null, { dollars: 12, high: 1 })
  past(w, 14, null, { dollars: 12, model: 'claude-opus-5-6' })
  const at = '2026-12-15T10:00:00Z'
  const { span: _, ...spanless } = reportOf('ST90', { at, start: at, end: at })
  w.report('ST90', spanless)
  const unpriced = reportOf('ST91', { at, start: at, end: at })
  Object.assign(unpriced.usage, { dollars: 0, unpriced: ['claude-opus-9-9'] })
  for (const x of [unpriced.usage.roles.builder, unpriced.usage.agents[0]]) Object.assign(x, { model: 'claude-opus-9-9', dollars: null, by_kind: null })
  w.report('ST91', unpriced)

  const { out, text } = tallied(w)
  for (const key of ['models', 'specs']) {
    assert.equal(out[key], undefined, `no ${key} in the tally's record`)
    assert.ok(!CONFIG.measures.list.some((m) => m.key === key), `no ${key} among the measures`)
  }
  assert.doesNotMatch(text, /^model of /m)
  for (const decision of ["keeping a role's model and effort", "how much a story's spec prescribes"]) {
    assert.ok(!text.includes(decision), decision)
    assert.ok(!CONFIG.measures.list.some((m) => m.decision.includes(decision)), decision)
  }
  assert.equal(out.landed, 11, 'every report in the shape of today is read')
  assert.match(lineOf(text, 'passed over', 'ST90'), /span/)
  assert.match(lineOf(text, 'no price', 'ST91'), /claude-opus-9-9/)
})
