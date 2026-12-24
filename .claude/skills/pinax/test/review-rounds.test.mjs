// The build loop's offline tests of who reviews side by side and who is called again (ST124): the security reviewer
// beside the general one when the risk is high before any re-rating, the reviewer of the fixes beside a reviewer the same
// fixes call again, and, in a change to the specs alone, no second read for fixes of low findings alone.
// `scripts/dev test .claude/skills/pinax/test/review-rounds.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { answering, claudeCalls } from './harness-claude.mjs'
import { RERATING, world, reviewsBy, nextOf, declaring, builtToGate, briefText } from './harness.mjs'

// One `review run` of the reviewers next names: each started while the others run, none waited for alone.
const sideBySide = (w, kinds) => {
  const before = claudeCalls(w.fake).length
  for (const k of kinds) fs.rmSync(path.join(w.fake, `started-${k}`), { force: true })
  fs.writeFileSync(path.join(w.fake, 'barrier'), kinds.join('\n'))
  const done = w.loop('review', 'run')
  fs.rmSync(path.join(w.fake, 'barrier'))
  assert.equal(done.status, 0, done.out + done.err)
  assert.deepEqual(claudeCalls(w.fake).slice(before).map((c) => c.kind).sort(), [...kinds].sort(), 'one run each')
  for (const k of kinds) assert.ok(!fs.existsSync(path.join(w.fake, `alone-${k}`)), `${k} ran beside the others`)
}
const reasonOf = (brief) => {
  const line = brief.split('\n').find((l) => /^- Why .*security reviewer/.test(l))
  assert.ok(line, `the brief says why the security reviewer reads it: ${brief.slice(0, 3000)}`)
  return line
}

test('ac124b: a declared high risk starts the security reviewer beside the general one, its brief giving that as the reason, and the audit stays last', () => {
  const w = world('ac124b-declared', { story: declaring('high: a wrong step here would skip a review') })
  builtToGate(w)
  sideBySide(w, ['general', 'security'])
  const why = reasonOf(briefText(w.records, 'security'))
  assert.match(why, /declared high/)
  assert.match(why, /a wrong step here would skip a review/)
  assert.doesNotMatch(why, /re-rat(ed|ing) (it )?high/, 'no re-rating was made')
  assert.deepEqual(nextOf(w).kinds, ['audit'], 'the audit after both')
})

