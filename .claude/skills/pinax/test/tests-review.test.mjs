// The build loop's offline tests of the tests review on every story with a red, red's criteria and the gate's added
// dependencies (D-028): `scripts/dev test .claude/skills/pinax/test/tests-review.test.mjs`, and every file of the folder
// in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { RED, epicJson, junit, world, storied, atBase, builtToGate, reviewBy, nextOf, briefText } from './harness.mjs'

const flat = (s) => s.replace(/\s+/g, ' ')
const tested = (w) => {
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
}

test("a story with a red has its tests read before the build at low risk too, on Opus, asked for a wrong implementation that passes and the glossary's cases", () => {
  const w = storied('tests-review-brief', { commands: ['q'] })
  const brief = JSON.parse(w.loop('brief', 'EP1', 'ST01', '--json').out)
  assert.equal(brief.risk.level, 'low')
  assert.ok(brief.models.reviewers.some((r) => r.kind === 'tests' && r.model === 'opus'), JSON.stringify(brief.models.reviewers))
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n#[test]\nfn kept() {}\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': junit([['ac1_works', 'assertion `left == right` failed'], ['kept', null]]), 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  const next = nextOf(w)
  assert.equal(next.step, 'review-tests', next.why)
  assert.equal(next.run, `node .claude/skills/pinax/loop/loop.mjs review run`)
  const made = JSON.parse(w.loop('review', 'brief', 'tests', '--json').out)
  assert.equal(made.model, 'opus')
  const text = flat(briefText(w.records, 'tests'))
  assert.match(text, /name a wrong implementation that would pass these tests/)
  assert.match(text, /for each command on the story's Commands line, read the glossary's entry/)
  assert.match(text, /assert the published language alone/)
  assert.match(text, /- AC1: failed at red: pinax-spec::a::ac1_works\./, "each criterion with the tests named for it that failed")
  assert.match(text, /- Already passing at red: pinax-spec::a::kept\./, 'the passing tests by name')
  assert.match(text, /- The glossary and its entries of the story's commands: /)
  assert.doesNotMatch(text, /brain/i)
  assert.doesNotMatch(text, /AC2:/, 'the criteria naming the story alone')
})

test('the tests review is answered before the build: a fix in a tests-only commit is proven red again, a rejected high finding stops for David', () => {
  const w = world('tests-review-answer')
  tested(w)
  reviewBy(w, w.records, 'tests', 't1', [{ severity: 'medium', title: 'a wrong one passes', where: 'tests/tests/a.rs:2', why: 'an implementation that prints 1 always passes' }])
  let next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, /tests review's findings open: R1/)
  assert.match(next.run, /review answer R1/)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n#[test]\nfn ac1_other() { assert_eq!(2, 3) }\n' }, 'test(kernel): a second case')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', 'HEAD').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'red', next.why)
  assert.match(next.why, /changed the tests since red proved/)
  assert.equal(w.loop('red').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'build', next.why)

  const s = world('tests-review-stop')
  tested(s)
  reviewBy(s, s.records, 'tests', 't1', [{ severity: 'high', title: 'unproven', where: 'tests/tests/a.rs:1', why: 'AC1 is unproven' }])
  assert.equal(s.loop('review', 'answer', 'R1', '--reject', 'it is proven').status, 0)
  next = nextOf(s)
  assert.equal(next.step, 'stop', next.why)
  assert.match(next.why, /R1/)
})

test('code committed before the tests review skips nothing: the review of the tests commit is still due', () => {
  const w = world('tests-review-skipped')
  tested(w)
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'feat(new): the thing')
  assert.equal(nextOf(w).step, 'review-tests')
  assert.equal(w.loop('ready').status, 1, 'not ready without it')
})

