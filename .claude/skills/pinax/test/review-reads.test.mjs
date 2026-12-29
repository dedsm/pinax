// The build loop's offline tests of what a reviewer's brief says of the change it reads, which it never prints, and of how
// the commits it names are found: `scripts/dev test .claude/skills/pinax/test/review-reads.test.mjs`, and every file of the
// folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, briefText, builtToGate, declaring, nextOf, reviewBy, reviewsBy, reviewsKept, specDir, world } from './harness.mjs'
import { patchesIn, readsIn, readsWhole } from './harness-brief.mjs'
import { gateNext } from './harness-next.mjs'
import { rebaseHere } from './harness-ci.mjs'

const LIB = 'crates/pinax-new/src/lib.rs'
const RECORD = 'docs/design/decisions/d-009-a-choice.md'
const finding = (severity) => ({ severity, title: 'a fault', where: `${LIB}:1`, why: 'y' })
const answered = (w, id, sha) => assert.equal(w.loop('review', 'answer', id, '--fixed', sha).status, 0)
const short = (shas) => shas.map((sha) => sha.slice(0, 12))
const named = (w, kind) => readsIn(briefText(w.records, kind)).map((c) => c.sha)
const headOf = (w) => w.sh(['git', 'rev-parse', 'HEAD'])
const last = (w, kind) => reviewsKept(w).flatMap((r) => r.reviews.map((v) => ({ ...v, head: r.head }))).filter((v) => v.kind === kind).sort((a, b) => a.at.localeCompare(b.at)).at(-1)

