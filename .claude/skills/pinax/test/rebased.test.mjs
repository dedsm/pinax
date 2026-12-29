// The build loop's offline tests of a commit whose patch a rebase changed: it keeps its red, its tests review and the
// answers that name it, and the closing reviewer reads what the rebase made of it: `scripts/dev test
// .claude/skills/pinax/test/rebased.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { EPIC, briefText, builtToGate, nextOf, reviewBy, reviewsBy, world } from './harness.mjs'
import { patchesIn, readsIn } from './harness-brief.mjs'
import { gateNext, nextIn } from './harness-next.mjs'
import { claudeCalls } from './harness-claude.mjs'
import { rebaseHere } from './harness-ci.mjs'

const SHARED = 'crates/pinax-new/src/list.rs'
const WORK = 'crates/pinax-new/src/work.rs'
const HELPERS = 'tests/tests/helpers.rs'
const nine = (changed = {}) => `${Array.from({ length: 9 }, (_, i) => changed[i + 1] || `line ${i + 1}`).join('\n')}\n`
const finding = (severity, title) => ({ severity, title, where: `${SHARED}:1`, why: 'y' })
const answered = (w, id, sha) => assert.equal(w.loop('review', 'answer', id, '--fixed', sha).status, 0)
const patchOf = (w, sha) => w.sh(['bash', '-c', `git show ${sha} | git patch-id --stable | cut -d' ' -f1`])
const readers = (w) => claudeCalls(w.fake).map((c) => c.kind)

