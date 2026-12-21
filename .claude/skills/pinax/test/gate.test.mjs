// The build loop's offline tests of gate: `scripts/dev test .claude/skills/pinax/test/gate.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, epicJson, junit, world, RED, nodeJunit, GLOSSARY, TABLE, briefOf, builtToGate, reviewBy } from './harness.mjs'

test('a gate on a failing check fails and names it', () => {
  const w = world('gate-red')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  reviewBy(w, w.records, 'tests', 't1')
  w.answers({ 'test.exit': '0', 'check.exit': '1' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'feat(new): the thing')
  const gate = w.loop('gate')
  assert.equal(gate.status, 1)
  assert.match(gate.out, /the full check failed \(exit 1\)/)
  assert.match(gate.out, /ST01 is not marked done in its epic/)
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'build')
})

test("the gate reports one size, code and tests together, measures the loop's own scripts and tests, and no line count refuses or flags", () => {
  const w = world('size')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.deepEqual(JSON.parse(brief.out).flags, [], 'no line count flags a story')
  w.commit({ '.claude/skills/pinax/test/x.test.mjs': "import test from 'node:test'\ntest('x', () => {})\n" }, 'test(build): the loop does the thing')
  w.answers({ 'junit.xml': nodeJunit('AC1: does the thing', 'AssertionError [ERR_ASSERTION]'), 'test.exit': '1' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  const code = Array.from({ length: 500 }, (_, i) => `export const x${i} = ${i}\n`).join('')
  w.commit({ '.claude/skills/pinax/loop/x.mjs': code, 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(build): the thing')
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.equal(JSON.parse(gate.out).size.lines, 502, "the loop's 500 lines of code and 2 of tests, together")
  assert.match(gate.err, /^ {2}size: 502 lines, code and tests together/m)
  assert.doesNotMatch(gate.err, /\blimit\b|\bover\b/, 'no cap is set against the size')
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  const said = fs.readFileSync(path.join(w.records, file), 'utf8')
  assert.match(said, /size 502 lines, code and tests together/)
  assert.doesNotMatch(said, /\blimit\b/)
})

test('the gate lists every test path changed since red, fixtures and the harness named as such', () => {
  const w = world('tests-changed')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit(
    {
      'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n',
      'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done'),
      'tests/src/lib.rs': '//! harness, changed\n',
      'tests/fixtures/archcheck/x.toml': 'x = 1\n',
    },
    'feat(new): the thing',
  )
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.deepEqual(JSON.parse(gate.out).tests_changed, ['tests/fixtures/archcheck/x.toml (fixture)', 'tests/src/lib.rs (harness)'])
  assert.match(gate.err, /changed since the red commit: tests\/fixtures\/archcheck\/x\.toml \(fixture\), tests\/src\/lib\.rs \(harness\)/)
})

// The gate's record at HEAD.
const gateAt = (w) => JSON.parse(fs.readFileSync(path.join(w.records, `gate-${w.sh(['git', 'rev-parse', 'HEAD^{tree}'])}.json`), 'utf8'))

test('the gate and the general reviewer\'s brief name a published file the change touches with the glossary unchanged, as a fact', () => {
  const w = world('glossary-gap', { declaration: TABLE })
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'crates/pinax-new/src/wire.rs': 'pub struct Wire;\n' })
  const gate = gateAt(w)
  assert.equal(gate.ok, true, `a fact, never a refusal: ${gate.why}`)
  assert.deepEqual(gate.glossary_gap, [{ path: 'crates/pinax-new/src/wire.rs', what: 'contracts', context: 'New things' }])
  const again = w.loop('gate')
  assert.equal(again.status, 0, again.out + again.err)
  assert.match(again.out + again.err, /^ {2}[^\n]*glossary[^\n]*crates\/pinax-new\/src\/wire\.rs \(contracts, New things\)/m)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = fs.readFileSync(briefOf(w.records, 'general'), 'utf8')
  assert.match(said, /^- [^\n]*glossary[^\n]*`crates\/pinax-new\/src\/wire\.rs` \(contracts, New things\)/m, 'the general reviewer is told')

  // The same change with the glossary changed beside it: no gap.
  const v = world('glossary-said', { declaration: TABLE })
  builtToGate(v, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'crates/pinax-new/src/wire.rs': 'pub struct Wire;\n', [GLOSSARY]: '# Glossary\n\nThe wire.\n' })
  assert.deepEqual(gateAt(v).glossary_gap, [], 'no gap once the glossary changes')
  assert.equal(v.loop('review', 'brief', 'general').status, 0)
  assert.match(fs.readFileSync(briefOf(v.records, 'general'), 'utf8'), /^- [^\n]*glossary[^\n]*: none/m)
})

