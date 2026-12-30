// The build loop's offline tests of what a gate keeps of a test that failed (ST260), and of a gate asked for too early:
// `scripts/dev test .claude/skills/pinax/test/gate-said.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { onBranch } from './harness-records.mjs'
import { FIXED } from './harness-ci.mjs'

const suite = (cases) => `<?xml version="1.0" encoding="UTF-8"?>\n<testsuites name="nextest-run">\n<testsuite name="pinax-spec::a">\n${cases}\n</testsuite>\n</testsuites>\n`
const lines = (n, what) => Array.from({ length: n }, (_, i) => `${what} ${i + 1}`)
// A test of the workspace that failed as nextest reports it: what it said, then what it printed.
const failing = (name, said, printed = '', errors = said) =>
  `<testcase name="${name}" classname="pinax-spec::b"><failure message="thread panicked" type="test failure with exit code 101">${said}</failure><system-out>${printed}</system-out><system-err>${errors}</system-err></testcase>`
const passing = (name) => `<testcase name="${name}" classname="pinax-spec::b"><system-out>quiet ${name}</system-out></testcase>`
// One of the loop's own as node reports it, which holds nothing of what the test printed.
const ofTheLoop = (w, name, said) =>
  `<testcase name="${name}" classname="test" file="${path.join(w.work, '.claude/skills/pinax/test/x.test.mjs')}" failure="m"><failure type="testCodeFailure" message="m">${said}</failure></testcase>`
// Every word of the story's records, which drive/remove keeps in the clone when the worktree goes (ac158c).
const recordsIn = (dir) => fs.readdirSync(dir, { recursive: true, withFileTypes: true }).filter((e) => e.isFile()).map((e) => fs.readFileSync(path.join(e.parentPath, e.name), 'utf8')).join('\n')
const kept = (w) => recordsIn(w.records)
const gateFails = (w, answers) => {
  w.answers(answers)
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  return gate
}
const base = { 'tests/tests/b.rs': '#[test]\nfn ac9_other() {}\n#[test]\nfn ac8_more() {}\n' }

test("ac260a: what a test that failed at a gate said past its first lines is kept in the build's records, what it printed among it", () => {
  const w = world('ac260a-check', { at: 'gated', base })
  w.commit(FIXED, 'feat(new): more')
  const said = [...lines(9, 'before'), 'THE CAUSE on the tenth line', ...lines(5, 'after')].join('\n')
  gateFails(w, { 'check-junit/cargo.xml': suite([failing('b::ac9_other', said, 'PRINTED ON THE WAY'), failing('b::ac8_more', 'ANOTHER REASON'), passing('b::ac7_well')].join('\n')), 'check.exit': '1' })
  const held = kept(w)
  for (const words of ['THE CAUSE on the tenth line', 'after 5', 'PRINTED ON THE WAY', 'ANOTHER REASON', 'b::ac9_other', 'b::ac8_more']) assert.ok(held.includes(words), `kept: ${words}`)
  assert.ok(!held.includes('quiet b::ac7_well'), 'and nothing of a test that passed')

  // The gates after it take away nothing: one that fails on another test, with more failures than a gate names lines of, and one that passes.
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn again() {}\n' }, 'fix(new): again')
  const many = Array.from({ length: 15 }, (_, i) => `b::ac${i + 10}_later`)
  gateFails(w, { 'check-junit/cargo.xml': suite(many.map((name) => failing(name, [...lines(9, 'before'), `THE CAUSE of ${name}`].join('\n'))).join('\n')) })
  for (const words of ['THE CAUSE on the tenth line', ...many.map((name) => `THE CAUSE of ${name}`)]) assert.ok(kept(w).includes(words), `kept: ${words}`)
  w.answers({ 'check-junit/cargo.xml': suite(passing('b::ac9_other')), 'check.exit': '0' })
  gateNext(w)
  assert.ok(kept(w).includes('THE CAUSE on the tenth line'), 'kept past the gate that passed')
})

test('ac260a: a test the gate ran by name is kept as one of its check is, one of the loop with what its run printed', () => {
  const w = world('ac260a-named', { at: 'gated', base: { ...base, '.claude/skills/pinax/test/x.test.mjs': '' } })
  w.commit(FIXED, 'feat(new): more')
  const said = [...lines(9, 'before'), 'THE CAUSE by name'].join('\n')
  const theirs = [...lines(9, 'here'), "THE CAUSE of the loop's"].join('\n')
  gateFails(w, { 'junit.xml': suite([failing('b::ac9_other', said, 'PRINTED BY NAME'), ofTheLoop(w, 'ac1: a step', theirs)].join('\n')), 'test.exit': '100', 'test.out': "PRINTED IN THE LOOP'S RUN\n" })
  const held = kept(w)
  for (const words of ['THE CAUSE by name', 'PRINTED BY NAME', "THE CAUSE of the loop's", "PRINTED IN THE LOOP'S RUN"]) assert.ok(held.includes(words), `kept: ${words}`)
})