test("ac124b: a high floor the diff's paths or the spec set starts the security reviewer beside the general one, the floor its reason", () => {
  const floor = world('ac124b-floor', { at: 'tested' })
  builtToGate(floor, { 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n' })
  sideBySide(floor, ['general', 'security'])
  const why = reasonOf(briefText(floor.records, 'security'))
  assert.match(why, /the commit gate or a commit's write set/)
  assert.match(why, /crates\/pinax-gate\/src\/lib\.rs/)
  assert.doesNotMatch(why, /declared high/)

  const spec = world('ac124b-spec', { story: { done_when: '`scripts/dev test tests/tests/a.rs && scripts/dev check`. Risk: high.', spec_risk: 'high' } })
  builtToGate(spec)
  sideBySide(spec, ['general', 'security'])
  assert.match(reasonOf(briefText(spec.records, 'security')), /the spec says high/)
})

test("ac124b: where only the general reviewer's re-rating makes the story high, the security reviewer comes after it, by that reason", () => {
  const w = world('ac124b-rerated', { at: 'gated' })
  answering(w.fake, 'general', [{ output: { findings: [], ...RERATING, risk: 'high', risk_reason: 'it reaches the commit path after all' } }])
  sideBySide(w, ['general'])
  sideBySide(w, ['security'])
  const why = reasonOf(briefText(w.records, 'security'))
  assert.match(why, /re-rat/)
  assert.match(why, /it reaches the commit path after all/)
  assert.deepEqual(nextOf(w).kinds, ['audit'])
})

const RECORD = 'docs/design/decisions/d-009-a-choice.md'
const CODE = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }

test('ac124b: the reviewer of the fixes starts beside a reviewer the same fixes call again, a low finding of a build calling both', () => {
  const w = world('ac124b-again', { at: 'tested' })
  builtToGate(w, { ...CODE, [RECORD]: '# D-009: A choice\n' })
  reviewsBy(w, { general: [], docs: [], architecture: [{ severity: 'low', title: 'a word', where: `${RECORD}:1`, why: 'y' }] })
  const fix = w.commit({ [RECORD]: '# D-009: A choice, reworded\n' }, 'docs(new): the word')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  const next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.deepEqual([...next.kinds].sort(), ['architecture', 'fix'], next.why)
  assert.match(next.why, /architecture/)
  assert.match(next.why, /a finding was fixed/, 'why each is due')
  assert.equal(w.loop('ready').status, 1, 'not ready before both')
  // The architecture reviewer finds more: its fix calls both again, neither read standing for what came after it.
  answering(w.fake, 'architecture', [{ output: { findings: [{ severity: 'medium', title: 'another word', where: `${RECORD}:1`, why: 'y' }] } }])
  sideBySide(w, ['architecture', 'fix'])
  for (const kind of ['architecture', 'fix']) {
    assert.match(briefText(w.records, kind), /^\+# D-009: A choice, reworded$/m, `the ${kind} reviewer is given the fix`)
  }
  const more = w.commit({ [RECORD]: '# D-009: A choice, said better\n' }, 'docs(new): the other word')
  assert.equal(w.loop('review', 'answer', 'R2', '--fixed', more).status, 0)
  assert.equal(w.loop('gate').status, 0)
  sideBySide(w, ['architecture', 'fix'])
  assert.deepEqual(nextOf(w).kinds, ['audit'], 'the audit last')
})

// ---- A change to the specs alone (AC124g) ----

const TOML = 'docs/design/architecture/architecture.toml'
const NOTES = 'docs/design/architecture/notes.md'
const specs = (w, files, subject) => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.'])
  return w.sh(['git', 'rev-parse', 'HEAD'])
}
const low = (title) => ({ severity: 'low', title, where: `${RECORD}:1`, why: 'one sentence' })
// One decision record sent alone and read by the spec and the architecture reviewers, then round after round of commits:
// each round's findings are the last review's, answered by the commit given, gated, and what the gate says is next.
const recorded = (name, findings) => {
  const w = world(name)
  specs(w, { [RECORD]: '# D-009: A choice\n' }, 'docs(architecture): a choice')
  assert.equal(w.loop('gate').status, 0)
  answering(w.fake, 'spec', [{ output: { findings: findings.spec || [] } }])
  answering(w.fake, 'architecture', [{ output: { findings: findings.architecture || [] } }])
  sideBySide(w, ['architecture', 'spec'])
  return w
}
const gated = (w) => {
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  const said = /^spec-[0-9a-f]+: ([a-z-]+): (.*)$/m.exec(gate.out)
  assert.ok(said, `the gate ends with what is next: ${gate.out}`)
  return { step: said[1], why: said[2] }
}
const answered = (w, sha, ...ids) => {
  for (const id of ids) assert.equal(w.loop('review', 'answer', id, '--fixed', sha).status, 0)
  return gated(w)
}
// The architecture reviewer called again, alone, its findings those given.
const calledAgain = (w, next, why, findings = []) => {
  assert.equal(next.step, 'review', `${why}: ${next.why}`)
  answering(w.fake, 'architecture', [{ output: { findings } }])
  sideBySide(w, ['architecture'])
}
const ready = (next, why) => assert.equal(next.step, 'push', `${why}: ${next.why}`)

test('ac124g: in a change to the specs alone, fixes of low findings alone call no reviewer again', () => {
  const w = recorded('ac124g-low', { spec: [low('a clause'), { ...low('a note missed'), severity: 'medium' }], architecture: [low('a word'), low('a comma')] })
  const one = specs(w, { [RECORD]: '# D-009: A choice, reworded\n' }, 'docs(architecture): two words')
  const two = specs(w, { [RECORD]: '# D-009: A choice, reworded again\n' }, 'docs(architecture): a clause')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', two).status, 0)
  // A medium finding fixed outside the paths a reviewer is called by calls it not again either.
  const note = specs(w, { [NOTES]: 'The note.\n' }, 'docs(architecture): the note')
  assert.equal(w.loop('review', 'answer', 'R2', '--fixed', note).status, 0)
  const next = answered(w, one, 'R3', 'R4')
  ready(next, 'low findings of both reviewers and a medium one elsewhere, each fixed')
  // What no reviewer read again is said, by next and by ready.
  const done = w.loop('ready')
  assert.equal(done.status, 0, done.out + done.err)
  for (const said of [next.why, done.out]) assert.ok(/the architecture reviewer .*not called again/.test(said) && said.includes(RECORD), said)
  // A commit of none of the paths a reviewer is called by calls it not again, whatever it is.
  specs(w, { [NOTES]: 'Another note.\n' }, 'docs(architecture): another note')
  ready(gated(w), 'a commit that touches no path of its')
  // A commit that answers no finding, after them: read, whatever it says.
  specs(w, { [RECORD]: '# D-009: Another choice\n' }, 'docs(architecture): another thought')
  calledAgain(w, gated(w), 'a commit that answers no finding')
})

test('ac124g: a fix of a medium or higher finding, whoever made it, or any change to the declaration calls the reviewer again', () => {
  const w = recorded('ac124g-medium', { spec: [{ ...low('a case missed'), severity: 'medium' }], architecture: [low('a word')] })
  const both = specs(w, { [RECORD]: '# D-009: A choice, whole\n' }, 'docs(architecture): the case and the word')
  // Its own medium finding next, then a high one, then a low one whose fix changes the declaration.
  calledAgain(w, answered(w, both, 'R1', 'R2'), "the spec reviewer's medium finding, a low one fixed beside it", [{ ...low('a rule broken'), severity: 'medium' }])
  const rule = specs(w, { [RECORD]: '# D-009: A choice, within the rule\n' }, 'docs(architecture): the rule')
  calledAgain(w, answered(w, rule, 'R3'), 'its own medium finding', [{ ...low('a rule still broken'), severity: 'high' }])
  // A high finding fixed owes the spec re-read too: both are due, so both start in one run.
  const still = specs(w, { [RECORD]: '# D-009: A choice, within every rule\n' }, 'docs(architecture): the rule again')
  assert.equal(answered(w, still, 'R4').step, 'review')
  answering(w.fake, 'architecture', [{ output: { findings: [low('a context unnamed')] } }])
  sideBySide(w, ['architecture', 'spec'])
  const named = specs(w, { [RECORD]: '# D-009: A choice, its context named\n', [TOML]: '[contexts]\n' }, 'docs(architecture): the context')
  calledAgain(w, answered(w, named, 'R5'), 'the declaration changed')
  assert.equal(nextOf(w).step, 'push', 'nothing found, nothing owed')
})
