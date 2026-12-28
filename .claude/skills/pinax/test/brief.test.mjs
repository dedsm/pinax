// The build loop's offline tests of brief: `scripts/dev test .claude/skills/pinax/test/brief.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, EPIC, epicJson, world, RED, GLOSSARY, TABLE, declaring } from './harness.mjs'
import { nextIn } from './harness-next.mjs'

test('a story already done is not briefed', () => {
  const w = world('done')
  w.answers({ 'epic.json': epicJson('done'), 'epic.exit': '1' })
  const brief = w.loop('brief', 'EP1', 'ST01')
  assert.equal(brief.status, 1)
  assert.match(brief.out, /not ready:\n  - ST01: status is done, not open/)
})

// The architecture declaration's path.
const TOML_FILE = 'docs/design/architecture/architecture.toml'

test("the loop's config keeps no copy of the declaration, and its table is archcheck's", () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  assert.equal(cfg.published, undefined, 'no published-language table in the config')
  assert.equal(cfg.declaration, undefined, 'no declaration key in the config')
  const table = JSON.parse(fs.readFileSync(path.join(LOOP, 'declaration.json'), 'utf8'))
  assert.match(table.about, /tools\/archcheck/, 'the table says what generates it')
  assert.equal(table.glossary, GLOSSARY)
  const cli = table.contexts.find((c) => c.id === 'cli')
  assert.ok(cli?.published.some((p) => p.paths.includes('crates/pinax-cli/src/args.rs')), 'the cli publishes its arguments')
})

test("a brief written right after another story landed takes its risk from its declared call, not that story's diff", () => {
  const w = world('after-landing')
  const before = w.sh(['git', 'rev-parse', 'HEAD'])
  w.write('crates/pinax-gate/src/lib.rs', 'pub fn gate() {}\n')
  w.sh(['git', 'add', 'crates/pinax-gate/src/lib.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'feat(gate): the gate', '-m', 'Why.', '-m', 'Story: ST00'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  const landedAt = w.sh(['git', 'rev-parse', 'HEAD'])
  const e00 = path.join(w.work, 'tmp', 'loop', 'ST00')
  fs.mkdirSync(e00, { recursive: true })
  fs.writeFileSync(path.join(e00, 'brief.json'), '{}')
  fs.writeFileSync(path.join(e00, 'push.json'), JSON.stringify({ head: landedAt, base: before }))
  const past = new Date(Date.now() - 3600000)
  fs.utimesSync(path.join(e00, 'brief.json'), past, past)
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const risk = JSON.parse(brief.out).risk
  assert.equal(risk.level, 'low', JSON.stringify(risk.triggers))
  assert.equal(risk.diff, 'low')
})

test('the brief reports the contexts the story declares beside the size, and keeps no map of the tree of its own', () => {
  const w = world('contexts', { declaration: TABLE })
  // New things' crate is not at the base, so the story creates it: declared medium (P39).
  w.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, ...declaring('medium: it creates the New things crate'), contexts: ['New things', 'Kernel'] } } })
  w.answers({ 'epic-at.json': { ...epicJson(), story: { ...epicJson().story, ...declaring('medium: it creates the New things crate'), contexts: ['New things', 'Kernel'] } } })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.contexts, ['Kernel', 'New things'], "the declared ones, in the declaration's order")
  assert.match(brief.err, /^ST01: A thing \(S, risk [a-z]+; contexts: Kernel, New things\)/m)
  assert.equal(said.domains, undefined, `no domain sheet: ${JSON.stringify(said.domains)}`)
  assert.doesNotMatch(brief.err, /^domain /m, 'no domain lines')
})