test("the glossary gap follows the declaration's table alone, on the diff, and the brief no longer looks for it in a list of paths", () => {
  // The cli's arguments are published language in the checkout, but this table's contexts publish no such path.
  const w = world('glossary-table-only', { declaration: TABLE })
  w.land({ 'crates/pinax-new/src/wire.rs': 'pub struct Wire;\n' }, 'feat(new): the wire')
  w.sh(['git', 'pull', '-q', '--rebase', 'origin', 'main'])
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  assert.deepEqual(JSON.parse(brief.out).gaps, [], 'no gap at brief time: the brief reads no list of paths for it')
  builtToGate(w, { 'crates/pinax-cli/src/args.rs': 'pub struct Args;\n' })
  assert.deepEqual(gateAt(w).glossary_gap, [], 'no gap: the table publishes nothing this diff changes')
})

// The story built to its gate, its tests crate a package of its own, the check's JUnit reports as given: the gate's record.
const gatedWith = (w, reports, status = 0, manifest = '[package]\nname = "pinax-spec"\n') => {
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n', 'tests/Cargo.toml': manifest }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  fs.mkdirSync(path.join(w.fake, 'check-junit'), { recursive: true })
  for (const [name, text] of Object.entries(reports)) fs.writeFileSync(path.join(w.fake, 'check-junit', name), text)
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  fs.rmSync(path.join(w.fake, 'calls'), { force: true })
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, status, gate.out + gate.err)
  return { record: JSON.parse(gate.out), calls: fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').trim().split('\n') }
}

test("the gate counts the full check's pass for a done command whose every test file the check's own JUnit reports name", () => {
  let w = world('done-reused')
  let { record, calls } = gatedWith(w, { 'cargo.xml': junit([['works', null]]) })
  assert.ok(calls.some((c) => /^check --junit \S+$/.test(c)), `the check writes its JUnit reports where the gate reads them: ${calls}`)
  assert.ok(!calls.includes('test tests/tests/a.rs'), `its tests ran once, in the check: ${calls}`)
  assert.deepEqual(record.done, [
    { command: 'scripts/dev test tests/tests/a.rs', exit: 0, reused: true, files: ['tests/tests/a.rs'] },
    { command: 'scripts/dev check', exit: 0, reused: true },
  ])

  // The check's reports name no test of that file: the done command runs as before.
  w = world('done-not-reused')
  ;({ record, calls } = gatedWith(w, { 'cargo.xml': junit([['other', null]]).replaceAll('pinax-spec::a', 'pinax-spec::b') }))
  assert.ok(calls.includes('test tests/tests/a.rs'), `the done command ran: ${calls}`)
  assert.deepEqual(record.done[0], { command: 'scripts/dev test tests/tests/a.rs', exit: 0 })
})

