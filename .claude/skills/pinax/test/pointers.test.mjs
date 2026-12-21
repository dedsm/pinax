// The build loop's offline tests of the brief's section and its brain reference (D-024, D-028): `scripts/dev test
// .claude/skills/pinax/test/pointers.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, BASE, GLOSSARY, RED, epicJson, atBase, porting, portingEpic, reviewBy, briefText } from './harness.mjs'

const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
const flat = (s) => s.replace(/\s+/g, ' ')
// Brain's planted lines, each saying its number, where the world's config says brain is.
const planted = (name, n = 10) => {
  fs.mkdirSync(path.join(BASE, name, 'brain'), { recursive: true })
  fs.writeFileSync(path.join(BASE, name, 'brain', 'brain.py'), Array.from({ length: n }, (_, i) => `brain line ${i + 1}`).join('\n') + '\n')
  return path.join(BASE, name, 'brain', 'brain.py')
}
// A glossary whose Command-line surface names `pinax q` at line 4, and whose paragraphs name it as a command at 7 and 13.
const GLOSSARY_TEXT = [
  '# Glossary',
  '',
  '### Command-line surface',
  'pinax check [paths] [--strict] · q [--status S] [--json] · links [--to P] [--json] · version [--stamp].',
  '',
  '### Query',
  '`pinax q [--status S] [--json]` lists the pages that pass every filter.',
  '',
  '### Links',
  '`pinax links [--strict]` lints the links; a page reader, as `pinax version` is not.',
  '',
  '### Check',
  'A page that `pinax q --json` would list is checked too.',
  '',
].join('\n')