test("the brief flags a done check that runs a crate's own tests, not the black-box tests", () => {
  const w = world('slicing')
  const plain = JSON.parse(w.loop('brief', 'EP1', 'ST01', '--json').out)
  assert.deepEqual(plain.flags, [], 'black-box tests and the full check flag nothing')
  const crate = { done_when: '`scripts/dev test crates/pinax-new && scripts/dev check`', done_commands: ['scripts/dev test crates/pinax-new', 'scripts/dev check'] }
  w.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, ...crate } } })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const flags = JSON.parse(brief.out).flags
  assert.ok(
    flags.some((f) => /scripts\/dev test crates\/pinax-new/.test(f) && /black-box/.test(f) && /Slicing/.test(f)),
    `a slicing flag: ${JSON.stringify(flags)}`,
  )
  assert.match(brief.err, /^flag: .*black-box/m)
})

test("a spec's own Risk: high., as the epic reader gives it, raises the story's risk", () => {
  // Which sentence counts is the reader's to say (tests/tests/story.rs): the brief takes its answer at the base.
  const said = (spec_risk) => {
    const w = world(`spec-risk-${spec_risk || 'none'}`, { story: { spec_risk } })
    const brief = w.loop('brief', 'EP1', 'ST01', '--json')
    assert.equal(brief.status, 0, brief.err)
    return JSON.parse(brief.out).risk
  }
  let risk = said(null)
  assert.equal(risk.spec, null, 'no sentence, no spec risk')
  assert.equal(risk.level, 'low')
  risk = said('high')
  assert.equal(risk.spec, 'high', 'the sentence outside a code span rates the story')
  assert.equal(risk.level, 'high')
})

test("the brief takes the size and the risk, each with its reason, as the epic reader gives them at origin/main, never the checkout's", () => {
  const w = world('declared-base')
  // The epic reader at the checkout says otherwise, the builder having rated its own story: it does not count.
  w.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, ...declaring('high: the builder says so', 'XS: the builder says so too') } } })
  w.answers({ 'epic-at.json': epicJson() })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.declared, {
    size: 'S',
    size_reason: 'one small behaviour in one crate',
    risk: 'low',
    risk_reason: 'it adds one function and publishes nothing',
  })
  assert.equal(said.story.size, 'S', "the size is the base's")
  assert.equal(said.risk.level, 'low')
  assert.match(brief.err, /^size S, as declared: one small behaviour in one crate$/m)
  assert.match(brief.err, /^risk low, as declared: it adds one function and publishes nothing$/m)
})

test('the brief refuses a story with no risk or a risk with no reason, naming what is missing, and names a size with no reason as a gap', () => {
  // Each as the epic reader gives it: the risk before the first colon, its reason after it.
  for (const [name, risk, risk_reason, said] of [
    ['none', null, null, /ST01 declares no risk/],
    ['bare', 'medium', null, /ST01 declares its risk medium with no reason/],
    ['stop', 'high', '.', /ST01 declares its risk high with no reason/],
    ['colonless', 'medium it changes a thing', null, /ST01 declares its risk as "medium it changes a thing", not low, medium or high/],
    ['unknown', 'severe', 'it is', /ST01 declares its risk as "severe", not low, medium or high/],
  ]) {
    const w = world(`undeclared-${name}`, { story: { risk, risk_reason } })
    const brief = w.loop('brief', 'EP1', 'ST01')
    assert.equal(brief.status, 1, `${name}: ${brief.out}${brief.err}`)
    assert.match(brief.out + brief.err, said)
    assert.match(brief.out + brief.err, /\*\*Risk\*\*/, 'it says how to declare it')
    assert.ok(!fs.existsSync(path.join(w.records, 'brief.json')), 'no brief is written')
  }
  // A reason is asked of an M story alone (P25): an S with none is no gap, an M with none is.
  const s = world('undeclared-size-s', { story: declaring('low: it adds one function and publishes nothing', 'S') })
  const small = s.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(small.status, 0, small.err)
  assert.ok(!JSON.parse(small.out).gaps.some((g) => /no reason/.test(g)), 'an S needs no size reason')
  const w = world('undeclared-size', { story: declaring('low: it adds one function and publishes nothing', 'M') })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const gaps = JSON.parse(brief.out).gaps
  assert.ok(gaps.some((g) => /size M .*no reason/.test(g)), `a size with no reason is a gap: ${gaps}`)
  assert.match(brief.err, /^gap: .*size M .*no reason/m)
})

