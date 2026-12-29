// The build loop's offline tests of when the architecture reviewer is called, at its first review and again after a
// fix: `scripts/dev test .claude/skills/pinax/test/review-architecture.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { EPIC, world, RED, reviewBy, reviewsBy, nextOf, specDir, builtToGate, briefText } from './harness.mjs'
import { patchesIn } from './harness-brief.mjs'
import { claudeCalls } from './harness-claude.mjs'
import { gateNext, nextIn, stepNext } from './harness-next.mjs'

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
  let next = nextIn(reviewsBy(w, { general: [], docs: [] }))
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  reviewBy(w, w.records, 'architecture', 'a1')
  const { argv } = claudeCalls(w.fake).find((c) => c.kind === 'architecture')
  assert.equal(argv[argv.indexOf('--model') + 1], 'opus')
  const said = briefText(w.records, 'architecture')
  assert.match(said, /rules 1 to 5/)
  assert.match(said, /decision record/)
  assert.match(said, /generated/)
  // Last before ready, the closing read.
  assert.deepEqual(nextOf(w).kinds, ['closing'])
  next = nextIn(reviewBy(w, w.records, 'closing', 'c1'))
  assert.equal(next.step, 'push', next.why)
})

test('a change to the specs alone that touches the declaration needs the architecture reviewer too', () => {
  const w = world('architecture-spec')
  const toml = 'docs/design/architecture/architecture.toml'
  w.write(toml, '[contexts]\n')
  w.sh(['git', 'add', toml])
  w.sh(['git', 'commit', '-q', '-m', 'docs(architecture): a context', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  let next = nextIn(reviewBy(w, specDir(w), 'spec', 'sp1'))
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  next = nextIn(reviewBy(w, specDir(w), 'architecture', 'ar1'))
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
    const after = nextIn(reviewBy(w, w.records, kind, `a${++n}`))
    const said = briefText(w.records, kind)
    assert.match(said, /rules 1 to 5/, file)
    const patch = patchesIn(w, said)
    assert.ok(patch.includes(`diff --git a/${file} b/${file}`), `${file}: its commit`)
    assert.doesNotMatch(patch, /^diff --git a\/tests\/tests\/a\.rs/m, `${file}: nothing before it`)
    assert.ok(after.step !== 'review', `${file}: read once`)
  }
})

test('a change to the specs alone calls the architecture reviewer again when a fix after its review changes the declaration', () => {
  const w = world('architecture-spec-again')
  w.write(TOML, '[contexts]\n')
  w.sh(['git', 'add', TOML])
  w.sh(['git', 'commit', '-q', '-m', 'docs(architecture): a context', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  let next = nextIn(reviewBy(w, specDir(w), 'spec', 'sp1'))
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
  next = stepNext(w, 0, 'review', 'answer', 'R1', '--fixed', fix)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  next = nextIn(reviewBy(w, specDir(w), 'architecture', 'ar2'))
  assert.equal(next.step, 'push', next.why)
  const said = briefText(specDir(w), 'architecture')
  const patch = patchesIn(w, said)
  assert.match(patch, /^\+\[contexts\.new\]$/m, 'the fix')
  assert.doesNotMatch(patch, /^\+\[contexts\]$/m, 'nothing before its last review')
  assert.match(said, /R1 \(low\) the context unnamed[^\n]*fixed in/, 'the findings so far, with their answers')
})

test('a decision record calls the architecture reviewer at its first review', () => {
  const w = world('architecture-decision', { at: 'tested' })
  const record = 'docs/design/decisions/d-009-a-choice.md'
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [record]: '# D-009: A choice\n' })
  const next = nextIn(reviewsBy(w, { general: [], docs: [] }))
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  reviewBy(w, w.records, 'architecture', 'a1')
  assert.match(briefText(w.records, 'architecture'), /decision record/)
})