test('red refuses a test criterion that no failing test is named for, naming it; a person criterion needs none', () => {
  const w = world('red-criteria')
  const said = epicJson()
  said.criteria = [
    { label: 'AC1', tag: 'test', text: '(ST01) the thing works' },
    { label: 'AC3', tag: 'test', text: '(ST01) the other thing' },
    { label: 'AC4', tag: 'person', text: '(ST01) David reads it' },
  ]
  w.answers({ 'epic.json': said })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  // AC31's test is no test of AC3's.
  w.answers({ 'junit.xml': junit([['ac1_works', 'assertion `left == right` failed'], ['ac31_more', 'assertion `left == right` failed']]), 'test.exit': '100' })
  let red = w.loop('red', '--json')
  assert.equal(red.status, 1, red.err)
  assert.match(red.err, /not red: no test named for AC3 failed on an assertion/)
  assert.deepEqual(JSON.parse(red.out).unproven, ['AC3'])
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n#[test]\nfn ac3_other() { assert_eq!(1, 2) }\n' }, 'test(kernel): the other thing')
  w.answers({ 'junit.xml': junit([['ac1_works', 'assertion `left == right` failed'], ['ac3_other', 'assertion `left == right` failed']]) })
  red = w.loop('red', '--json')
  assert.equal(red.status, 0, red.err)
  assert.deepEqual(JSON.parse(red.out).unproven, [])
  // A criterion an earlier story made true has nothing left to fail: no refusal, the tests reviewer judges it.
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n#[test]\nfn ac3_other() {}\n' }, 'test(kernel): the other thing holds')
  w.answers({ 'junit.xml': junit([['ac1_works', 'assertion `left == right` failed'], ['ac3_other', null]]) })
  red = w.loop('red', '--json')
  assert.equal(red.status, 0, red.err)
  assert.deepEqual([JSON.parse(red.out).unproven, JSON.parse(red.out).passing], [[], ['AC3']])
  assert.match(red.err + red.out, /AC3: its tests pass already, none failed: the tests reviewer judges/)
  assert.equal(w.loop('review', 'brief', 'tests').status, 0)
  assert.match(flat(briefText(w.records, 'tests')), /- AC3: none failed at red, its tests pass already: pinax-spec::a::ac3_other: judge whether it was true before this story/)
})

test("the gate lists each dependency the change adds from outside the workspace, and the general reviewer's brief judges it", () => {
  const lock = (pkgs) => `version = 4\n\n${pkgs.map(([name, version, source]) => `[[package]]\nname = "${name}"\nversion = "${version}"\n${source ? 'source = "registry+https://github.com/rust-lang/crates.io-index"\n' : ''}`).join('\n')}`
  const npm = (asked, held) => JSON.stringify({ packages: { '': { devDependencies: asked }, ...Object.fromEntries(Object.entries(held).map(([at, version]) => [`node_modules/${at}`, { version }])) } })
  const w = world('dependencies-added')
  atBase(w, { 'Cargo.lock': lock([['jiff', '0.2.0', true], ['pinax-kernel', '0.1.0', false]]), 'web/package-lock.json': npm({ react: '1' }, { react: '1.0.0', 'loose-envify': '1.0.0' }) })
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'Cargo.lock': lock([['jiff', '0.2.1', true], ['pinax-kernel', '0.1.0', false], ['pinax-new', '0.1.0', false], ['sha1_smol', '1.0.1', true]]), 'web/package-lock.json': npm({ react: '1', '@primer/react': '3' }, { react: '1.1.0', clsx: '2.0.0', 'clsx/node_modules/@primer/react': '2.0.0', '@primer/react': '3.0.0', 'loose-envify': '1.0.0', '@primer/react/node_modules/react': '1.0.0' }) })
  const gate = w.loop('gate', '--json')
  assert.deepEqual(JSON.parse(gate.out).dependencies_added, ['sha1_smol 1.0.1', 'npm @primer/react 3.0.0', '1 other npm packages (web/package-lock.json)'], 'a version bump and a workspace crate are none')
  assert.match(gate.err, /^ {2}dependencies added: sha1_smol 1\.0\.1, npm @primer\/react 3\.0\.0, 1 other npm packages \(web\/package-lock\.json\): a fact for the general reviewer/m)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  assert.match(briefText(w.records, 'general'), /^- Dependencies the change adds \(the lock file's packages from outside the workspace, new since the base\): sha1_smol 1\.0\.1, npm @primer\/react 3\.0\.0, 1 other npm packages \(web\/package-lock\.json\)\.$/m)
  // The tests reviewer read the tests red proved: the general reviewer maps no clause again.
  assert.match(flat(briefText(w.records, 'general')), /the tests reviewer judged the tests red proved against the criteria before the build/)
  assert.doesNotMatch(briefText(w.records, 'general'), /Then map each clause/)
})