test('AC217b, AC217c: the reviewers of the round read the whole branch with git, the tests reviewer the tests commits red proved, the closing one those after the round, each found and recorded by the script', () => {
  const w = world('ac217b-story', { at: 'proven', story: declaring('high: it changes the gate') })
  const first = headOf(w)
  const second = w.commit({ 'tests/tests/b.rs': '#[test]\nfn more() { assert_eq!(1, 2) }\n' }, 'test(kernel): more')
  w.answers({ 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  // The code is written while the tests are read.
  w.commit({ [LIB]: 'pub fn new() {}\n', [RECORD]: '# D-009: A choice\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  reviewBy(w, w.records, 'tests', 't1')
  assert.deepEqual(named(w, 'tests'), short([first, second]))
  assert.deepEqual([last(w, 'tests').head, last(w, 'tests').commits], [second, [first, second]])
  assert.equal(w.loop('gate').status, 0)

  const round = ['general', 'docs', 'security', 'architecture']
  assert.deepEqual([...nextOf(w).kinds].sort(), [...round].sort())
  reviewsBy(w, Object.fromEntries(round.map((k) => [k, k === 'general' ? [finding('high')] : []])))
  const tip = headOf(w)
  for (const kind of round) {
    readsWhole(briefText(w.records, kind))
    assert.equal(last(w, kind).head, tip)
    assert.deepEqual(last(w, kind).commits, [first, second, tip], kind)
  }

  const fix = w.commit({ [LIB]: 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the fault')
  answered(w, 'R1', fix)
  const more = w.commit({ 'tests/tests/c.rs': '#[test]\nfn last() {}\n' }, 'test(new): a case')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  reviewBy(w, w.records, 'closing', 'c1')
  assert.deepEqual(named(w, 'closing'), short([fix, more]))
  assert.deepEqual([last(w, 'closing').head, last(w, 'closing').read], [more, [fix, more]])
})

test('AC217b: the closing reviewer with no commit after the round is told so, and is given none', () => {
  const w = world('ac217b-none', { at: 'gated' })
  reviewsBy(w, { general: [] })
  reviewBy(w, w.records, 'closing', 'c1')
  const text = briefText(w.records, 'closing')
  assert.deepEqual(readsIn(text), [])
  assert.match(text, /no commit came after/i)
  assert.deepEqual(last(w, 'closing').read, [])
})

test('AC217b: a brief of a change larger than any was printed holds none of it, code, tests, documents and lock file alike', () => {
  const w = world('ac217b-large', { at: 'tested' })
  const bulk = Array.from({ length: 4000 }, (_, i) => `bulk ${i} ${'.'.repeat(30)}`).join('\n')
  builtToGate(w, { [LIB]: 'pub fn new() {}\n', 'crates/pinax-new/src/a.rs': `${bulk}\n`, 'Cargo.lock': `${bulk}\n`, 'docs/guide.md': `${bulk}\n` })
  reviewsBy(w, { general: [], docs: [] })
  for (const kind of ['general', 'docs']) {
    const text = briefText(w.records, kind)
    readsWhole(text)
    assert.doesNotMatch(text, /bulk \d+ /)
  }
})

const specs = (w, files, subject) => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.'])
  return headOf(w)
}
const TOML = 'docs/design/architecture/architecture.toml'

test("AC217b, AC217c: in a change to the specs alone a reviewer reads the whole branch once, and again only the commits after its read, each named", () => {
  const w = world('ac217b-spec')
  const first = specs(w, { [TOML]: '[contexts]\n' }, 'docs(architecture): a context')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 's1')
  reviewBy(w, specDir(w), 'architecture', 'a1', [{ ...finding('medium'), where: `${TOML}:1` }])
  for (const kind of ['spec', 'architecture']) readsWhole(briefText(specDir(w), kind))
  const fix = specs(w, { [TOML]: '[contexts]\n[contexts.new]\n' }, 'docs(architecture): the context named')
  answered(w, 'R1', fix)
  assert.deepEqual(gateNext(w).kinds, ['architecture'])
  reviewBy(w, specDir(w), 'architecture', 'a2')
  assert.deepEqual(readsIn(briefText(specDir(w), 'architecture')).map((c) => c.sha), short([fix]))
  const kept = fs.readdirSync(specDir(w)).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)).map((n) => JSON.parse(fs.readFileSync(path.join(specDir(w), n), 'utf8')))
  const again = kept.find((r) => r.head === fix).reviews.find((v) => v.kind === 'architecture')
  assert.deepEqual([again.commits, again.read], [[first, fix], [fix]])
})

test('AC217b: the reader of a commit a rebase changed, the closing one or another, is named the commit it was and the commits of the base to the same files alone', () => {
  const nine = (changed = {}) => `${Array.from({ length: 9 }, (_, i) => changed[i + 1] || `line ${i + 1}`).join('\n')}\n`
  const onBase = (w, files, subject) => {
    w.land(files, subject)
    w.sh(['git', 'fetch', '-q', 'origin'])
    return w.sh(['git', 'rev-parse', 'origin/main'])
  }
  const story = world('ac217b-rebased', { at: 'gated', base: { 'crates/pinax-new/src/list.rs': nine() } })
  reviewsBy(story, { general: [finding('high')] })
  const was = story.commit({ 'crates/pinax-new/src/list.rs': nine({ 5: 'the story' }) }, 'fix(new): the fifth line')
  answered(story, 'R1', was)
  const list = (changed, subject) => onBase(story, { 'crates/pinax-new/src/list.rs': nine(changed) }, subject)
  const before = story.sh(['git', 'log', '-1', '--format=%H', 'origin/main', '--', 'crates/pinax-new/src/list.rs'])
  const beside = [list({ 2: 'another lane' }, 'feat(new): another lane'), list({ 1: 'a third lane', 2: 'another lane' }, 'feat(new): a third lane')]
  const apart = onBase(story, { 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): elsewhere')
  rebaseHere(story)
  gateNext(story)
  reviewBy(story, story.records, 'closing', 'c1')
  const reads = readsIn(briefText(story.records, 'closing'))
  assert.deepEqual(reads.map((c) => c.sha), short([headOf(story)]))
  for (const sha of [was, ...beside]) assert.ok(reads[0].said.includes(sha.slice(0, 12)), reads[0].said)
  for (const sha of [apart, before]) assert.ok(!reads[0].said.includes(sha.slice(0, 12)), 'nothing the base brought to other files, or held before')

  const NOTES = 'docs/design/architecture/notes.md'
  const spec = world('ac217b-spec-rebased')
  onBase(spec, { [NOTES]: nine() }, 'docs(architecture): notes')
  rebaseHere(spec)
  specs(spec, { 'docs/guide.md': '# Guide\n' }, 'docs(architecture): a guide')
  const mine = specs(spec, { [NOTES]: nine({ 5: 'the change' }) }, 'docs(architecture): the fifth line')
  gateNext(spec)
  reviewBy(spec, specDir(spec), 'spec', 's1')
  const theirs = onBase(spec, { [NOTES]: nine({ 2: 'another lane' }) }, 'docs(architecture): another lane')
  rebaseHere(spec)
  assert.deepEqual(gateNext(spec).kinds, ['spec'])
  reviewBy(spec, specDir(spec), 'spec', 's2')
  const [read, ...others] = readsIn(briefText(specDir(spec), 'spec'))
  assert.deepEqual([read.sha, others], [headOf(spec).slice(0, 12), []])
  for (const sha of [mine, theirs]) assert.ok(read.said.includes(sha.slice(0, 12)), read.said)
})

test('AC217c: no argument of review run names a commit', () => {
  const w = world('ac217c-argument', { at: 'gated' })
  const tip = headOf(w)
  for (const args of [[tip], ['general', tip], ['general', `HEAD~1..HEAD`]]) assert.equal(w.loop('review', 'run', ...args).status, 2, args.join(' '))
  assert.equal(reviewsKept(w).flatMap((r) => r.reviews).filter((v) => v.kind === 'general').length, 0)
})