test("the gate counts the check's run of the loop's own test files, by the files node's reports name", () => {
  const w = world('done-loop-reused', { story: { done_when: '`scripts/dev test .claude/skills/pinax/test && scripts/dev check`', done_commands: ['scripts/dev test .claude/skills/pinax/test', 'scripts/dev check'] } })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const files = ['.claude/skills/pinax/test/a.test.mjs', '.claude/skills/pinax/test/b.test.mjs']
  w.commit(Object.fromEntries(files.map((f) => [f, "import { test } from 'node:test'\ntest('x', () => {})\n"])), 'test(build): the loop does the thing')
  w.answers({ 'junit.xml': nodeJunit('AC1: does the thing', 'AssertionError [ERR_ASSERTION]'), 'test.exit': '1' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  const node = (names) =>
    `<?xml version="1.0" encoding="utf-8"?>\n<testsuites>\n${names.map((f) => `<testcase name="x" classname="test" file="${path.join(w.work, f)}"/>`).join('\n')}\n</testsuites>\n`
  fs.mkdirSync(path.join(w.fake, 'check-junit'), { recursive: true })
  fs.writeFileSync(path.join(w.fake, 'check-junit', 'loop.xml'), node(files))
  w.commit({ '.claude/skills/pinax/loop/x.mjs': 'export const x = 1\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(build): the thing')
  fs.rmSync(path.join(w.fake, 'calls'), { force: true })
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.deepEqual(JSON.parse(gate.out).done[0], { command: 'scripts/dev test .claude/skills/pinax/test', exit: 0, reused: true, files })
  assert.ok(!fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').includes('test .claude/skills/pinax/test'))
})

test("the gate names a change to the loop tests' harness module since red as the harness", () => {
  const w = world('loop-harness-changed')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit(
    {
      'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n',
      'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done'),
      '.claude/skills/pinax/test/harness.mjs': 'export const world = () => {}\n',
    },
    'feat(new): the thing',
  )
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.deepEqual(JSON.parse(gate.out).tests_changed, ['.claude/skills/pinax/test/harness.mjs (harness)'])
})

test('the gate refuses a decision record whose number the base already holds in another file, naming both', () => {
  const w = world('decision-number')
  const mine = 'docs/design/decisions/d-013-the-other-lane.md'
  const theirs = 'docs/design/decisions/d-013-one-lane.md'
  // The base holds D-012 only: D-013 is free, and the gate passes.
  w.land({ 'docs/design/decisions/d-012-before.md': '# D-012: Before\n' }, 'docs(decisions): D-012')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'merge', '-q', '--ff-only', 'origin/main'])
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [mine]: '# D-013: The other lane\n' })
  // Another lane takes D-013 on the base: the gate finds it, the base fetched, before any rebase.
  w.land({ [theirs]: '# D-013: One lane\n' }, 'docs(decisions): D-013')
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  const line = gate.out.split('\n').find((l) => l.includes(mine) && l.includes(theirs))
  assert.ok(line, `a line naming both files: ${gate.out}`)
  assert.match(line, /D-013/)
})

