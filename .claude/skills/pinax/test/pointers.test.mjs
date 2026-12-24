// The build loop's offline tests of the brief's section, which names nothing outside the story's own (D-024, D-028, D-040): `scripts/dev test
// .claude/skills/pinax/test/pointers.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, GLOSSARY, RED, epicJson, atBase, storied, epicWith, reviewBy, briefText } from './harness.mjs'

const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
const flat = (s) => s.replace(/\s+/g, ' ')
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

test("the brief prints the story's section, never an instruction nor the glossary's entries, writes no facts file, and next goes straight to the tests", () => {
  const w = storied('pointers-brief', { commands: ['q'] })
  atBase(w, { [GLOSSARY]: GLOSSARY_TEXT })
  // An M story: no step stands between its brief and its tests, whatever its size.
  const said = epicJson()
  w.answers({ 'epic.json': { ...said, story: { ...said.story, size: 'M', size_reason: 'a command', commands: ['q'], section: { start: 3, end: 14 } } } })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const text = brief.err
  // The section: its epic's path and line range, then its text.
  const at = text.indexOf('section: docs/design/epics/ep01-a.md, lines 3–14\n')
  assert.ok(at >= 0, `the section's path and lines: ${text}`)
  const section = text.slice(at)
  assert.match(section, /^### ST01: A thing$/m, "the section's text")
  assert.match(section, /^- \*\*Done when\*\*:/m, 'whole')
  // No pointer at the glossary, no tools-first line: the tests reviewer and the general reviewer judge them (D-028).
  assert.doesNotMatch(text, /^glossary: /m, 'no glossary pointer')
  assert.doesNotMatch(text, /^tools first: /m, 'no tools-first instruction')
  assert.doesNotMatch(text, /lists the pages that pass every filter/, "never the glossary's text")
  // No facts file, no Read list, no scout.
  const record = JSON.parse(brief.out)
  for (const key of ['facts', 'facts_whole', 'read', 'unbuilt', 'scout_brief']) assert.equal(record[key], undefined, `the record has no ${key}`)
  assert.equal(record.models.scout, undefined, 'the brief sets no scout')
  assert.ok(!('reference' in record), 'no reference')
  assert.equal(record.pointers, undefined, 'no pointers')
  assert.doesNotMatch(text, /^(?:facts|scout): /m)
  const records = fs.readdirSync(w.records)
  for (const f of ['facts.md', 'scout-brief.md', 'scout.json', 'digest.md']) assert.ok(!records.includes(f), `no ${f}: ${records}`)
  assert.equal(record.next.step, 'tests', 'from the brief straight to the tests')
  assert.match(text, /^ST01: tests: /m)
  // No scout step is left in the loop.
  assert.equal(w.loop('scout', 'record', 'a1').status, 2, 'scout is no step of the loop')
})

test("ac119d: a story's briefs, the builder's and every reviewer's, name no brain, no missing reference and no gap", () => {
  const w = storied('pointers-alone', { commands: ['q'] })
  const said = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(said.status, 0, said.err)
  const texts = [['the build', said.out + said.err]]
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  reviewBy(w, w.records, 'tests', 't1')
  texts.push(['tests', briefText(w.records, 'tests')])
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': epicWith({ commands: ['q'] }).replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  for (const kind of ['general', 'docs', 'security', 'architecture']) {
    const made = w.loop('review', 'brief', kind)
    assert.equal(made.status, 0, `${kind}: ${made.err}`)
    texts.push([kind, briefText(w.records, kind)])
  }
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'high', title: 'a crash', where: 'crates/pinax-new/src/lib.rs:1', why: 'it panics' }])
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 { 1 }\n' }, 'fix(new): no crash')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  w.transcript([])
  for (const kind of ['fix', 'audit']) {
    const made = w.loop('review', 'brief', kind)
    assert.equal(made.status, 0, `${kind}: ${made.err}`)
    texts.push([kind, briefText(w.records, kind)])
  }
  for (const [kind, text] of texts) {
    assert.doesNotMatch(text, /brain/i, `${kind}'s brief names brain`)
    assert.doesNotMatch(text, /reference\.file|cites no lines|not there|the reference behaviour/i, `${kind}'s brief says something is missing`)
  }
})

test("ac119d: the loop's config names no reference", () => {
  const config = JSON.parse(read('.claude/skills/pinax/loop/config.json'))
  assert.ok(!('reference' in config), JSON.stringify(config.reference))
  assert.doesNotMatch(read('.claude/skills/pinax/loop/config.json'), /brain/i)
})

test("ac119d: a story that still holds the old line is read as any other: its section whole, the line no part of its outcome", () => {
  const line = "Brain's behaviour (brain.py lines): 2–4, 7."
  const w = storied('pointers-old-line', { more: line })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.ok(brief.err.includes(line), 'its section printed whole')
  assert.doesNotMatch(brief.err, /^brain: /m, 'and nothing else said of it')
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  reviewBy(w, w.records, 'tests', 't1')
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': epicWith({ more: line }).replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'audit', 'au1')
  const ready = w.loop('ready')
  assert.equal(ready.status, 0, ready.out + ready.err)
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  const body = fs.readFileSync(path.join(w.fake, 'pr-body'), 'utf8')
  assert.match(body, /^What the thing does\.$/m)
  assert.doesNotMatch(body, /brain/i)
})

test('no instruction to reach for a tool first reaches the builder: AGENTS.md rule 10 says it, the general reviewer judges it (D-028)', () => {
  const w = storied('pointers-tools')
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
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': epicWith().replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const general = flat(briefText(w.records, 'general'))
  assert.match(general, /what here does a tool, the standard library or a maintained crate already do\?/)
  assert.match(general, /A second mechanism beside one the context already has for the same job/, 'a duplicate mechanism is a finding (G2)')
  assert.match(general, /Each dependency the change adds, as the gate lists them below, is judged/, 'an added dependency is judged (G3)')
  assert.match(general, /- Dependencies the change adds \(the lock file's packages from outside the workspace, new since the base\): none\./)
})

test("ac119d: the format, the template and the loop ask for no line citing another program, and no open story holds one", () => {
  for (const rel of ['docs/design/epics/index.md', 'docs/design/epics/_template.md', '.claude/skills/pinax/README.md', '.claude/skills/pinax/skills/feat/SKILL.md', '.claude/skills/pinax/skills/review/SKILL.md', '.claude/skills/pinax/skills/drive/SKILL.md', '.claude/skills/pinax/skills/retro/SKILL.md', '.claude/agents/pinax-reader.md']) {
    assert.doesNotMatch(read(rel), /brain/i, `${rel} names brain`)
  }
  for (const n of fs.readdirSync(path.join(CHECKOUT, 'docs/design/epics')).filter((n) => /^ep\d+-.*\.md$/.test(n))) {
    const text = read(`docs/design/epics/${n}`)
    const reference = (text.split(/^## Reference$/m)[1] || '').split(/^## /m)[0]
    assert.doesNotMatch(reference, /brain\.py/, `${n}'s Reference`)
    for (const story of text.split(/^(?=### )/m).filter((s) => /^### /.test(s) && !/^- \*\*Status\*\*: done\b/m.test(s))) {
      assert.doesNotMatch(story, /^Brain's behaviour /m, `${n}: ${story.split('\n')[0]} is open and holds the line`)
    }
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
  for (const how of [/pinax-scout/, /port their cases/, /insta/, /cargo fmt/, /archcheck -- --write/, /the seams the criteria name/, /a helper several tests need/]) {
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