test("a story whose declared contexts the base holds no crate of declares the risk that crate's generated files raise (P39)", () => {
  const w = world('context-floor', { declaration: TABLE })
  w.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, contexts: ['New things'] } } })
  const brief = w.loop('brief', 'EP1', 'ST01')
  assert.equal(brief.status, 1, brief.out + brief.err)
  assert.match(brief.out, /declares its risk low, but its Contexts name New things \(crates\/pinax-new\), whose crate the base does not hold.*declare (medium|high) at least/s)
  // A context the base holds a crate of raises nothing.
  const k = world('context-held', { declaration: TABLE })
  k.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, contexts: ['Kernel'] } } })
  assert.equal(k.loop('brief', 'EP1', 'ST01').status, 0)
})

// The base holds the crates of the contexts a story names, so the P39 floor (a crate the story creates) stays out of it.
const holding = (name, declared, contexts, config) => {
  const w = world(name, { story: { ...declaring(declared), contexts }, config })
  w.land({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', 'crates/pinax-encryption/src/lib.rs': 'pub fn e() {}\n', 'crates/pinax-git/src/lib.rs': 'pub fn g() {}\n', 'crates/pinax-fs/src/lib.rs': 'pub fn f() {}\n', 'crates/pinax-commits/src/lib.rs': 'pub fn c() {}\n', 'crates/pinax-gitcrypt/src/lib.rs': 'pub fn x() {}\n', 'crates/pinax-gpg/src/lib.rs': 'pub fn p() {}\n' }, 'feat(gate): the crates')
  w.sh(['git', 'pull', '-q', '--rebase', 'origin', 'main'])
  return w
}

test('AC100a: the brief refuses a story declared below high whose Contexts name a context a high row of the risk table holds whole', () => {
  for (const [declared, contexts, name, row] of [
    ['low: it adds one function', ['Gate'], 'Gate', "the commit gate or a commit's write set"],
    ['medium: it touches the gate', ['Kernel', 'Gate'], 'Gate', "the commit gate or a commit's write set"],
    ['low: it adds one function', ['Encryption'], 'Encryption', 'the encryption state, git-crypt or gpg'],
    ['low: it adds one function', ['git adapter'], 'git adapter', "the commit gate or a commit's write set"],
    ['low: it adds one function', ['Commits'], 'Commits', "the commit gate or a commit's write set"],
    ['low: it adds one function', ['git-crypt adapter'], 'git-crypt adapter', 'the encryption state, git-crypt or gpg'],
    ['low: it adds one function', ['gpg adapter'], 'gpg adapter', 'the encryption state, git-crypt or gpg'],
    ['low: it adds one function', ['Kernel', 'Gate', 'Encryption'], 'Gate', "the commit gate or a commit's write set"],
  ]) {
    const w = holding(`high-floor-${name.replace(/\W/g, '-')}-${declared.split(':')[0]}`, declared, contexts)
    const brief = w.loop('brief', 'EP1', 'ST01')
    assert.equal(brief.status, 1, brief.out + brief.err)
    const said = brief.out.replace(/\s+/g, ' ')
    assert.match(said, new RegExp(`declares its risk ${declared.split(':')[0]}, but its Contexts name ${name}`), said)
    assert.ok(said.includes(row), `names the row ${row}: ${said}`)
    assert.match(said, /floor at high: declare high at least/)
    assert.doesNotMatch(said, /the base does not hold/, 'the crate is there: this is not the floor of a crate the story creates')
  }
})

test('AC100b: a story declared high is briefed, and one whose Contexts name no context a high row holds whole is briefed at its declared risk', () => {
  const high = holding('high-floor-ok', 'high: it changes the gate', ['Gate'])
  const made = high.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(made.status, 0, made.out + made.err)
  assert.equal(JSON.parse(made.out).risk.level, 'high')
  // The store's selection is a medium row on two files of File system adapter, not a crate a high row holds whole.
  for (const contexts of [['Kernel'], ['File system adapter'], ['Kernel', 'File system adapter']]) {
    const low = holding(`high-floor-none-${contexts.join('-').replace(/\W/g, '-')}`, 'low: it adds one function', contexts)
    const brief = low.loop('brief', 'EP1', 'ST01', '--json')
    assert.equal(brief.status, 0, brief.out + brief.err)
    assert.equal(JSON.parse(brief.out).risk.level, 'low')
  }
})

test('AC100b: a context with no crate is briefed at its declared risk whatever its paths overlap', () => {
  for (const contexts of [['Build and verification'], ['Acceptance tests'], ['Kernel', 'Build and verification']]) {
    for (const risk of ['low', 'medium']) {
      const w = holding(`high-floor-nocrate-${contexts.join('-').replace(/\W/g, '-')}-${risk}`, `${risk}: it changes the loop`, contexts)
      const brief = w.loop('brief', 'EP1', 'ST01', '--json')
      assert.equal(brief.status, 0, brief.out + brief.err)
      assert.equal(JSON.parse(brief.out).risk.level, risk)
    }
  }
})

test("AC100a and AC100b: the floor follows the risk table: a high row of a whole crate sets it, a high row of one file of a crate does not", () => {
  const row = (paths) => (cfg) => cfg.risk.push({ trigger: 'a test row', level: 'high', paths })
  // File system adapter is held by no high row in the shipped table: a high row of the whole crate sets the floor.
  const whole = holding('high-floor-table-whole', 'low: it adds one function', ['File system adapter'], row(['crates/pinax-fs/**']))
  const refused = whole.loop('brief', 'EP1', 'ST01')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out.replace(/\s+/g, ' '), /its Contexts name File system adapter.*a test row.*floor at high/)
  // A high row of one file of the crate holds it in part: the story is briefed at the risk it declares.
  const part = holding('high-floor-table-part', 'low: it adds one function', ['File system adapter'], row(['crates/pinax-fs/src/store.rs']))
  const made = part.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(made.status, 0, made.out + made.err)
  assert.equal(JSON.parse(made.out).risk.level, 'low')
  // A crate taken out of the high rows is no longer a floor: the table is the one source.
  const moved = holding('high-floor-table-out', 'low: it adds one function', ['Gate'], (cfg) => {
    cfg.risk = cfg.risk.map((r) => ({ ...r, paths: Array.isArray(r.paths) ? r.paths.filter((p) => !p.startsWith('crates/pinax-gate')) : r.paths }))
  })
  assert.equal(moved.loop('brief', 'EP1', 'ST01').status, 0)
})

test("AC100c: the epics index says which contexts set a story's floor at high, and D-010 says a story's Contexts are its own declaration", () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8').replace(/\s+/g, ' ')
  const format = read('docs/design/epics/index.md').split(' ## ').find((s) => s.startsWith('Format'))
  assert.match(format, /whose crate a high row of the risk table holds whole/)
  assert.match(format, /the store's selection/)
  assert.match(format, /medium at least/)
  const why = read('docs/design/decisions/d-010-contexts-declared-read-list-computed.md')
  assert.match(why, /a story's own Contexts are its declaration, which a floor may read/)
  assert.match(why, /no list of paths predicts a trigger before the code/)
})

test('what runs before the code follows the declared risk alone: the brief computes no triggers from a list of paths', () => {
  // Declared low, its diff in a crate a high trigger's paths hold: the builder's effort follows the call, and no path predicts a
  // trigger or calls a reviewer; the tests are read before the build at every risk (D-028).
  const low = world('declared-low', { story: declaring('low: it adds one function and publishes nothing', 'M: one command') })
  low.land({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', [TOML_FILE]: '[project]\n' }, 'feat(gate): the gate')
  low.sh(['git', 'pull', '-q', '--rebase', 'origin', 'main'])
  low.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, size: 'M', size_reason: 'one command', contexts: ['Kernel'] } } })
  const made = low.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(made.status, 0, made.out + made.err)
  let brief = JSON.parse(made.out)
  assert.equal(brief.risk.level, 'low')
  assert.equal(brief.models.builder.effort, 'medium', "the declared risk's effort")
  assert.ok(!brief.models.reviewers.some((r) => r.kind === 'security' || r.kind === 'architecture'), JSON.stringify(brief.models.reviewers))
  assert.ok(brief.models.reviewers.some((r) => r.kind === 'tests'), 'a reviewer of the tests at every risk')
  assert.equal(brief.risk.files, undefined, `no triggers from a list of paths: ${JSON.stringify(brief.risk)}`)
  assert.equal(brief.risk.touches, undefined, `no risk from a list of paths: ${JSON.stringify(brief.risk)}`)
  assert.doesNotMatch(made.err, /trigger in the Files/)
  low.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  low.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const redLow = low.loop('red')
  assert.equal(redLow.status, 0)
  assert.equal(nextIn(redLow.out).step, 'review-tests', 'a reviewer of the tests at the declared low too (D-028)')

  // Declared high on Files no trigger names: the builder at high effort, and a reviewer of the tests before the code.
  const high = world('declared-high', { story: declaring('high: it rewrites how commits are made', 'M: one command') })
  brief = JSON.parse(high.loop('brief', 'EP1', 'ST01', '--json').out)
  assert.equal(brief.risk.level, 'high')
  assert.equal(brief.models.builder.effort, 'high')
  high.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  high.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const redHigh = high.loop('red')
  assert.equal(redHigh.status, 0)
  assert.equal(nextIn(redHigh.out).step, 'review-tests')

  // Declared low, its tests commit on a path a high trigger names: the diff's floor, already there, asks for the
  // reviewer of the tests.
  const floor = world('declared-floor')
  assert.equal(floor.loop('brief', 'EP1', 'ST01').status, 0)
  floor.commit({ 'crates/pinax-gate/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  floor.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const redFloor = floor.loop('red')
  assert.equal(redFloor.status, 0)
  assert.equal(nextIn(redFloor.out).step, 'review-tests')
})

test("the epics index says how a story declares its risk and its size's reason, and D-007 says why", () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const format = read('docs/design/epics/index.md').split('\n## ').find((s) => s.startsWith('Format'))
  assert.ok(format, 'the index has its Format')
  assert.match(format, /\*\*Risk\*\*: low, medium or high, a colon, then its reason/)
  assert.match(format, /`M: <[^`>]+>`/, "the size's reason on its line, after its size and a colon")
  assert.match(format, /D-007/)
  assert.match(format.replace(/\s+/g, ' '), /a risk the story declares above them is a floor too/, "a declared raise holds against a lower re-rating (ST80's AC118)")
  assert.doesNotMatch(format, /Until ST59 lands/, 'no word of the loop before it')
  assert.match(read('docs/design/epics/_template.md'), /^- \*\*Size\*\*: XS \| S \| M(?:: | \[)/m)
  const why = read('docs/design/decisions/d-007-size-and-risk-judged-with-a-reason.md')
  assert.match(why, /^status: accepted\b/m)
  assert.match(why, /## Decision/)
  assert.match(why, /## Rejected/)
})

test("each file of the loop's test folder stays within the brief's per-file bound, over harness modules that are no test files", () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  const folder = path.join(CHECKOUT, '.claude/skills/pinax/test')
  const names = fs.readdirSync(folder)
  for (const name of names) {
    const size = fs.statSync(path.join(folder, name)).size
    assert.ok(size <= cfg.bounds.file, `${name} is ${size} bytes, past the ${cfg.bounds.file} the brief gives a file whole: split it`)
  }
  const tests = new RegExp(cfg.red.tests)
  assert.ok(names.includes('harness.mjs') && !tests.test('.claude/skills/pinax/test/harness.mjs'), 'the harness is no test file')
  assert.ok(names.filter((n) => tests.test(`.claude/skills/pinax/test/${n}`)).length > 1, 'the tests are split by step')
  assert.ok(new RegExp(cfg.testsChanged.harness).test('.claude/skills/pinax/test/harness.mjs'), 'the gate names a change to it as the harness')
})

test("the full check runs every loop test file in parallel, each file's clones apart", () => {
  // Each file in a node --test process of its own, timed (ST104); how many at once, check.test.mjs runs.
  const check = fs.readFileSync(path.join(CHECKOUT, 'scripts/check.d/loop'), 'utf8')
  assert.match(check, /files=\(\.claude\/skills\/pinax\/test\/\*\.test\.mjs\)/)
  assert.match(check, /node --test\b/)
  assert.doesNotMatch(check, /--test-concurrency[= ]1\b|--test-isolation[= ]none/)
  const a = world('apart')
  assert.ok(a.work.startsWith(path.join(CHECKOUT, 'tmp', 'loop-test', 'brief') + path.sep), `this file's clones are under its own folder: ${a.work}`)
})

test('the brief takes the size, the risk and the done check from the epic reader at origin/main, and reads no epic itself', () => {
  // The base's epic declares no risk and runs a.rs; the reader, asked at the base, answers otherwise: its answer counts.
  const w = world('reader-at-base', { epic: EPIC.replace(/^- \*\*Risk\*\*: .*\n/m, '') })
  const base = w.sh(['git', 'rev-parse', 'origin/main'])
  const story = { ...declaring('medium: it changes a command', 'M: one command and its contract'), done_commands: ['scripts/dev test tests/tests/b.rs', 'scripts/dev check'] }
  w.answers({ 'epic-at.json': { ...epicJson(), story: { ...epicJson().story, ...story } } })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.declared, { size: 'M', size_reason: 'one command and its contract', risk: 'medium', risk_reason: 'it changes a command' })
  assert.equal(said.risk.level, 'medium')
  assert.deepEqual(said.done_commands, ['scripts/dev test tests/tests/b.rs', 'scripts/dev check'], "the reader's done commands")
  const calls = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8')
  assert.match(calls, new RegExp(`^epic EP1 --story ST01 --at ${base}$`, 'm'), `the reader asked at the base: ${calls}`)
})