test("the gate runs the done check the epic reader gave and takes the story's status from it, reading no epic itself", () => {
  const w = world('gate-reader')
  // The reader, at the base, gives a done check that runs b.rs; the epic's own Markdown runs a.rs.
  w.answers({ 'epic-at.json': { ...epicJson(), story: { ...epicJson().story, done_commands: ['scripts/dev test tests/tests/b.rs', 'scripts/dev check'] } } })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  // The build leaves the epic's Markdown as it was; the reader at HEAD says the story is done.
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'feat(new): the thing')
  const said = epicJson()
  w.answers({ 'epic.json': { ...said, story: { ...said.story, status: 'done' }, not_ready: ['ST01: status is done, not open'] }, 'epic.exit': '1' })
  fs.rmSync(path.join(w.fake, 'calls'), { force: true })
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, 0, gate.out + gate.err)
  const calls = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8')
  assert.match(calls, /^test tests\/tests\/b\.rs$/m, `the reader's done command ran: ${calls}`)
  assert.doesNotMatch(calls, /^test tests\/tests\/a\.rs$/m)
  assert.match(calls, /^epic EP1 --story ST01$/m, `the status asked of the reader at HEAD: ${calls}`)
  assert.equal(JSON.parse(gate.out).done[0].command, 'scripts/dev test tests/tests/b.rs')

  // The reader at HEAD saying the story is still open fails the gate, whatever the Markdown says.
  w.answers({ 'epic.json': epicJson(), 'epic.exit': '0' })
  w.commit({ 'crates/pinax-new/src/more.rs': 'pub fn more() {}\n' }, 'feat(new): more')
  const open = w.loop('gate')
  assert.equal(open.status, 1)
  assert.match(open.out, /ST01 is not marked done in its epic/)

  // The reader at HEAD giving no story at all (a problem anywhere in its epic) fails the gate too, with its reasons.
  w.answers({ 'epic.json': { not_ready: ['EP1: ST02 names a context the declaration does not hold: Gone'] }, 'epic.exit': '1' })
  w.commit({ 'crates/pinax-new/src/most.rs': 'pub fn most() {}\n' }, 'feat(new): most')
  const none = w.loop('gate')
  assert.equal(none.status, 1, none.out + none.err)
  assert.match(none.out, /the epic reader at HEAD gives no story ST01, .*ST02 names a context the declaration does not hold: Gone/)
})

// The black-box tests built as one binary, each test file a module of it (the loop config's `oneBinary`), the crate's
// one [[test]] target: the check's report names its tests `<file>::<test>` under that binary's suite.
const ONE_BINARY = (cfg) => {
  cfg.oneBinary = { files: '^tests/tests/([^/]+)\\.rs$' }
}
const ONE_MANIFEST = '[package]\nname = "pinax-spec"\nautotests = false\n\n[[test]]\nname = "spec"\npath = "spec.rs"\n'
// Each other suite given holds its own test names, as another binary's.
const oneBinaryJunit = (names, others = {}) => {
  const suite = (binary, tests) => `<testsuite name="${binary}">\n${tests.map((n) => `<testcase name="${n}" classname="${binary}"/>`).join('\n')}\n</testsuite>`
  const suites = [suite('pinax-spec::spec', names), ...Object.entries(others).map(([b, t]) => suite(b, t))]
  return `<?xml version="1.0" encoding="UTF-8"?>\n<testsuites name="nextest-run">\n${suites.join('\n')}\n</testsuites>\n`
}

test("ac106e: with the black-box tests in one binary, the gate finds a done command's test file among the tests the full check ran", () => {
  const w = world('done-one-binary', { config: ONE_BINARY })
  const { record, calls } = gatedWith(w, { 'cargo.xml': oneBinaryJunit(['a::works', 'b::other']) }, 0, ONE_MANIFEST)
  assert.ok(!calls.includes('test tests/tests/a.rs'), `its tests ran once, in the check: ${calls}`)
  assert.equal(record.ok, true, record.why?.join('\n'))
  assert.deepEqual(record.done, [
    { command: 'scripts/dev test tests/tests/a.rs', exit: 0, reused: true, files: ['tests/tests/a.rs'] },
    { command: 'scripts/dev check', exit: 0, reused: true },
  ])
})

test('ac106e: with the black-box tests in one binary, the gate refuses a done check whose test file ran no test in the full check', () => {
  const w = world('done-one-binary-none', { config: ONE_BINARY })
  // The binary ran, a file other than the done check's: tests/tests/a.rs ran no test, though another binary (a crate's
  // unit tests) holds a test of a module `a`.
  const { record } = gatedWith(w, { 'cargo.xml': oneBinaryJunit(['b::other', 'ab::close'], { 'pinax-foo::pinax_foo': ['a::works'] }) }, 1, ONE_MANIFEST)
  assert.equal(record.ok, false, 'the gate fails')
  assert.ok(record.why.some((y) => y.includes('tests/tests/a.rs') && /ran no test/.test(y)), `it names the file that ran no test: ${record.why.join('\n')}`)
})