test('AC159k: a rebase that changed the patch of the tests, of the code and of a fix calls neither red nor the tests reviewer, and asks no answer again: the closing reviewer reads what it made of each', () => {
  const w = world('ac159k-merged', { at: 'tested', base: { [SHARED]: nine(), [HELPERS]: nine(), [WORK]: nine() } })
  // A second tests commit, proved with the first, beside a file another lane changes too.
  const early = w.commit({ [HELPERS]: nine({ 5: 'a helper' }) }, 'test(new): a helper')
  w.answers({ 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  reviewBy(w, w.records, 'tests', 't2')
  builtToGate(Object.assign(w, { stage: 'tested' }), { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [WORK]: nine({ 5: 'the code' }) })
  const thing = w.sh(['git', 'rev-parse', 'HEAD'])
  reviewsBy(w, { general: [finding('high', 'the fifth line')] })
  const fix = w.commit({ [SHARED]: nine({ 5: 'the story' }) }, 'fix(new): the fifth line')
  answered(w, 'R1', fix)
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  const was = [early, thing, fix]
  const before = was.map((sha) => patchOf(w, sha))
  w.land({ [SHARED]: nine({ 2: 'another lane' }), [HELPERS]: nine({ 2: 'another lane' }), [WORK]: nine({ 2: 'another lane' }) }, 'feat(new): another lane')
  rebaseHere(w)
  const now = ['a helper', 'the thing$', 'the fifth line'].map((subject) => w.sh(['git', 'log', '-1', '--format=%H', `--grep=${subject}`]))
  assert.ok(now.every((sha, i) => patchOf(w, sha) !== before[i]), 'the rebase changed each patch')
  const next = nextOf(w)
  assert.equal(next.step, 'gate', next.why)
  const runs = readers(w)
  const due = gateNext(w)
  assert.deepEqual([due.step, due.kinds], ['review', ['closing']], due.why)
  assert.deepEqual(readers(w), runs)
  const said = reviewBy(w, w.records, 'closing', 'c1')
  const text = briefText(w.records, 'closing')
  assert.match(text, /rebase/i)
  for (const sha of [...now, ...was]) assert.ok(text.includes(sha.slice(0, 12)), `${sha} as it was and as it is: ${text}`)
  const theirs = w.sh(['git', 'log', '-1', '--format=%h', '--abbrev=12', 'origin/main'])
  for (const read of readsIn(text)) assert.ok(read.said.includes(theirs), `what the base brought to the same files: ${read.said}`)
  assert.notEqual(nextIn(said).step, 'review', 'one read')
})

test('AC159k: a tests commit and a code commit whose conflicts are settled by hand before the closing read keep their red and the tests review, and that one read is given both sides of each', () => {
  const w = world('ac159k-by-hand', { at: 'tested', base: { [WORK]: nine() } })
  builtToGate(Object.assign(w, { stage: 'tested' }), { [WORK]: nine({ 5: 'the code' }) })
  reviewsBy(w, { general: [] })
  const tests = 'tests/tests/a.rs'
  w.land({ [WORK]: nine({ 5: 'another lane' }), [tests]: '#[test]\nfn theirs() {}\n' }, 'feat(new): the same lines')
  const was = ['HEAD~1', 'HEAD'].map((at) => w.sh(['git', 'rev-parse', at]))
  const settle = (file, text) => {
    w.write(file, text)
    w.sh(['git', 'add', file])
  }
  const goOn = () => w.sh(['git', '-c', 'core.editor=true', 'rebase', '--continue'])
  assert.throws(() => rebaseHere(w), 'both add the test file')
  settle(tests, '#[test]\nfn theirs() {}\n#[test]\nfn works() { assert_eq!(1, 2) }\n')
  assert.throws(goOn, 'both change one line')
  settle(WORK, nine({ 5: 'another lane and the code' }))
  goOn()
  const theirs = w.sh(['git', 'log', '-1', '--format=%h', '--abbrev=12', 'origin/main'])
  const runs = readers(w)
  const next = nextOf(w)
  assert.equal(next.step, 'gate', next.why)
  const due = gateNext(w)
  assert.deepEqual([due.step, due.kinds], ['review', ['closing']], due.why)
  assert.deepEqual(readers(w), runs)
  const said = reviewBy(w, w.records, 'closing', 'c1')
  const text = briefText(w.records, 'closing')
  assert.match(text, /both sides/)
  assert.deepEqual(readsIn(text).map((c) => c.sha), was.map((_, i) => w.sh(['git', 'log', '-1', '--format=%h', '--abbrev=12', `HEAD~${was.length - 1 - i}`])))
  for (const [i, sha] of was.entries()) for (const side of [sha.slice(0, 12), theirs]) assert.ok(readsIn(text)[i].said.includes(side), `${side}: ${text}`)
  assert.notEqual(nextIn(said).step, 'review', 'one read')
})

test('AC159k: a conflict settled by hand after the closing read has that commit read alone, against both sides', () => {
  const w = world('ac159k-conflict', { at: 'gated', base: { [SHARED]: nine() } })
  reviewsBy(w, { general: [finding('high', 'the fifth line')] })
  const fix = w.commit({ [SHARED]: nine({ 5: 'the story' }) }, 'fix(new): the fifth line')
  answered(w, 'R1', fix)
  gateNext(w)
  reviewBy(w, w.records, 'closing', 'c1')
  w.land({ [SHARED]: nine({ 5: 'another lane' }) }, 'feat(new): the same line')
  assert.throws(() => rebaseHere(w), 'both change one line')
  w.write(SHARED, nine({ 5: 'another lane and the story' }))
  w.sh(['git', 'add', SHARED])
  w.sh(['git', '-c', 'core.editor=true', 'rebase', '--continue'])
  const due = gateNext(w)
  assert.deepEqual([due.step, due.kinds], ['review', ['closing']], due.why)
  assert.ok(due.why.includes(w.sh(['git', 'rev-parse', 'HEAD']).slice(0, 12)), due.why)
  const said = reviewBy(w, w.records, 'closing', 'c2')
  const text = briefText(w.records, 'closing')
  assert.match(text, /both sides/)
  const [read, ...others] = readsIn(text)
  assert.deepEqual(others, [], 'nothing a rebase left as it was')
  assert.match(patchesIn(w, text), /^\+another lane and the story$/m)
  assert.ok(read.said.includes(fix.slice(0, 12)), 'its own side')
  assert.ok(read.said.includes(w.sh(['git', 'log', '-1', '--format=%h', '--abbrev=12', 'origin/main'])), "the base's side")
  assert.notEqual(nextIn(said).step, 'review')
})

test('AC159k: a commit amended where it stands is no rebase of itself: its answer is asked again', () => {
  const w = world('ac159k-amended', { at: 'gated', base: { [SHARED]: nine() } })
  reviewsBy(w, { general: [finding('high', 'the fifth line')] })
  answered(w, 'R1', w.commit({ [SHARED]: nine({ 5: 'the story' }) }, 'fix(new): the fifth line'))
  w.write(SHARED, nine({ 6: 'another thing' }))
  w.sh(['git', 'commit', '-q', '-a', '--amend', '--no-edit'])
  const next = gateNext(w)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, /stale[^\n]*R1/)
})

test('AC159k: a conflict settled by hand once the change was sent is read by the closing reviewer before the same command merges it', () => {
  const lib = 'crates/pinax-new/src/lib.rs'
  const w = world('ac159k-sent', { at: 'pushed', config: (c) => Object.assign(c.ci, { timeout: 120, poll: 1 }) })
  w.land({ [lib]: 'pub fn theirs() {}\n' }, 'feat(new): the same file')
  assert.throws(() => rebaseHere(w), 'both add the file')
  w.write(lib, 'pub fn theirs() {}\npub fn new() {}\n')
  w.sh(['git', 'add', lib])
  w.sh(['git', '-c', 'core.editor=true', 'rebase', '--continue'])
  gateNext(w)
  const before = readers(w).length
  const done = w.loop('send')
  assert.equal(done.status, 0, done.out + done.err)
  assert.match(done.out, /merged pull request/)
  assert.deepEqual(readers(w).slice(before), ['closing'])
  assert.match(briefText(w.records, 'closing'), /both sides/)
})

test('AC159k: a tests commit a rebase changed before any other reviewer read it is still told to the closing one, against both sides', () => {
  const tests = 'tests/tests/a.rs'
  const w = world('ac159k-before-round', { at: 'tested' })
  const proved = w.sh(['git', 'rev-parse', 'HEAD'])
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  w.land({ [tests]: '#[test]\nfn theirs() {}\n' }, 'feat(new): the same file')
  assert.throws(() => rebaseHere(w), 'both add the test file')
  w.write(tests, '#[test]\nfn theirs() {}\n#[test]\nfn works() {}\n')
  w.sh(['git', 'add', tests])
  w.sh(['git', '-c', 'core.editor=true', 'rebase', '--continue'])
  gateNext(w)
  reviewsBy(w, { general: [] })
  assert.deepEqual(nextOf(w).kinds, ['closing'])
  reviewBy(w, w.records, 'closing', 'c1')
  const text = briefText(w.records, 'closing')
  assert.match(text, /both sides/)
  assert.ok(readsIn(text)[0].said.includes(proved.slice(0, 12)), 'what red proved')
})

test('AC159k: a tests commit amended by hand after a rebase is not what red proved', () => {
  const w = world('ac159k-amended-later', { at: 'proven' })
  w.land({ 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): another lane')
  rebaseHere(w)
  assert.equal(nextOf(w).step, 'review-tests', 'the rebase alone keeps it')
  w.write('tests/tests/a.rs', '#[test]\nfn works() {}\n')
  w.sh(['git', 'commit', '-q', '-a', '--amend', '--no-edit'])
  assert.equal(nextOf(w).step, 'red')
})