test('ac260a: what is kept of one test, and of what a run printed, has a bound, its beginning and its end among it', () => {
  const w = world('ac260a-bound', { at: 'gated', base: { ...base, '.claude/skills/pinax/test/x.test.mjs': '' } })
  w.commit(FIXED, 'feat(new): more')
  const size = () => kept(w).length
  const before = size()
  const said = ['THE FIRST WORDS', ...lines(40000, 'and on and on'), 'THE LAST WORDS'].join('\n')
  const printed = said.replaceAll('THE', 'PRINTED')
  gateFails(w, { 'check-junit/cargo.xml': suite(failing('b::ac9_other', said, said)), 'check.exit': '1', 'junit.xml': suite(ofTheLoop(w, 'ac1: a step', 'why')), 'test.exit': '100', 'test.out': printed })
  assert.ok(size() - before < 100000, `${size() - before} characters kept of ${3 * said.length}`)
  for (const words of ['THE FIRST WORDS', 'THE LAST WORDS', 'PRINTED FIRST WORDS', 'PRINTED LAST WORDS']) assert.ok(kept(w).includes(words), words)
})

test('ac260a: what a test said is kept however much it printed before it and after', () => {
  const w = world('ac260a-amid', { at: 'gated', base })
  w.commit(FIXED, 'feat(new): more')
  const said = [...lines(9, 'before'), 'THE CAUSE amid it all'].join('\n')
  const much = lines(4000, 'on the way').join('\n')
  gateFails(w, { 'check-junit/cargo.xml': suite(failing('b::ac9_other', said, `PRINTED FIRST\n${much}`, `${said}\n${much}\nPRINTED LAST`)), 'check.exit': '1' })
  for (const words of ['THE CAUSE amid it all', 'PRINTED FIRST', 'PRINTED LAST']) assert.ok(kept(w).includes(words), `kept: ${words}`)
})

test('ac260a: nothing of it is shared: not in the pull request, nor in the records on the branch', () => {
  const w = world('ac260a-shared', { at: 'gated', base })
  w.commit(FIXED, 'feat(new): more')
  gateFails(w, { 'check-junit/cargo.xml': suite(failing('b::ac9_other', [...lines(9, 'before'), 'THE CAUSE on the tenth line'].join('\n'), 'PRINTED ON THE WAY')), 'check.exit': '1' })
  w.answers({ 'check-junit/cargo.xml': suite(passing('b::ac9_other')), 'check.exit': '0' })
  gateNext(w)
  const sent = w.loop('send')
  assert.equal(sent.status, 0, sent.out + sent.err)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const branch = onBranch(w)
  assert.ok(branch.tip && Object.keys(branch.files).some((f) => f.startsWith('reports/ST01')), "the build's report is on the branch")
  const said = ['pr-body', 'gh-calls'].map((f) => fs.readFileSync(path.join(w.fake, f), 'utf8'))
  assert.match(said[0], /ST01/)
  const shared = [JSON.stringify(branch), w.sh(['git', 'log', '--format=%B', 'origin/main']), ...said].join('\n')
  for (const words of ['THE CAUSE on the tenth line', 'PRINTED ON THE WAY']) assert.ok(!shared.includes(words), words)
})

test('ac260c: a gate asked for before the tests are committed refuses, saying so, and runs nothing', () => {
  const w = world('ac260c')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const refused = (when) => {
    const gate = w.loop('gate')
    assert.equal(gate.status, 2, `${when}: ${gate.out}${gate.err}`)
    assert.match(gate.err, /^loop gate: .*tests.*(?:commit|committed)/m, when)
    assert.doesNotMatch(gate.err, /the loop failed/, when)
    assert.ok(!fs.existsSync(path.join(w.fake, 'calls')) || !/^check /m.test(fs.readFileSync(path.join(w.fake, 'calls'), 'utf8')), `${when}: no check ran`)
  }
  refused('nothing written')
  fs.mkdirSync(path.join(w.work, 'tests/tests'), { recursive: true })
  fs.writeFileSync(path.join(w.work, 'tests/tests/a.rs'), '#[test]\nfn works() {}\n')
  refused('the tests written, not committed')
  fs.rmSync(path.join(w.work, 'tests/tests/a.rs'))
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'feat(new): the thing')
  refused('code committed with no tests before it')
})
