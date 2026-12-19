// The build loop's offline tests of review-diff: `scripts/dev test .claude/skills/pinax/test/review-diff.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { STORY, world, RED, briefOf, reviewBy, nextOf, specDir, LOW, builtToGate, bulk, porting, builderFacts, briefText } from './harness.mjs'

test("each reviewer's brief inlines the diff of the range it reviews: the whole change, the tests commit, the fixes", () => {
  // At high risk, a reviewer of the tests commit reads its diff alone.
  const w = world('diff-ranges', { story: STORY.replace(LOW, '**Risk**: high: it changes the gate') })
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(nextOf(w).step, 'review-tests')
  assert.equal(w.loop('review', 'brief', 'tests').status, 0)
  let said = briefText(w.records, 'tests')
  assert.match(said, /^diff --git a\/tests\/tests\/a\.rs b\/tests\/tests\/a\.rs$/m, "the tests commit's diff")
  assert.match(said, /^\+fn works\(\) \{ assert_eq!\(1, 2\) \}$/m)
  reviewBy(w, w.records, 'tests', 't1')

  // The general reviewer reads the whole change.
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/stories/s01-a.md': STORY.replace(LOW, '**Risk**: high: it changes the gate').replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  said = briefText(w.records, 'general')
  assert.match(said, /^diff --git a\/crates\/pinax-new\/src\/lib\.rs b\/crates\/pinax-new\/src\/lib\.rs$/m, "the code's diff")
  assert.match(said, /^\+pub fn new\(\) \{\}$/m)
  assert.match(said, /^diff --git a\/tests\/tests\/a\.rs b\/tests\/tests\/a\.rs$/m, "and the tests'")
  w.reviewer('g1', briefOf(w.records, 'general'), [{ severity: 'high', title: 'a fault', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 0)
  if (nextOf(w).step === 'review') reviewBy(w, w.records, 'security', 's1')

  // The reviewer of the fixes reads the fixes since the last review alone.
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the fault')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  assert.equal(nextOf(w).step, 'review-fix')
  assert.equal(w.loop('review', 'brief', 'fix').status, 0)
  said = briefText(w.records, 'fix')
  assert.match(said, /^\+pub fn new\(\) -> u8 \{$/m, "the fix's diff")
  assert.doesNotMatch(said, /^diff --git a\/tests\/tests\/a\.rs/m, 'nothing before the last review')
})

test("a spec reviewer's brief inlines the change's diff", () => {
  const w = world('diff-spec')
  w.write('docs/design/stories/s01-a.md', `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'spec').status, 0)
  const said = briefText(specDir(w), 'spec')
  assert.match(said, /^diff --git a\/docs\/design\/stories\/s01-a\.md b\/docs\/design\/stories\/s01-a\.md$/m)
  assert.match(said, /^\+A clearer line\.$/m)
})

test("a reviewer's diff is bounded as the facts are: a file's cut at 32 KB and past 96 KB left out, each named with the git diff that shows the rest", () => {
  const w = world('diff-bounds')
  const big = { 'crates/pinax-new/src/a.rs': bulk(1000, 'a'), 'crates/pinax-new/src/b.rs': bulk(1000, 'b'), 'crates/pinax-new/src/c.rs': bulk(1000, 'c'), 'crates/pinax-new/src/d.rs': bulk(1000, 'd'), 'crates/pinax-new/src/e.rs': bulk(1000, 'e') }
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', ...big })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = briefText(w.records, 'general')
  const range = '[0-9a-f]{40}\\.\\.[0-9a-f]{40}'
  assert.match(said, /^\+a 00001 /m, 'the first file given')
  assert.doesNotMatch(said, /^\+a 01000 /m, 'to its first 32 KB')
  assert.match(said, new RegExp(`crates/pinax-new/src/a\\.rs[^\\n]*cut[^\\n]*\`git diff ${range} -- crates/pinax-new/src/a\\.rs\``), 'the cut file named with the git diff that shows the rest')
  // a.rs, b.rs and c.rs cut at 32 KB each; d.rs given what is left of 96 KB; e.rs past it.
  assert.doesNotMatch(said, /^\+d 00100 /m, 'the whole bounded at 96 KB')
  assert.doesNotMatch(said, /^\+e 00001 /m, 'a file past 96 KB is left out')
  assert.match(said, new RegExp(`crates/pinax-new/src/e\\.rs[^\\n]*left out[^\\n]*\`git diff ${range} -- crates/pinax-new/src/e\\.rs\``), 'and named with the git diff that shows it')
  assert.match(said, new RegExp(`tests/tests/a\\.rs[^\\n]*\`git diff ${range} -- tests/tests/a\\.rs\``), 'every file after it too')
  for (const f of ['b', 'c', 'd']) {
    assert.match(said, new RegExp(`crates/pinax-new/src/${f}\\.rs[^\\n]*(?:cut|left out)[^\\n]*\`git diff ${range} -- crates/pinax-new/src/${f}\\.rs\``), `${f}.rs, cut or left out, named with its git diff`)
  }
  // The whole is the brief: what it says before the diff counts, and so does every line of the diff.
  const named = said.split('\n').filter((l) => /^- `[^`]+`: (?:cut|left out)/.test(l))
  const bytes = Buffer.byteLength(said.split('\n## Your answer')[0]) - named.reduce((n, l) => n + Buffer.byteLength(l) + 1, 0)
  assert.ok(bytes <= 98304 + 256, `the brief up to its diff's end stays within 96 KB: ${bytes}`)
})

test('a file whose first line alone passes 32 KB is named for that, and the files after it are still given', () => {
  const files = ['crates/pinax-kernel/src/long.rs', 'crates/pinax-kernel/src/lib.rs']
  const w = porting('facts-long-line', files, { texts: { [files[0]]: `${'x'.repeat(40000)}\n` } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /crates\/pinax-kernel\/src\/long\.rs[^\n]*left out[^\n]*first line alone passes 32768 bytes/, 'named for its long line')
  assert.doesNotMatch(facts, /reached 98304 bytes/, 'not for a total it never reached')
  assert.match(facts, /^ +1\tpub fn kernel\(\) \{\}$/m, 'the file after it still given')
})
