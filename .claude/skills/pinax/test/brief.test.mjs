// The build loop's offline tests of brief: `scripts/dev test .claude/skills/pinax/test/brief.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, STORY, storyJson, world, RED, GLOSSARY, TABLE, nextOf, LOW, declaring } from './harness.mjs'

test('an epic already done is not briefed', () => {
  const w = world('done')
  w.answers({ 'story.json': storyJson('done'), 'story.exit': '1' })
  const brief = w.loop('brief', 'S1', 'E01')
  assert.equal(brief.status, 1)
  assert.match(brief.out, /not ready:\n  - E01: status is done, not open/)
})

test('every file of this checkout is in a domain of the loop map', () => {
  const done = spawnSync(process.execPath, [path.join(LOOP, 'loop.mjs'), 'domains'], { cwd: CHECKOUT, encoding: 'utf8' })
  assert.equal(done.status, 0, done.stdout + done.stderr)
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

test("a brief written right after another epic landed takes its risk from its declared call, not that epic's diff", () => {
  const w = world('after-landing')
  const before = w.sh(['git', 'rev-parse', 'HEAD'])
  w.write('crates/pinax-gate/src/lib.rs', 'pub fn gate() {}\n')
  w.sh(['git', 'add', 'crates/pinax-gate/src/lib.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'feat(gate): the gate', '-m', 'Why.', '-m', 'Epic: E00'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  const landedAt = w.sh(['git', 'rev-parse', 'HEAD'])
  const e00 = path.join(w.work, 'tmp', 'loop', 'E00')
  fs.mkdirSync(e00, { recursive: true })
  fs.writeFileSync(path.join(e00, 'brief.json'), '{}')
  fs.writeFileSync(path.join(e00, 'push.json'), JSON.stringify({ head: landedAt, base: before }))
  const past = new Date(Date.now() - 3600000)
  fs.utimesSync(path.join(e00, 'brief.json'), past, past)
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const risk = JSON.parse(brief.out).risk
  assert.equal(risk.level, 'low', JSON.stringify(risk.triggers))
  assert.equal(risk.diff, 'low')
})

test('the brief reports the contexts the epic declares beside the size, and its fact sheet covers the domains their paths reach', () => {
  const w = world('contexts', { declaration: TABLE })
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, contexts: ['New things', 'Kernel'] } } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.contexts, ['Kernel', 'New things'], "the declared ones, in the declaration's order")
  assert.match(brief.err, /^E01: A thing \(S, risk [a-z]+; contexts: Kernel, New things\)/m)
  const names = said.domains.map((d) => d.name)
  assert.ok(names.includes('the pinax-kernel crate'), `the kernel's crate: ${names}`)
  assert.ok(said.domains.some((d) => d.name === 'the pinax-new crate' && d.files === 0), `a crate a declared context names is a domain before it exists: ${names}`)
  assert.ok(!names.includes('the tests crate') && !names.includes('the pinax-cli crate'), `no domain the declared contexts do not reach: ${names}`)
})

test("the brief flags a done check that runs a crate's own tests, not the black-box tests", () => {
  const w = world('slicing')
  const plain = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.deepEqual(plain.flags, [], 'black-box tests and the full check flag nothing')
  w.write('docs/design/stories/s01-a.md', STORY.replace('`scripts/dev test tests/tests/a.rs && scripts/dev check`', '`scripts/dev test crates/pinax-new && scripts/dev check`'))
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a crate done check', '-m', 'Why.'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const flags = JSON.parse(brief.out).flags
  assert.ok(
    flags.some((f) => /scripts\/dev test crates\/pinax-new/.test(f) && /black-box/.test(f) && /Slicing/.test(f)),
    `a slicing flag: ${JSON.stringify(flags)}`,
  )
  assert.match(brief.err, /^flag: .*black-box/m)
})

test("a spec's Risk: high. counts only as a sentence outside a code span", () => {
  let n = 0
  // The done check as the base's story has it, and as the story reader gives it.
  const said = (doneWhen) => {
    const w = world(`spec-risk-${++n}`, { story: STORY.replace(/^- \*\*Done when\*\*: .*$/m, `- **Done when**: ${doneWhen}`) })
    const story = storyJson()
    story.epic.done_when = doneWhen
    w.answers({ 'story.json': story })
    const brief = w.loop('brief', 'S1', 'E01', '--json')
    assert.equal(brief.status, 0, brief.err)
    return JSON.parse(brief.out).risk
  }
  let risk = said('`scripts/dev test tests/tests/a.rs && scripts/dev check`, which proves the rule `Risk: high.` quoted')
  assert.equal(risk.spec, null, 'a code span that quotes the rule rates nothing')
  assert.equal(risk.level, 'low')
  risk = said('`scripts/dev test tests/tests/a.rs && scripts/dev check`. Risk: high.')
  assert.equal(risk.spec, 'high', 'the sentence outside a code span rates the epic')
  assert.equal(risk.level, 'high')
})

test("the brief takes the size and the risk, each with its reason, as origin/main's story has them, never the checkout's", () => {
  const w = world('declared-base')
  // The checkout's story, committed on the branch, and the story reader that reads it, say otherwise: neither counts.
  w.write('docs/design/stories/s01-a.md', declaring('**Risk**: high: the builder says so', '**Size**: XS: the builder says so too'))
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): the builder rates its own epic', '-m', 'Why.'])
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, size: 'XS' } } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.declared, {
    size: 'S',
    size_reason: 'one small behaviour in one crate',
    risk: 'low',
    risk_reason: 'it adds one function and publishes nothing',
  })
  assert.equal(said.epic.size, 'S', "the size is the base's")
  assert.equal(said.risk.level, 'low')
  assert.match(brief.err, /^size S, as declared: one small behaviour in one crate$/m)
  assert.match(brief.err, /^risk low, as declared: it adds one function and publishes nothing$/m)
})

