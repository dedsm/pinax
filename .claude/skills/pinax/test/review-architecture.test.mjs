// The build loop's offline tests of when the architecture reviewer is called, at its first review and again after a
// fix: `scripts/dev test .claude/skills/pinax/test/review-architecture.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { test } from 'node:test'
import { EPIC, world, RED, briefOf, reviewBy, reviewsBy, nextOf, specDir, builtToGate, briefText } from './harness.mjs'
import { gateNext, nextIn } from './harness-next.mjs'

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
  reviewsBy(w, { general: [], docs: [] })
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
  // Last before ready, the closing read.
  assert.deepEqual(nextOf(w).kinds, ['closing'])
  reviewBy(w, w.records, 'closing', 'c1')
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

test('AC150l: once the closing read is made, a commit that changes the declaration, its check or a decision record is read by the architecture reviewer or, when it is code, by the closing reviewer asked the same', () => {
  const w = world('architecture-again', { at: 'tested' })
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [TOML]: '[contexts]\n' })
  reviewsBy(w, { general: [], docs: [], architecture: [] })
  reviewBy(w, w.records, 'closing', 'c1')
  let n = 1
  for (const [file, text, kind] of [
    [TOML, '[contexts]\n[contexts.new]\n', 'architecture'],
    ['tools/archcheck/src/main.rs', 'fn main() {}\n', 'closing'],
    ['docs/design/decisions/d-009-a-choice.md', '# D-009: A choice\n', 'architecture'],
  ]) {
    w.commit({ [file]: text }, `fix(new): ${file}`)
    const next = gateNext(w)
    assert.deepEqual(next.kinds, [kind], `${file}: ${next.why}`)
    assert.equal(w.loop('ready').status, 1, `${file}: not ready before it is read`)
    const after = nextIn(reviewBy(w, w.records, kind, `a${++n}`))
    const said = briefText(w.records, kind)
    assert.match(said, /rules 1 to 5/, file)
    assert.ok(said.includes(`diff --git a/${file} b/${file}`), `${file}: its diff`)
    assert.doesNotMatch(said, /^diff --git a\/tests\/tests\/a\.rs/m, `${file}: nothing before it`)
    assert.ok(after.step !== 'review', `${file}: read once`)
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
  reviewsBy(w, { general: [], docs: [] })
  const next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  assert.equal(w.loop('review', 'brief', 'architecture').status, 0)
  assert.match(briefText(w.records, 'architecture'), /decision record/)
})