test('a story the reader gives no answer for at the base is not ready, with the reasons the reader gave', () => {
  const w = world('base-reasons')
  w.answers({ 'epic-at.json': { path: 'docs/design/epics/ep01-a.md', epic: 'EP1', not_ready: ['EP1: two stories ST01'] }, 'epic.exit': '0' })
  const brief = w.loop('brief', 'EP1', 'ST01')
  assert.equal(brief.status, 1, brief.out + brief.err)
  assert.match(brief.out, /^ {2}- EP1: two stories ST01$/m, brief.out)
  assert.match(brief.out, /ST01 is in no epic on the base as the reader gives it/)
})

test('AC210a: the epics index and the template hold the field that says what was agreed, with its three forms', () => {
  for (const rel of ['docs/design/epics/index.md', 'docs/design/epics/_template.md']) {
    const said = /- \*\*Agreed\*\*[^]*?(?=\n *- \*\*|\n\n|$)/.exec(fs.readFileSync(path.join(CHECKOUT, rel), 'utf8'))?.[0].replace(/\s+/g, ' ')
    assert.ok(said, `${rel} holds the field`)
    for (const form of ['<YYYY-MM-DD>', 'follow-up: <what it mends>', 'proposal: <id>']) assert.ok(said.includes(form), `${rel}: ${form}: ${said}`)
  }
})