test('the brief refuses an epic with no risk or a risk with no reason, naming what is missing, and names a size with no reason as a gap', () => {
  for (const [name, risk, said] of [
    ['none', null, /E01 declares no risk/],
    ['bare', '**Risk**: medium', /E01 declares its risk medium with no reason/],
    ['stop', '**Risk**: high.', /E01 declares its risk high with no reason/],
    ['colonless', '**Risk**: medium it changes a thing', /E01 declares its risk medium with no reason/],
    ['unknown', '**Risk**: severe: it is', /E01 declares its risk as "severe: it is", not low, medium or high/],
  ]) {
    const story = risk ? declaring(risk) : STORY.replace(`- ${LOW}\n`, '')
    const w = world(`undeclared-${name}`, { story })
    const brief = w.loop('brief', 'S1', 'E01')
    assert.equal(brief.status, 1, `${name}: ${brief.out}${brief.err}`)
    assert.match(brief.out + brief.err, said)
    assert.match(brief.out + brief.err, /\*\*Risk\*\*/, 'it says how to declare it')
    assert.ok(!fs.existsSync(path.join(w.records, 'brief.json')), 'no brief is written')
  }
  const w = world('undeclared-size', { story: declaring(LOW, '**Size**: S') })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const gaps = JSON.parse(brief.out).gaps
  assert.ok(gaps.some((g) => /size S .*no reason/.test(g)), `a size with no reason is a gap: ${gaps}`)
  assert.match(brief.err, /^gap: .*size S .*no reason/m)
})

