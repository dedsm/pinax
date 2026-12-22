// The build loop's offline tests of when the architecture reviewer is called, at its first review and again after a
// fix: `scripts/dev test .claude/skills/pinax/test/review-architecture.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { test } from 'node:test'
import { EPIC, world, RED, briefOf, reviewBy, nextOf, specDir, builtToGate, briefText } from './harness.mjs'

test("a story's change to the declaration or its check needs the architecture reviewer before it is ready", () => {
  const w = world('architecture')
  const toml = 'docs/design/architecture/architecture.toml'
  // Before the code no path calls a reviewer: the diff's paths call the architecture reviewer once they change.
  const brief = JSON.parse(w.loop('brief', 'EP1', 'ST01', '--json').out)
  assert.ok(!brief.models.reviewers.some((r) => r.kind === 'architecture'), JSON.stringify(brief.models.reviewers))
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  reviewBy(w, w.records, 'tests', 't1')
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [toml]: '[contexts]\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'docs', 'd1')
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  assert.equal(w.loop('ready').status, 1, 'not ready before the architecture review')
  const made = JSON.parse(w.loop('review', 'brief', 'architecture', '--json').out)
  assert.equal(made.model, 'opus')
  const said = fs.readFileSync(briefOf(w.records, 'architecture'), 'utf8')
  assert.match(said, /rules 1 to 5/)
  assert.match(said, /decision record/)
  assert.match(said, /generated/)
  w.reviewer('a1', briefOf(w.records, 'architecture'), [])
  assert.equal(w.loop('review', 'record', 'architecture', 'a1').status, 0)
  // Last before ready, the audit (D-030).
  next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /audit/)
  reviewBy(w, w.records, 'audit', 'au1')
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
})

test('a change to the specs alone that touches the declaration needs the architecture reviewer too', () => {
  const w = world('architecture-spec')
  const toml = 'docs/design/architecture/architecture.toml'
  w.write(toml, '[contexts]\n')
  w.sh(['git', 'add', toml])
  w.sh(['git', 'commit', '-q', '-m', 'docs(architecture): a context', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  reviewBy(w, specDir(w), 'architecture', 'ar1')
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
})

const TOML = 'docs/design/architecture/architecture.toml'

test('once the architecture reviewer has read a change, a fix that changes the declaration, its check or a decision record calls it again on the fixes since', () => {
  const w = world('architecture-again', { at: 'tested' })
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [TOML]: '[contexts]\n' })
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  reviewBy(w, w.records, 'docs', 'd1')
  reviewBy(w, w.records, 'architecture', 'a1')
  // A fix of the code alone calls no one again.
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  // A fix of the code alone calls the reviewer of the fixes, a low finding's too (D-030), and the architecture reviewer
  // not again.
  let next = nextOf(w)
  assert.equal(next.step, 'review-fix', next.why)
  assert.match(next.why, /a finding was fixed/)
  reviewBy(w, w.records, 'fix', 'f1')
  reviewBy(w, w.records, 'audit', 'au1')
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)

  let n = 1
  for (const [file, text] of [
    [TOML, '[contexts]\n[contexts.new]\n'],
    ['tools/archcheck/src/main.rs', 'fn main() {}\n'],
    ['docs/design/decisions/d-009-a-choice.md', '# D-009: A choice\n'],
  ]) {
    w.commit({ [file]: text }, `fix(new): ${file}`)
    assert.equal(w.loop('gate').status, 0)
    next = nextOf(w)
    assert.equal(next.step, 'review', `${file}: ${next.why}`)
    assert.match(next.why, /architecture/, file)
    assert.equal(w.loop('ready').status, 1, `${file}: not ready before the architecture reviewer reads the fix`)
    assert.equal(w.loop('review', 'brief', 'architecture').status, 0)
    const said = briefText(w.records, 'architecture')
    assert.ok(said.includes(`diff --git a/${file} b/${file}`), `${file}: the fix's diff`)
    assert.doesNotMatch(said, /^diff --git a\/tests\/tests\/a\.rs/m, `${file}: nothing before its last review`)
    w.reviewer(`a${++n}`, briefOf(w.records, 'architecture'), [])
    assert.equal(w.loop('review', 'record', 'architecture', `a${n}`).status, 0)
    // The reviewer of the fixes read R1's fix once: a later commit that fixes no finding calls it not again; the audit
    // reads the trail since its last read (D-030).
    next = nextOf(w)
    assert.equal(next.step, 'review', `${file}: ${next.why}`)
    assert.match(next.why, /the audit read the trail up to/, file)
    reviewBy(w, w.records, 'audit', `au${n}`)
    next = nextOf(w)
    assert.equal(next.step, 'push', `${file}: ${next.why}`)
  }
})

test('a change to the specs alone calls the architecture reviewer again when a fix after its review changes the declaration', () => {
  const w = world('architecture-spec-again')
  w.write(TOML, '[contexts]\n')
  w.sh(['git', 'add', TOML])
  w.sh(['git', 'commit', '-q', '-m', 'docs(architecture): a context', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  reviewBy(w, specDir(w), 'architecture', 'ar1', [{ severity: 'low', title: 'the context unnamed', where: `${TOML}:1`, why: 'y' }])
  w.write(TOML, '[contexts]\n[contexts.new]\n')
  w.sh(['git', 'add', TOML])
  w.sh(['git', 'commit', '-q', '-m', 'docs(architecture): the context named', '-m', 'Why.'])
  const fix = w.sh(['git', 'rev-parse', 'HEAD'])
  assert.equal(w.loop('gate').status, 0)
  // The round of fixes answered first, then one re-read of it.
  next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  assert.equal(w.loop('ready').status, 1, 'not ready before the architecture reviewer reads the fix')
  assert.equal(w.loop('review', 'brief', 'architecture').status, 0)
  const said = briefText(specDir(w), 'architecture')
  assert.match(said, /^\+\[contexts\.new\]$/m, "the fix's diff")
  assert.doesNotMatch(said, /^\+\[contexts\]$/m, 'nothing before its last review')
  assert.match(said, /R1 \(low\) the context unnamed[^\n]*fixed in/, 'the findings so far, with their answers')
  w.reviewer('ar2', briefOf(specDir(w), 'architecture'), [])
  assert.equal(w.loop('review', 'record', 'architecture', 'ar2').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
})

test('a decision record calls the architecture reviewer at its first review', () => {
  const w = world('architecture-decision', { at: 'tested' })
  const record = 'docs/design/decisions/d-009-a-choice.md'
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [record]: '# D-009: A choice\n' })
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'docs', 'd1')
  const next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  assert.equal(w.loop('review', 'brief', 'architecture').status, 0)
  assert.match(briefText(w.records, 'architecture'), /decision record/)
})
