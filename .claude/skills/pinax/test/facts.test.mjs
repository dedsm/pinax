// The build loop's offline tests of facts: `scripts/dev test .claude/skills/pinax/test/facts.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, BASE, epicJson, world, GLOSSARY, bulk, pubFns, atBase, porting, builderFacts, READ_TABLE, READ_BASE, reading } from './harness.mjs'

test("the brief writes the builder's facts to one file: the story's section, its Read list's text and the brain.py lines its section cites, numbered", () => {
  const w = porting('facts-whole', ['crates/pinax-kernel/src/lib.rs', 'crates/pinax-kernel/src', 'assets/logo.png'], {
    texts: { 'assets/logo.png': Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x00, 0x00, 0x01, 0x02]) },
  })
  fs.mkdirSync(path.join(BASE, 'facts-whole', 'brain'), { recursive: true })
  fs.writeFileSync(path.join(BASE, 'facts-whole', 'brain', 'brain.py'), Array.from({ length: 10 }, (_, i) => `brain line ${i + 1}`).join('\n') + '\n')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +3\t### ST01: A thing$/m, "the story's section, with the epic's line numbers")
  assert.match(facts, /^ +\d+\tBrain's behaviour \(brain\.py lines\): 2–4, 7/m)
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

test("the facts file gives brain's cited lines as the behaviour to match at the published language, never code to translate, found by the config's pattern", () => {
  const w = porting('facts-behaviour', ['crates/pinax-kernel/src/lib.rs'])
  fs.mkdirSync(path.join(BASE, 'facts-behaviour', 'brain'), { recursive: true })
  fs.writeFileSync(path.join(BASE, 'facts-behaviour', 'brain', 'brain.py'), Array.from({ length: 10 }, (_, i) => `brain line ${i + 1}`).join('\n') + '\n')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  const heading = facts.match(/^## Brain's behaviour to match\b[^\n]*\n\n([^\n]+)/m)
  assert.ok(heading, `a heading calls the cited lines brain's behaviour to match: ${facts}`)
  assert.match(heading[1], /published language/, 'matched where the glossary pins it')
  assert.match(heading[1], /never code to translate/)
  assert.match(heading[1], /only where the published result depends on them/, "brain's loops, parsers and types carried over only where the result needs them")
  assert.ok(facts.indexOf(heading[0]) < facts.indexOf('\tbrain line 2'), 'the cited lines under it')

  // A section citing brain on the old line cites nothing: the config's pattern names the line.
  const old = porting('facts-old-line', ['crates/pinax-kernel/src/lib.rs'], { ports: 'Ports (brain.py lines): 2–4.' })
  fs.mkdirSync(path.join(BASE, 'facts-old-line', 'brain'), { recursive: true })
  fs.writeFileSync(path.join(BASE, 'facts-old-line', 'brain', 'brain.py'), 'brain line 1\nbrain line 2\nbrain line 3\nbrain line 4\n')
  const was = old.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(was.status, 0, was.err)
  const said = builderFacts(old, was)
  assert.match(said, /Its section cites no lines of brain\.py/)
  assert.doesNotMatch(said, /\tbrain line 2$/m)
})

test('the builder is told to reach for a tool before writing its own, in the facts file and the feat skill', () => {
  const w = porting('facts-tools', ['crates/pinax-kernel/src/lib.rs'])
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const flat = (s) => s.replace(/\s+/g, ' ')
  const skill = fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/skills/feat/SKILL.md'), 'utf8')
  for (const [where, text] of [['the facts file', builderFacts(w, brief)], ['the feat skill', skill]]) {
    const said = flat(text)
    assert.match(said, /before writing a parser, a format, a matcher, a date or path routine, a worker pool or a test helper/, `${where}: what it asks before`)
    assert.match(said, /the standard library, a crate the workspace has, a maintained crate or a feature of git, git-crypt, gpg or dstask/, `${where}: what comes first`)
    assert.match(said, /our own code only where none does the job, with the reason in a comment where it is written/, `${where}: our own code only then`)
  }
})

test("no epic, the template or the loop holds the old line citing brain, and the format, the template and each epic's Reference name the new one", () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const epics = fs.readdirSync(path.join(CHECKOUT, 'docs/design/epics')).filter((n) => n.endsWith('.md'))
  for (const n of epics) assert.doesNotMatch(read(`docs/design/epics/${n}`), /^Ports \(brain\.py lines\):/m, `${n} holds no Ports line`)
  const cited = epics.flatMap((n) => read(`docs/design/epics/${n}`).match(/^Brain's behaviour \(brain\.py lines\):/gm) || [])
  assert.ok(cited.length >= 45, `every story of EP1 to EP15 cites brain on the new line: ${cited.length}`)
  const loop = ['loop', 'skills'].flatMap((d) => fs.readdirSync(path.join(CHECKOUT, '.claude/skills/pinax', d), { recursive: true }).map((f) => `.claude/skills/pinax/${d}/${f}`))
  for (const rel of [...loop, '.claude/skills/pinax/README.md'].filter((f) => /\.(mjs|json|md)$/.test(f))) {
    assert.doesNotMatch(read(rel), /Ports \(brain\.py lines\):/, `${rel} holds no Ports line`)
  }
  assert.match(read('docs/design/epics/_template.md'), /^Brain's behaviour \(brain\.py lines\): /m, "the template's story cites brain on the line")
  const format = read('docs/design/epics/index.md').replace(/\s+/g, ' ')
  assert.match(format, /`Brain's behaviour \(brain\.py lines\):`/, 'the format names the line')
  for (const n of epics.filter((n) => /^ep(0\d|1[0-5])-/.test(n))) {
    const reference = (read(`docs/design/epics/${n}`).split(/^## Reference$/m)[1] || '').split(/^## /m)[0]
    assert.match(reference, /the brain\.py lines whose behaviour (?:it|they) match/, `${n}'s Reference`)
    assert.doesNotMatch(reference, /lines it ports/, `${n}'s Reference`)
  }
})

test('the facts file stays within 32 KB: a Read file that does not fit what is left is outlined and named so', () => {
  const files = ['crates/pinax-kernel/src/a.rs', 'crates/pinax-kernel/src/b.rs', 'crates/pinax-kernel/src/e.rs']
  // 200 lines (8,000 bytes) whole; 1,001 lines (40,017 bytes) past 32 KB, outlined; 10 lines whole after it.
  const texts = { [files[0]]: pubFns(200, 'a'), [files[1]]: `${bulk(1000, 'b')}pub fn last() {}\n`, [files[2]]: pubFns(10, 'e') }
  const w = porting('facts-bounds', files, { texts })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.ok(Buffer.byteLength(facts) <= 32768, `the facts file stays within 32 KB: ${Buffer.byteLength(facts)} bytes`)
  assert.match(facts, /^ +200\tpub fn a_00200\(\) \{\} /m, 'a Read file that fits is printed whole')
  assert.match(facts, /^### `crates\/pinax-kernel\/src\/b\.rs` \(1001 lines, 40017 bytes\)[^\n]*outlined/m, 'one that does not is outlined, with its size, and named so')
  assert.match(facts, /^- line 1001: pub fn last$/m, 'its public items by line')
  assert.doesNotMatch(facts, /\tb 0\d{4} /, 'never its text')
  assert.match(facts, /^ +10\tpub fn e_00010\(\) \{\} /m, 'a Read file after it that fits is still printed whole')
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
  assert.match(step, /prints whole/, 'what it prints whole')
  assert.match(step, /outline/, 'what it outlines')
  assert.match(step, /ranges? (?:you|it) needs?/, 'an outlined file opened at the ranges the builder needs')
  const readme = fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/README.md'), 'utf8')
  const facts = readme.split(/\n(?=- `)/).find((s) => s.startsWith('- `facts`'))
  assert.ok(facts, "the README's config has its facts entry")
  assert.match(facts, /prints whole/)
  assert.match(facts, /outline/)
  assert.match(facts, /ranges? (?:the builder|it) needs/)
})

test('a cited range of brain.py is cut at a line where the 32 KB end, with where it stopped, and one after it is named alone', () => {
  const w = porting('facts-ranges', ['crates/pinax-kernel/src/lib.rs'], { ports: "Brain's behaviour (brain.py lines): 1–1000, 2001–3000." })
  fs.mkdirSync(path.join(BASE, 'facts-ranges', 'brain'), { recursive: true })
  const brain = path.join(BASE, 'facts-ranges', 'brain', 'brain.py')
  fs.writeFileSync(brain, bulk(8000, 'p'))
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.ok(Buffer.byteLength(facts) <= 32768, `the facts file stays within 32 KB: ${Buffer.byteLength(facts)} bytes`)
  const cut = facts.match(/brain\.py lines 1–1000 \(1000 lines, 40000 bytes\): cut[^\n]*stopped at line (\d+)[^\n]*read on from line (\d+) of [^\n]*brain\.py/)
  assert.ok(cut, `its line count, where it stopped and where the rest is: ${facts.slice(0, 2000)}`)
  const last = Number(cut[1])
  assert.equal(Number(cut[2]), last + 1)
  assert.match(facts, new RegExp(`^ +${last}\\tp ${String(last).padStart(5, '0')} `, 'm'), 'given to the line it stopped at')
  assert.doesNotMatch(facts, new RegExp(`^ +${last + 1}\\tp `, 'm'), 'and no further')
  assert.match(facts, /brain\.py lines 2001–3000: left out, 40000 bytes, 1000 lines/, 'a range past the 32 KB named with its size and line count')
  assert.doesNotMatch(facts, /\tp 02001 /, 'and never printed')
  assert.match(facts, /^### `crates\/pinax-kernel\/src\/lib\.rs`/m, 'the Read file still named, printed or outlined')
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
  assert.match(facts, /^### `crates\/pinax-cli\/src\/cmd\/q\.rs` \(1 line, 14 bytes\): the module of `pinax q`/m, "the command's module, outlined: its path, size and why")
  assert.match(facts, /^- line 1: pub fn q$/m, 'its public items by line')
  assert.doesNotMatch(facts, /^ +1\tpub fn q\(\) \{\}$/m, 'never its text')
  assert.match(facts, /^ +1\t\[workspace\]$/m, 'a file its Read line names, printed whole')
  assert.match(facts, /(?<!pinax )q \[--status S\] \[--json\]/, "the verb's entry in the Command-line surface")
  assert.match(facts, /^ +7\t`pinax q \[--status S\] \[--json\]` lists the pages/m, 'the paragraph naming it, with its line number')
  assert.match(facts, /^ +13\tA page that `pinax q --json` would list/m, 'every paragraph naming it')
  assert.doesNotMatch(facts, /lints the links/, 'no paragraph that names another command')
  assert.match(facts, /^### `crates\/pinax-pages\/src\/lib\.rs` \(2 lines, 30 bytes\): the crate root of Pages\n\n- line 1: pub mod ports\n- line 2: pub mod query\n/m, 'the crate root, outlined')
  assert.match(facts, /^- line 2: pub trait PageUniverse$/m, 'the file declaring a port of the context, outlined')
  assert.match(facts, /^- line 2: pub trait StoreFiles$/m, 'and one another context defines')
  assert.doesNotMatch(facts, /fn pages\(&self\)|The pages a store holds/, 'never their text')
  assert.match(facts, /^### `crates\/pinax-pages\/src\/query\.rs` \(1 line, 18 bytes\)[^\n]*\n\n- line 1: pub fn query$/m, 'a published file, outlined as origin/main has it')
  assert.doesNotMatch(facts, /on_the_branch_alone/, "never the checkout's text, nor its items")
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

test('every other file the brief computes is outlined: its path, size and why, a Rust file\'s pub items and a script\'s exports by line, never their text; a generated file by its path and size alone', () => {
  const pages = { ...READ_TABLE.contexts[1], published: [{ part: 'output', what: 'text and --json output outside the contracts', paths: ['crates/pinax-pages/src/query.rs', 'crates/pinax-pages/clippy.toml'] }] }
  const tooling = { ...READ_TABLE.contexts[3], published: [{ part: 'loop', what: 'the loop', paths: ['scripts/tool.mjs'] }] }
  const w = world('facts-outline', { declaration: { ...READ_TABLE, contexts: [READ_TABLE.contexts[0], pages, READ_TABLE.contexts[2], tooling] } })
  atBase(w, {
    ...READ_BASE,
    'crates/pinax-pages/src/query.rs': [
      '//! Queries.',
      'pub struct Query {',
      '    pub field_text: u8,',
      '}',
      'pub(crate) fn hidden_item() {}',
      'impl Query {',
      '    pub fn method(&self) -> u8 { self.field_text }',
      '}',
      'pub use crate::ports::PageUniverse;',
      'pub const LIMIT: usize = 3;',
      '',
    ].join('\n'),
    'crates/pinax-pages/clippy.toml': 'disallowed-methods = ["std::fs::read"]\n',
    'scripts/tool.mjs': ['export const alpha = 1', 'const hidden_const = 2', 'export function beta() { return hidden_const }', 'export default beta', ''].join('\n'),
  })
  w.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, contexts: ['Pages', 'Build and verification'], commands: [], read: [{ path: 'Cargo.toml', why: 'the workspace' }] } } })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +1\t\[workspace\]$/m, 'the Read line\'s file printed whole')
  assert.match(facts, /^### `crates\/pinax-pages\/src\/query\.rs` \(10 lines, \d+ bytes\): Pages publishes text and --json output outside the contracts in it/m)
  for (const item of ['line 2: pub struct Query', 'line 7: pub fn method', 'line 9: pub use crate::ports::PageUniverse', 'line 10: pub const LIMIT']) {
    assert.match(facts, new RegExp(`^- ${item.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}$`, 'm'), item)
  }
  assert.doesNotMatch(facts, /hidden_item|field_text|Queries\./, 'neither a crate-private item nor any text')
  assert.match(facts, /^### `scripts\/tool\.mjs` \(4 lines, \d+ bytes\): Build and verification publishes the loop in it/m)
  for (const item of ['line 1: export const alpha', 'line 3: export function beta', 'line 4: export default']) assert.match(facts, new RegExp(`^- ${item}`, 'm'), item)
  assert.doesNotMatch(facts, /hidden_const/, 'never what it does not export, nor its text')
  assert.match(facts, /^### `crates\/pinax-pages\/clippy\.toml` \(39 bytes\)[^\n]*generated/m, 'a generated file by its path and size')
  assert.doesNotMatch(facts, /disallowed-methods/, 'never its text')
  assert.ok(Buffer.byteLength(facts) <= 32768)
})

test("a Read line naming a glossary past 32 KB still gives the text of the story's commands", () => {
  const w = reading('read-glossary-long', { read: [{ path: GLOSSARY, why: 'the whole language' }] })
  atBase(w, { [GLOSSARY]: `${READ_BASE[GLOSSARY]}\n## Filler\n\n${bulk(1000, 'g')}` }, 'chore: a long glossary')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const facts = builderFacts(w, brief)
  assert.ok(Buffer.byteLength(facts) <= 32768, `within 32 KB: ${Buffer.byteLength(facts)}`)
  assert.match(facts, /^ +7\t`pinax q \[--status S\] \[--json\]` lists the pages/m, "the paragraph naming its command, with its line number")
  assert.match(facts, /(?<!pinax )q \[--status S\] \[--json\]/, "the verb's entry in the Command-line surface")
  assert.doesNotMatch(facts, /lints the links/, 'not the whole glossary, which does not fit')
})

test('two Read files that each fit 32 KB but not together: the first printed whole, the second outlined and named so', () => {
  const files = ['crates/pinax-kernel/src/a.rs', 'crates/pinax-kernel/src/b.rs']
  // 500 lines (20,000 bytes) each.
  const w = porting('facts-together', files, { texts: { [files[0]]: pubFns(500, 'a'), [files[1]]: pubFns(500, 'b') } })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.ok(Buffer.byteLength(facts) <= 32768, `within 32 KB: ${Buffer.byteLength(facts)}`)
  assert.match(facts, /^ +500\tpub fn a_00500\(\) \{\} /m, 'the first whole')
  assert.match(facts, /^### `crates\/pinax-kernel\/src\/b\.rs` \(500 lines, 20000 bytes\)[^\n]*outlined/m, 'the second outlined and named so')
  assert.doesNotMatch(facts, /\tpub fn b_00001/, 'never its text')
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(w.records, 'brief.json'), 'utf8')).facts_whole, [files[0]], 'the brief records the file it printed whole')
})

test('many Read files whose outlines alone pass 32 KB: their items go, and the facts file stays within it', () => {
  const files = Array.from({ length: 24 }, (_, i) => `crates/pinax-kernel/src/m${String(i).padStart(2, '0')}.rs`)
  const w = porting('facts-many', files, { texts: Object.fromEntries(files.map((f, i) => [f, pubFns(100, String.fromCharCode(97 + (i % 26)))])) })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.ok(Buffer.byteLength(facts) <= 32768, `within 32 KB: ${Buffer.byteLength(facts)}`)
  for (const f of files) assert.ok(facts.includes(`\`${f}\``), `${f} named`)
  assert.match(facts, /^### `crates\/pinax-kernel\/src\/m23\.rs` \(100 lines, 4000 bytes\)[^\n]*outlined/m, 'the last outlined and named so')
})
