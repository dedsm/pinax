// The build loop's offline tests of a refactor (ST78): a story whose Refactor field says what it keeps and what it
// deletes changes no behaviour, so its tests, when it has any, pass on the code as it is and it has no red, and the
// gate holds it to the black-box tests and goldens already there. `scripts/dev test
// .claude/skills/pinax/test/refactor.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { EPIC, RED, atBase, briefText, epicJson, junit, nextOf, reviewBy, world } from './harness.mjs'

const REFACTOR = "keeps every page the store reads; deletes our own YAML parser for serde_yaml's"
const EPIC_REFACTOR = EPIC.replace('- **Contexts**: Kernel\n', `- **Contexts**: Kernel\n- **Refactor**: ${REFACTOR}\n`)
const DONE = EPIC_REFACTOR.replace('**Status**: open', '**Status**: done')
// A world whose story is a refactor, as the epic and its reader give it.
const refactoring = (name) => {
  const w = world(name, { epic: EPIC_REFACTOR })
  const said = epicJson()
  said.story.refactor = REFACTOR
  w.answers({ 'epic.json': said })
  return w
}

test('a refactor whose tests all pass on the code as it is has no red: red says so, and the build goes on to its gate', () => {
  const w = refactoring('refactor-no-red')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn keeps() {}\n' }, 'test(kernel): what the swap keeps')
  w.answers({ 'junit.xml': junit([['keeps']]), 'test.exit': '0' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
  assert.match(red.out, /refactor/)
  assert.match(red.out, /no red/)
  assert.doesNotMatch(red.out, /not red/)
  assert.equal(nextOf(w).step, 'build')
  w.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n', 'docs/design/epics/ep01-a.md': DONE }, 'refactor(kernel): the swap')
  assert.equal(nextOf(w).step, 'gate')
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.doesNotMatch(gate.out, /not proven red/)

  // A story that is no refactor, its tests passing as these do, is not red, as before.
  const plain = world('refactor-plain')
  assert.equal(plain.loop('brief', 'EP1', 'ST01').status, 0)
  plain.commit({ 'tests/tests/a.rs': '#[test]\nfn keeps() {}\n' }, 'test(kernel): the thing')
  plain.answers({ 'junit.xml': junit([['keeps']]), 'test.exit': '0' })
  const notRed = plain.loop('red')
  assert.equal(notRed.status, 1, notRed.out + notRed.err)
  assert.match(notRed.out, /not red: none failed/)
})

test('a refactor whose tests commit holds a failing test, a fix the swap makes, is red as any story', () => {
  const w = refactoring('refactor-red')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the fix the swap makes')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
  assert.match(red.out, /: red: 1 failed on an assertion/)
  assert.equal(nextOf(w).step, 'review-tests', 'a story with a red has its tests read before the build (D-028)')
})

test('a refactor with no tests commit goes from its code to its gate', () => {
  const w = refactoring('refactor-no-tests')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n', 'docs/design/epics/ep01-a.md': DONE }, 'refactor(kernel): the swap')
  assert.equal(nextOf(w).step, 'gate')
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
})

test('the gate refuses a refactor that edits or deletes a black-box test or a golden it did not add, naming each', () => {
  const w = refactoring('refactor-guard')
  atBase(w, {
    'tests/tests/kept.rs': '#[test]\nfn kept() {}\n',
    'tests/tests/gone.rs': '#[test]\nfn gone() {}\n',
    'tests/tests/same.rs': '#[test]\nfn same() {}\n',
    'tests/tests/grown.rs': '#[test]\nfn grown() {}\n',
    'tests/tests/back.rs': '#[test]\nfn back() { assert_eq!(1, 1) }\n',
    'tests/fixtures/golden/day.snap': 'day\n',
  })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  // Its tests commit adds a file and lines to one the base holds, removing none: a test of what the swap keeps.
  w.commit({ 'tests/tests/added.rs': '#[test]\nfn added() {}\n', 'tests/tests/grown.rs': '#[test]\nfn grown() {}\n#[test]\nfn more() {}\n' }, 'test(kernel): what the swap keeps')
  w.answers({ 'junit.xml': junit([['added'], ['more']]), 'test.exit': '0' })
  assert.equal(w.loop('red').status, 0)
  // A kept file deleted, then added back weaker: judged as it ends.
  w.sh(['git', 'rm', '-q', 'tests/tests/back.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'refactor(kernel): back goes', '-m', 'Why.', '-m', 'Story: ST01'])
  w.commit({ 'tests/tests/back.rs': '#[test]\nfn back() {}\n' }, 'refactor(kernel): back returns')
  w.sh(['git', 'rm', '-q', 'tests/tests/gone.rs'])
  w.commit(
    {
      'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n',
      'tests/tests/kept.rs': '#[test]\nfn kept() { assert!(true) }\n',
      'tests/fixtures/golden/day.snap': 'night\n',
      'tests/tests/added.rs': '#[test]\nfn added() { assert!(true) }\n',
      'docs/design/epics/ep01-a.md': DONE,
    },
    'refactor(kernel): the swap',
  )
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  const refused = gate.out.split('\n').filter((l) => /^ {2}- /.test(l) && /refactor/.test(l)).join('\n')
  for (const p of ['tests/tests/kept.rs', 'tests/tests/gone.rs', 'tests/tests/back.rs', 'tests/fixtures/golden/day.snap']) assert.ok(refused.includes(p), `${p} named: ${gate.out}`)
  for (const p of ['tests/tests/added.rs', 'tests/tests/same.rs', 'tests/tests/grown.rs']) assert.ok(!refused.includes(p), `${p} not named: ${gate.out}`)
  assert.match(gate.out, /added lines to, removing none: tests\/tests\/grown\.rs/, 'a test file grown by lines alone named for the reviewer')

  // A story that is no refactor may change a black-box test it did not add; the gate lists it for the reviewer.
  const plain = world('refactor-guard-plain')
  atBase(plain, { 'tests/tests/kept.rs': '#[test]\nfn kept() {}\n' })
  assert.equal(plain.loop('brief', 'EP1', 'ST01').status, 0)
  plain.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  plain.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(plain.loop('red').status, 0)
  plain.answers({ 'test.exit': '0' })
  plain.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'tests/tests/kept.rs': '#[test]\nfn kept() { assert!(true) }\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  const passed = plain.loop('gate')
  assert.equal(passed.status, 0, passed.out + passed.err)
})

test('the brief and the general reviewer name a refactor with what it keeps and deletes', () => {
  const w = refactoring('refactor-briefs')
  const brief = w.loop('brief', 'EP1', 'ST01')
  assert.equal(brief.status, 0, brief.err)
  assert.match(brief.out, new RegExp(`^refactor: ${REFACTOR.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}`, 'm'))
  w.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n', 'docs/design/epics/ep01-a.md': DONE }, 'refactor(kernel): the swap')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = briefText(w.records, 'general').replace(/\s+/g, ' ')
  assert.match(said, /a refactor/i)
  assert.ok(said.includes(REFACTOR), `the deletion its field names: ${said}`)
  assert.match(said, /deletion[^.]*against the diff/, 'checked against the diff')
  // A structural change alone is judged by the same line (P30): reshaped as the field says, nothing published moved.
  assert.ok(said.includes('for a structural change the code reshaped as the field says') && said.includes('nothing published'), said)
  // No tests reviewer read a refactor with no red: the general reviewer maps the criteria itself (D-028).
  assert.match(said, /Then map each clause of each criterion below/)
  assert.doesNotMatch(said, /the tests reviewer judged the tests/)
})

test("a refactor with no tests commit keeps its general review, before a rebase and after one that leaves its patch as it was (ST82's fault)", () => {
  const w = refactoring('refactor-reviewed')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n', 'docs/design/epics/ep01-a.md': DONE }, 'refactor(kernel): the swap')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'audit', 'au1')
  let next = nextOf(w)
  assert.equal(next.step, 'push', `its code commit's review is no tests review: ${next.why}`)
  // Another lane lands; the refactor is rebased onto it, its one commit's patch unchanged.
  w.land({ 'crates/pinax-pages/src/lib.rs': 'pub fn pages() {}\n' }, 'feat(pages): another lane')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  assert.equal(w.loop('gate').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', `its review stands through the rebase: ${next.why}`)
})