test("the brief prints the story's section and brain's cited lines as a reference, never an instruction nor the glossary's entries, writes no facts file, and next goes straight to the tests", () => {
  const w = porting('pointers-brief', { commands: ['q'] })
  const brain = planted('pointers-brief')
  atBase(w, { [GLOSSARY]: GLOSSARY_TEXT })
  // An M story: no step stands between its brief and its tests, whatever its size.
  const said = epicJson()
  w.answers({ 'epic.json': { ...said, story: { ...said.story, size: 'M', size_reason: 'a command', commands: ['q'], section: { start: 3, end: 16 } } } })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const text = brief.err
  // The section: its epic's path and line range, then its text.
  const at = text.indexOf('section: docs/design/epics/ep01-a.md, lines 3–16\n')
  assert.ok(at >= 0, `the section's path and lines: ${text}`)
  const section = text.slice(at)
  assert.match(section, /^### ST01: A thing$/m, "the section's text")
  assert.match(section, /^- \*\*Done when\*\*:/m, 'whole')
  // Brain's cited lines: a reference naming the ranges and the file, never their text, and no instruction (D-028). An
  // id, a code span and a decimal cite none.
  const reference = text.match(/^brain: lines ([^\n]*?) of (\S+) ([^\n]*)$/m)
  assert.ok(reference, `a brain reference: ${text}`)
  assert.equal(reference[1], '2–4, 7')
  assert.equal(reference[2], brain)
  assert.match(reference[3], /^define the behaviour at the published language/)
  assert.match(reference[3], /never code to translate/)
  assert.doesNotMatch(reference[3], /read them|when you write/, 'no instruction to the builder')
  assert.doesNotMatch(text, /brain line \d/, "never brain's text")
  // No pointer at the glossary, no tools-first line: the tests reviewer and the general reviewer judge them (D-028).
  assert.doesNotMatch(text, /^glossary: /m, 'no glossary pointer')
  assert.doesNotMatch(text, /^tools first: /m, 'no tools-first instruction')
  assert.doesNotMatch(text, /lists the pages that pass every filter/, "never the glossary's text")
  // No facts file, no Read list, no scout.
  const record = JSON.parse(brief.out)
  for (const key of ['facts', 'facts_whole', 'read', 'unbuilt', 'scout_brief']) assert.equal(record[key], undefined, `the record has no ${key}`)
  assert.equal(record.models.scout, undefined, 'the brief sets no scout')
  assert.deepEqual(record.reference.ranges, [[2, 4], [7, 7]])
  assert.equal(record.pointers, undefined, 'no pointers')
  assert.doesNotMatch(text, /^(?:facts|scout): /m)
  const records = fs.readdirSync(w.records)
  for (const f of ['facts.md', 'scout-brief.md', 'scout.json', 'digest.md']) assert.ok(!records.includes(f), `no ${f}: ${records}`)
  assert.equal(record.next.step, 'tests', 'from the brief straight to the tests')
  assert.match(text, /^ST01: tests: /m)
  // No scout step is left in the loop.
  assert.equal(w.loop('scout', 'record', 'a1').status, 2, 'scout is no step of the loop')
})

test("brain's cited lines are found by the config's pattern: a section citing brain on the old line cites none", () => {
  const w = porting('pointers-old-line', { ports: 'Ports (brain.py lines): 2–4.' })
  planted('pointers-old-line')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.match(brief.err, /^brain: its section cites no lines of brain's behaviour$/m)
  assert.equal(JSON.parse(brief.out).reference, null)
})

test('a brain.py not where the config says is named so, and the brief goes on', () => {
  const w = porting('pointers-no-brain', { brain: 'nowhere/brain.py' })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.match(brief.err, /^brain: lines 2–4, 7 of \S*nowhere\/brain\.py, not there \(the loop's config, reference\.file\) define the behaviour/m)
  assert.equal(JSON.parse(brief.out).next.step, 'tests')
})

test('no instruction to reach for a tool first reaches the builder: AGENTS.md rule 10 says it, the general reviewer judges it (D-028)', () => {
  const w = porting('pointers-tools')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  for (const [where, text] of [['the brief', brief.err], ['the feat skill', read('.claude/skills/pinax/skills/feat/SKILL.md')]]) {
    assert.doesNotMatch(flat(text), /before writing a parser|Tools first|tools first/, `${where} says no tools-first`)
  }
  assert.match(flat(read('AGENTS.md')), /Established libraries and tools before our own code/, 'rule 10 stays')
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  reviewBy(w, w.records, 'tests', 't1')
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': portingEpic().replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const general = flat(briefText(w.records, 'general'))
  assert.match(general, /what here does a tool, the standard library or a maintained crate already do\?/)
  assert.match(general, /A second mechanism beside one the context already has for the same job/, 'a duplicate mechanism is a finding (G2)')
  assert.match(general, /Each dependency the change adds, as the gate lists them below, is judged/, 'an added dependency is judged (G3)')
  assert.match(general, /- Dependencies the change adds \(the lock file's packages from outside the workspace, new since the base\): none\./)
})

test("no epic, the template or the loop holds the old line citing brain, and the format, the template and each epic's Reference name the new one", () => {
  const epics = fs.readdirSync(path.join(CHECKOUT, 'docs/design/epics')).filter((n) => n.endsWith('.md'))
  for (const n of epics) assert.doesNotMatch(read(`docs/design/epics/${n}`), /^Ports \(brain\.py lines\):/m, `${n} holds no Ports line`)
  const cited = epics.flatMap((n) => read(`docs/design/epics/${n}`).match(/^Brain's behaviour \(brain\.py lines\):/gm) || [])
  assert.ok(cited.length >= 45, `every story of EP1 to EP15 cites brain on the new line: ${cited.length}`)
  const loop = ['loop', 'skills'].flatMap((d) => fs.readdirSync(path.join(CHECKOUT, '.claude/skills/pinax', d), { recursive: true }).map((f) => `.claude/skills/pinax/${d}/${f}`))
  for (const rel of [...loop, '.claude/skills/pinax/README.md'].filter((f) => /\.(mjs|json|md)$/.test(f))) {
    assert.doesNotMatch(read(rel), /Ports \(brain\.py lines\):/, `${rel} holds no Ports line`)
  }
  assert.match(read('docs/design/epics/_template.md'), /^Brain's behaviour \(brain\.py lines\): /m, "the template's story cites brain on the line")
  assert.match(flat(read('docs/design/epics/index.md')), /`Brain's behaviour \(brain\.py lines\):`/, 'the format names the line')
  for (const n of epics.filter((n) => /^ep(0\d|1[0-5])-/.test(n))) {
    const reference = (read(`docs/design/epics/${n}`).split(/^## Reference$/m)[1] || '').split(/^## /m)[0]
    assert.match(reference, /the brain\.py lines whose behaviour (?:it|they) match/, `${n}'s Reference`)
    assert.doesNotMatch(reference, /lines it ports/, `${n}'s Reference`)
  }
})

test('no open story names files to read, the format has no Read field, and its Contexts choose no files (D-024)', () => {
  const format = flat(read('docs/design/epics/index.md'))
  assert.doesNotMatch(format, /- \*\*Read\*\* \(optional\)/, 'the format has no Read field')
  assert.match(format, /they never choose the files the builder reads, which is the builder's to find \(D-024\)/)
  assert.doesNotMatch(read('docs/design/epics/_template.md'), /^- \*\*Read\*\*:/m, 'the template names none')
  for (const n of fs.readdirSync(path.join(CHECKOUT, 'docs/design/epics')).filter((n) => /^ep\d+-.*\.md$/.test(n))) {
    for (const story of read(`docs/design/epics/${n}`).split(/^(?=### )/m).filter((s) => /^### /.test(s))) {
      if (/^- \*\*Status\*\*: done\b/m.test(story)) continue
      assert.doesNotMatch(story, /^- \*\*Read\*\*:/m, `${n}: ${story.split('\n')[0]} is open and names files to read`)
    }
  }
})

test('the feat skill tells the builder no way to build: no reading list, no scout, no test recipe, and the loop keeps its verdicts (D-028)', () => {
  const skill = flat(read('.claude/skills/pinax/skills/feat/SKILL.md'))
  for (const how of [/read brain's cited lines/, /pinax-scout/, /port their cases/, /insta/, /cargo fmt/, /archcheck -- --write/, /the seams the criteria name/, /a helper several tests need/]) {
    assert.doesNotMatch(skill, how, `the skill holds no how-to: ${how}`)
  }
  assert.match(skill, /each named for it \(`ac<n>_\.\.\.`\)/, 'the tests are named for their criteria, which red checks')
  assert.match(skill, /The loop's verdicts \(ready, red, the gate, a settled review, CI\) come from its scripts/)
  assert.match(skill, /Do not run a retro/, 'the parent session runs retros')
  assert.ok(!fs.existsSync(path.join(CHECKOUT, '.claude/agents/pinax-scout.md')), 'no scout agent')
  const config = JSON.parse(read('.claude/skills/pinax/loop/config.json'))
  assert.equal(config.models.scout, undefined, 'no scout trial')
  assert.equal(config.facts, undefined, 'no facts file')
  assert.ok(!config.measures.list.some((m) => m.key === 'scout'), 'no scout measure')
  assert.ok(!fs.existsSync(path.join(CHECKOUT, '.claude/skills/pinax/loop/scout.mjs')))
  for (const rel of ['.claude/skills/pinax/README.md', 'AGENTS.md']) assert.match(flat(read(rel)), /D-028/, `${rel} names D-028`)
})

test("the brief's brain line is the story's own reference, whole: a paragraph wrapped over lines, and nothing else of the section", async () => {
  const { citedOf } = await import(path.join(CHECKOUT, '.claude/skills/pinax/loop/brief.mjs'))
  const cfg = JSON.parse(read('.claude/skills/pinax/loop/config.json'))
  const section = [
    '### ST01: A thing',
    '',
    'What it does, as brain does at 900–950 in prose that is no reference.',
    '',
    "Brain's behaviour (brain.py lines): 4752–4894, 4946–5192 (minus the",
    'hook at 5000–5010, ids D-001 and N2 and `[12]`), 6100, and 5193.',
    '- **Size**: S',
    'Lines 7000–7001 after the field are another paragraph.',
  ].join('\n')
  assert.deepEqual(citedOf(cfg, section), [[4752, 4894], [4946, 5193], [6100, 6100]])
  // A ratio's denominator is no line of brain's.
  assert.deepEqual(citedOf(cfg, "Brain's behaviour (brain.py lines): 10–12, in 3/4 of its cases."), [[10, 12]])
})
