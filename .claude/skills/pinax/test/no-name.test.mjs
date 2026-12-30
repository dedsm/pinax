// The build loop's offline tests of who its words name: nobody. What waits for a person says so by what they are, the
// owner: `scripts/dev test .claude/skills/pinax/test/no-name.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, EPIC, LOOP_FILE, assessed, briefOf, briefText, nextOf, proposalsOf, retroBrief, retroBy, reviewBy, specDir, tallied, world } from './harness.mjs'
import { holdsName } from './harness-records.mjs'

// The names, as the prose check's rows hold them: the loop reads them from there too.
const NAMES = [...fs.readFileSync(path.join(CHECKOUT, 'scripts/check.d/prose'), 'utf8').matchAll(/^ *'\\b(.+)\\b\|a person/gm)].map(([, name]) => name)
// A path of the machine the test runs on is no word of the loop's: the world lies in the checkout.
const namesNobody = (text, what) => {
  assert.ok(NAMES.length, "the prose check's rows give a name")
  assert.ok(text.length, `${what} says something`)
  const said = text.replaceAll(CHECKOUT, '')
  assert.deepEqual(said.split('\n').filter((line) => holdsName(line, ...NAMES).length), [], `${what} names nobody`)
}
const SEVERE = [{ severity: 'high', title: 'wrong', where: 'crates/pinax-new/src/lib.rs:1', why: 'it is wrong' }]
// A rejected severe finding stops the build: the answer and the step after it both say for whom.
const stopsForTheOwner = (w, what) => {
  const answered = w.loop('review', 'answer', 'R1', '--reject', 'it is right')
  assert.equal(answered.status, 0, answered.out + answered.err)
  const next = nextOf(w)
  assert.equal(next.step, 'stop', next.why)
  assert.match(next.why, /waits for the owner/, what)
  assert.match(answered.out + answered.err, /stops here for the owner; message them with the finding and your reason/, what)
  namesNobody(answered.out + answered.err + JSON.stringify(next), what)
}
const specsChanged = (name) => {
  const w = world(name)
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  return w
}

test('AC240c: a rejected high finding of the tests, of the change or of the specs stops for the owner, by no name', () => {
  const tests = world('ac240c-stop-tests', { at: 'proven' })
  reviewBy(tests, tests.records, 'tests', 't1', [{ ...SEVERE[0], where: 'tests/tests/a.rs:1' }])
  stopsForTheOwner(tests, 'the tests review')
  const change = world('ac240c-stop-change', { at: 'gated' })
  reviewBy(change, change.records, 'general', 'g1', SEVERE)
  stopsForTheOwner(change, 'the review of the change')
  const specs = specsChanged('ac240c-stop-specs')
  reviewBy(specs, specDir(specs), 'spec', 's1', [{ ...SEVERE[0], where: 'docs/design/epics/ep01-a.md:1' }])
  stopsForTheOwner(specs, 'the review of the specs')
})

test("AC240c: the spec reviewer's brief says what the owner checks and what was decided, by no name", () => {
  const w = specsChanged('ac240c-spec-brief')
  reviewBy(w, specDir(w), 'spec', 's1')
  const text = fs.readFileSync(briefOf(specDir(w), 'spec'), 'utf8')
  assert.match(text, /each `person` criterion says what the owner checks/)
  assert.match(text, /a constraint that was decided is kept/)
  namesNobody(text, "the spec reviewer's brief")
})

test("AC240c: the story's brief and those of the reviewers of its tests and of its change name nobody", () => {
  const w = world('ac240c-briefs')
  const brief = w.loop('brief', 'EP1', 'ST01')
  assert.equal(brief.status, 0, brief.out + brief.err)
  namesNobody(brief.out + brief.err, "the story's brief")
  const tests = world('ac240c-tests-brief', { at: 'proven' })
  reviewBy(tests, tests.records, 'tests', 't1')
  namesNobody(briefText(tests.records, 'tests'), "the tests reviewer's brief")
  const change = world('ac240c-general-brief', { at: 'gated' })
  reviewBy(change, change.records, 'general', 'g1')
  namesNobody(briefText(change.records, 'general'), "the general reviewer's brief")
})

test('AC240c: a retro held, and a proposal of it decided, are told by no name', () => {
  const w = world('ac240c-held')
  const held = retroBy(w, [assessed("Narrow the gate's output", [LOOP_FILE('gate.mjs')])])
  assert.equal(held.status, 0, held.out + held.err)
  namesNobody(held.out + held.err, 'the retro held')
  const [proposal] = proposalsOf(w)
  const decided = w.loop('retro', 'decide', proposal.id, '--drop', 'it saves nothing')
  assert.equal(decided.status, 0, decided.out + decided.err)
  namesNobody(decided.out + decided.err, 'the proposal decided')
  namesNobody(fs.readFileSync(path.join(w.work, 'docs/design/proposals.json'), 'utf8'), 'the list of proposals the loop writes')
})

test('AC240c: the tally, its measures among it, and the brief of a retro name nobody', () => {
  const w = world('ac240c-retro')
  const { out, text } = tallied(w)
  namesNobody(text, "the tally's text")
  namesNobody(JSON.stringify(out, null, 1), "the tally's JSON")
  const retro = retroBrief(w)
  namesNobody(retro.text, "the retro's brief")
  namesNobody(JSON.stringify(retro.tally, null, 1), "the tally the retro's proposer reads")
})
