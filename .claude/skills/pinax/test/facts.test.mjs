// The build loop's offline tests of facts: `scripts/dev test .claude/skills/pinax/test/facts.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, BASE, epicJson, world, GLOSSARY, bulk, atBase, porting, builderFacts, READ_TABLE, READ_BASE, reading } from './harness.mjs'

test("the brief writes the builder's facts to one file: the story's section, its Read list's text and the brain.py lines its Ports cite, numbered", () => {
  const w = porting('facts-whole', ['crates/pinax-kernel/src/lib.rs', 'crates/pinax-kernel/src', 'assets/logo.png'], {
    texts: { 'assets/logo.png': Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x00, 0x00, 0x01, 0x02]) },
  })
  fs.mkdirSync(path.join(BASE, 'facts-whole', 'brain'), { recursive: true })
  fs.writeFileSync(path.join(BASE, 'facts-whole', 'brain', 'brain.py'), Array.from({ length: 10 }, (_, i) => `brain line ${i + 1}`).join('\n') + '\n')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +3\t### ST01: A thing$/m, "the story's section, with the epic's line numbers")
  assert.match(facts, /^ +\d+\tPorts \(brain\.py lines\): 2–4, 7/m)
  assert.match(facts, /^ +\d+\t- \*\*Done when\*\*:/m, 'the section whole')
  assert.match(facts, /crates\/pinax-kernel\/src\/lib\.rs[^\n]*\n[\s\S]*?^ +1\tpub fn kernel\(\) \{\}$/m, "a file's text, numbered")
  assert.equal(facts.match(/^### `crates\/pinax-kernel\/src\/lib\.rs`/gm)?.length, 1, 'read once, though the Read line and the crate root both name it')
  assert.match(facts, /crates\/pinax-kernel\/src`?[^\n/]*a directory/, 'a directory is named')
  assert.match(facts, /assets\/logo\.png[^\n]*a binary file/, 'a binary file is named')
  assert.doesNotMatch(facts, /PNG/, 'never printed')
  for (const n of [2, 3, 4, 7]) assert.match(facts, new RegExp(`^ +${n}\\tbrain line ${n}$`, 'm'), `brain.py line ${n}, numbered`)
  for (const n of [1, 5, 6, 8]) assert.doesNotMatch(facts, new RegExp(`\\tbrain line ${n}$`, 'm'), `brain.py line ${n} is not cited: an id, a code span and a decimal cite none`)
  assert.ok(facts.indexOf('### ST01: A thing') < facts.indexOf('pub fn kernel'), 'the section first')
  assert.ok(facts.indexOf('\tbrain line 2') < facts.indexOf('pub fn kernel'), 'the brain.py lines before the files its Read line names')
})

test('the facts file gives a file up to 32 KB whole, cuts a larger one at a line, and past 96 KB names the rest', () => {
  const files = ['crates/pinax-kernel/src/a.rs', 'crates/pinax-kernel/src/b.rs', 'crates/pinax-kernel/src/c.rs', 'crates/pinax-kernel/src/d.rs', 'crates/pinax-kernel/src/e.rs']
  // 800 lines (32,000 bytes) whole; 1,000 lines (40,000 bytes) cut; then past 96 KB in all.
  const texts = { [files[0]]: bulk(800, 'a'), [files[1]]: bulk(1000, 'b'), [files[2]]: bulk(1000, 'c'), [files[3]]: bulk(1000, 'd'), [files[4]]: bulk(10, 'e') }
  const w = porting('facts-bounds', files, { texts })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +800\ta 00800 /m, 'a file of 32,000 bytes is given whole')
  assert.match(facts, /^ +819\tb 00819 /m, 'a larger one to its first 32 KB')
  assert.doesNotMatch(facts, /^ +820\tb 00820 /m, 'and no further')
  assert.match(facts, /crates\/pinax-kernel\/src\/b\.rs[^\n]*1000 lines[^\n]*stopped at line 819|crates\/pinax-kernel\/src\/b\.rs[^\n]*stopped at line 819[^\n]*1000 lines/, 'its line count and the line it stopped at')
  assert.match(facts, /^ +\d+\tc 0\d{4} /m, 'the third file still given, up to the bound')
  assert.doesNotMatch(facts, /\td 00100 /, 'the whole bounded at 96 KB')
  assert.match(facts, /crates\/pinax-kernel\/src\/e\.rs[^\n]*400 bytes[^\n]*10 lines/, 'past 96 KB a file is named with its size and line count')
  assert.doesNotMatch(facts, /\te 00001 /, 'and never printed')
  // The whole is what the file prints, its section, headings and line numbers included, the names after it aside.
  const named = facts.split('\n').filter((l) => /^### .*: left out, /.test(l))
  const bytes = Buffer.byteLength(facts) - named.reduce((n, l) => n + Buffer.byteLength(l) + 2, 0)
  assert.ok(bytes <= 98304 + 256, `the facts file stays within 96 KB in all: ${bytes}`)
})

test('a brain.py not where the config says is named, and the brief goes on', () => {
  const w = porting('facts-no-brain', ['crates/pinax-kernel/src/lib.rs'], { brain: 'nowhere/brain.py' })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /brain\.py[^\n]*not (?:found )?at [^\n]*nowhere\/brain\.py/, 'brain.py named as missing, with where it was looked for')
  assert.match(facts, /^ +1\tpub fn kernel\(\) \{\}$/m, 'the rest still given')
  assert.equal(JSON.parse(brief.out).next.step, 'tests')
})

test("the feat skill has the builder read the brief's facts file before any other", () => {
  const skill = fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/skills/feat/SKILL.md'), 'utf8')
  const step = skill.split(/\n(?=\d+\. \*\*)/).find((s) => s.startsWith('1. **Brief**'))
  assert.ok(step, 'the feat skill has its Brief step')
  assert.match(step, /facts file/)
  assert.match(step, /before any other/)
})

test('a cited range of brain.py past 32 KB is cut at a line with where it stopped, and one past 96 KB is named alone', () => {
  const w = porting('facts-ranges', ['crates/pinax-kernel/src/lib.rs'], { ports: 'Ports (brain.py lines): 1–1000, 2001–3000, 4001–5000, 6001–7000.' })
  fs.mkdirSync(path.join(BASE, 'facts-ranges', 'brain'), { recursive: true })
  const brain = path.join(BASE, 'facts-ranges', 'brain', 'brain.py')
  fs.writeFileSync(brain, bulk(8000, 'p'))
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +819\tp 00819 /m, 'a range given to its first 32 KB')
  assert.doesNotMatch(facts, /^ +820\tp 00820 /m, 'and no further')
  assert.match(facts, /brain\.py lines 1–1000 \(1000 lines, 40000 bytes\): cut[^\n]*stopped at line 819[^\n]*read on from line 820 of [^\n]*brain\.py/, 'its line count, where it stopped and where the rest is')
  assert.match(facts, /^ +2001\tp 02001 /m, 'the next range from its first line')
  assert.match(facts, /brain\.py lines 6001–7000: left out, 40000 bytes, 1000 lines/, 'a range past 96 KB named with its size and line count')
  assert.doesNotMatch(facts, /\tp 06001 /, 'and never printed')
})

// Files committed on the branch alone, no story's: the checkout has them, origin/main does not.
const onBranch = (w, files) => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', 'chore: on the branch alone'])
}

test("the brief computes the builder's Read list at origin/main: the commands, the brain.py lines, the Read line, then each context's crate root, ports and published files", () => {
  const w = reading('read-list')
  // The checkout moves past origin/main: the list is read from origin/main all the same.
  onBranch(w, { 'crates/pinax-pages/src/query.rs': 'pub fn on_the_branch_alone() {}\n' })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const said = JSON.parse(brief.out)
  assert.ok(Array.isArray(said.read), `the brief records its Read list: ${Object.keys(said)}`)
  assert.deepEqual(
    said.read.map((r) => r.path),
    [
      'crates/pinax-cli/src/cmd/q.rs',
      GLOSSARY,
      'Cargo.toml',
      'crates/pinax-pages/src/lib.rs',
      'crates/pinax-pages/src/ports.rs',
      'crates/pinax-kernel/src/store.rs',
      'crates/pinax-pages/src/query.rs',
    ],
    "the command's module and glossary text, the Read line's file, then Pages' crate root, the files declaring its ports wherever they are defined, and its published files that exist",
  )
  assert.ok(said.read.every((r) => r.why), `each with why it is read: ${JSON.stringify(said.read)}`)
  assert.ok(!said.read.some((r) => /json\.rs|mod\.rs|gone\.rs/.test(r.path)), 'a helper module is never a command, and a file not there is not given')
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +1\tpub fn q\(\) \{\}$/m, "the command's module")
  assert.match(facts, /(?<!pinax )q \[--status S\] \[--json\]/, "the verb's entry in the Command-line surface")
  assert.match(facts, /^ +7\t`pinax q \[--status S\] \[--json\]` lists the pages/m, 'the paragraph naming it, with its line number')
  assert.match(facts, /^ +13\tA page that `pinax q --json` would list/m, 'every paragraph naming it')
  assert.doesNotMatch(facts, /lints the links/, 'no paragraph that names another command')
  assert.match(facts, /^ +2\tpub trait PageUniverse \{$/m, 'the file declaring a port of the context')
  assert.match(facts, /^ +2\tpub trait StoreFiles \{$/m, 'and one another context defines')
  assert.match(facts, /^ +1\tpub fn query\(\) \{\}$/m, 'a published file, as origin/main has it')
  assert.doesNotMatch(facts, /on_the_branch_alone/, "never the checkout's text")
  assert.doesNotMatch(facts, /pub fn json\(\)/, 'never a helper module')
})

test('the same story on the same origin/main gives the same Read list and the same facts', () => {
  const w = reading('read-same')
  const first = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(first.status, 0, first.out + first.err)
  const one = builderFacts(w, first).split('\n').slice(3).join('\n')
  const second = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.deepEqual(JSON.parse(second.out).read, JSON.parse(first.out).read)
  assert.equal(builderFacts(w, second).split('\n').slice(3).join('\n'), one, 'the facts after their header, byte for byte')
})

test("the brief refuses a story, as not ready and naming the path, whose Read line names a file origin/main does not hold", () => {
  const w = reading('read-stale', { read: [{ path: 'crates/pinax-pages/src/moved.rs', why: 'where resolution was' }] })
  // The checkout has it; origin/main does not.
  onBranch(w, { 'crates/pinax-pages/src/moved.rs': 'pub fn moved() {}\n' })
  const brief = w.loop('brief', 'EP1', 'ST01')
  assert.equal(brief.status, 1, brief.out + brief.err)
  assert.match(brief.out + brief.err, /not ready/)
  assert.match(brief.out + brief.err, /crates\/pinax-pages\/src\/moved\.rs/)
  assert.ok(!fs.existsSync(path.join(w.records, 'brief.json')), 'no brief is written')
})

test("a published part holding every command module gives only the story's commands' modules, a hyphenated verb's by its Rust name", () => {
  const cli = { ...READ_TABLE.contexts[2], published: [{ part: 'commands', what: 'commands and flags', paths: ['crates/pinax-cli/src/args.rs', 'crates/pinax-cli/src/cmd/**'] }] }
  const w = world('read-commands', { declaration: { ...READ_TABLE, contexts: [READ_TABLE.contexts[0], READ_TABLE.contexts[1], cli, READ_TABLE.contexts[3]] } })
  atBase(w, { ...READ_BASE, 'crates/pinax-cli/src/cmd/rotate_log.rs': 'pub fn rotate_log() {}\n', 'crates/pinax-cli/src/args.rs': 'pub struct Args;\n', 'crates/pinax-cli/src/main.rs': 'fn main() {}\n' })
  w.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, contexts: ['Command line (composition root)'], commands: ['rotate-log'], read: [] } } })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const paths = JSON.parse(brief.out).read.map((r) => r.path)
  assert.deepEqual(paths, ['crates/pinax-cli/src/cmd/rotate_log.rs', 'crates/pinax-cli/src/main.rs', 'crates/pinax-cli/src/args.rs'], 'the module of `pinax rotate-log`, then the crate root and the published args, never another command module')
})

test('a Read line may name a directory with its trailing slash, and naming the glossary gives it whole', () => {
  const w = reading('read-dir-glossary', { read: [{ path: 'crates/pinax-pages/src/', why: 'the crate' }, { path: GLOSSARY, why: 'the whole language' }] })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const read = JSON.parse(brief.out).read
  assert.ok(read.some((r) => r.path === 'crates/pinax-pages/src' && r.directory), JSON.stringify(read))
  const glossary = read.find((r) => r.path === GLOSSARY)
  assert.equal(glossary?.why, 'the whole language')
  assert.equal(glossary.glossary, undefined, 'not the excerpt of its commands')
  assert.match(builderFacts(w, brief), /^ +10\t`pinax links \[--strict\]` lints the links/m, 'the whole glossary, a paragraph no command of the story names included')
})