test('what runs before the code follows the declared risk alone: the brief computes no triggers from a list of paths', () => {
  // Declared low in a context a high trigger's paths hold, its Read line naming the declaration: the builder's effort
  // and no reviewer of the tests follow the call, and no path predicts a trigger or calls a reviewer.
  const low = world('declared-low', { story: declaring(LOW, '**Size**: M: one command') })
  low.land({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', [TOML_FILE]: '[project]\n' }, 'feat(gate): the gate')
  low.sh(['git', 'pull', '-q', '--rebase', 'origin', 'main'])
  low.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, size: 'M', contexts: ['Gate'], read: [{ path: TOML_FILE, why: 'the map' }] } } })
  const made = low.loop('brief', 'S1', 'E01', '--json')
  assert.equal(made.status, 0, made.out + made.err)
  let brief = JSON.parse(made.out)
  assert.equal(brief.risk.level, 'low')
  assert.equal(brief.models.builder.effort, 'medium', "the declared risk's effort")
  assert.ok(!brief.models.reviewers.some((r) => r.kind === 'tests' || r.kind === 'architecture'), JSON.stringify(brief.models.reviewers))
  assert.equal(brief.risk.files, undefined, `no triggers from a list of paths: ${JSON.stringify(brief.risk)}`)
  assert.equal(brief.risk.touches, undefined, `no risk from a list of paths: ${JSON.stringify(brief.risk)}`)
  assert.doesNotMatch(made.err, /trigger in the Files/)
  low.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  low.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(low.loop('red').status, 0)
  assert.equal(nextOf(low).step, 'build', 'no reviewer of the tests at the declared low')

  // Declared high on Files no trigger names: the builder at high effort, and a reviewer of the tests before the code.
  const high = world('declared-high', { story: declaring('**Risk**: high: it rewrites how commits are made', '**Size**: M: one command') })
  high.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, size: 'M' } } })
  brief = JSON.parse(high.loop('brief', 'S1', 'E01', '--json').out)
  assert.equal(brief.risk.level, 'high')
  assert.equal(brief.models.builder.effort, 'high')
  high.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  high.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(high.loop('red').status, 0)
  assert.equal(nextOf(high).step, 'review-tests')

  // Declared low, its tests commit on a path a high trigger names: the diff's floor, already there, asks for the
  // reviewer of the tests.
  const floor = world('declared-floor')
  assert.equal(floor.loop('brief', 'S1', 'E01').status, 0)
  floor.commit({ 'crates/pinax-gate/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  floor.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(floor.loop('red').status, 0)
  assert.equal(nextOf(floor).step, 'review-tests')
})

test("the stories index says how an epic declares its risk and its size's reason, and D-007 says why", () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const format = read('docs/design/stories/index.md').split('\n## ').find((s) => s.startsWith('Format'))
  assert.ok(format, 'the index has its Format')
  assert.match(format, /\*\*Risk\*\*: low, medium or high, a colon, then its reason/)
  assert.match(format, /`M: <[^`>]+>`/, "the size's reason on its line, after its size and a colon")
  assert.match(format, /D-007/)
  assert.doesNotMatch(format, /Until E59 lands/, 'no word of the loop before it')
  assert.match(read('docs/design/stories/_template.md'), /^- \*\*Size\*\*: XS \| S \| M(?:: | \[)/m)
  const why = read('docs/design/decisions/d-007-size-and-risk-judged-with-a-reason.md')
  assert.match(why, /^status: accepted$/m)
  assert.match(why, /## Decision/)
  assert.match(why, /## Rejected/)
})

test("each file of the loop's test folder stays within the brief's per-file bound, over one harness module that is no test file", () => {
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

test("the full check runs every loop test file at once, in parallel, each file's clones apart", () => {
  const check = fs.readFileSync(path.join(CHECKOUT, 'scripts/check.d/loop'), 'utf8')
  assert.match(check, /node --test\b[^\n]*\.claude\/skills\/pinax\/test\/\*\.test\.mjs/)
  assert.doesNotMatch(check, /--test-concurrency[= ]1\b|--test-isolation[= ]none/)
  const a = world('apart')
  assert.ok(a.work.startsWith(path.join(CHECKOUT, 'tmp', 'loop-test', 'brief') + path.sep), `this file's clones are under its own folder: ${a.work}`)
})
