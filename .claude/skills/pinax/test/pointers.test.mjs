// The build loop's offline tests of the brief's section and pointers (D-024): `scripts/dev test
// .claude/skills/pinax/test/pointers.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, BASE, GLOSSARY, epicJson, atBase, porting } from './harness.mjs'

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

test("the brief prints the story's section and points at brain's cited lines and the glossary's entries, writes no facts file, and next goes straight to the tests", () => {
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
  // Brain's cited lines: a pointer naming the ranges and the file, never their text. An id, a code span and a decimal
  // cite none.
  const pointer = text.match(/^brain: lines ([^\n]*?) of (\S+):([^\n]*)$/m)
  assert.ok(pointer, `a brain pointer: ${text}`)
  assert.equal(pointer[1], '2–4, 7')
  assert.equal(pointer[2], brain)
  assert.match(pointer[3], /published language/, 'the behaviour to match where the glossary pins it')
  assert.match(pointer[3], /never code to translate/)
  assert.match(pointer[3], /when you write the tests/)
  assert.doesNotMatch(text, /brain line \d/, "never brain's text")
  // The glossary: where it has the story's commands, never its text.
  const glossary = text.match(/^glossary: ([^\n]*)$/m)
  assert.ok(glossary, `a glossary pointer: ${text}`)
  assert.match(glossary[1], new RegExp(`^${GLOSSARY.replace(/[.]/g, '\\.')}: \`pinax q\`: the Command-line surface at line 4; paragraphs naming them at lines 7, 13;`))
  assert.doesNotMatch(text, /lists the pages that pass every filter/, "never the glossary's text")
  // No facts file, no Read list, no scout.
  const record = JSON.parse(brief.out)
  for (const key of ['facts', 'facts_whole', 'read', 'unbuilt', 'scout_brief']) assert.equal(record[key], undefined, `the record has no ${key}`)
  assert.equal(record.models.scout, undefined, 'the brief sets no scout')
  assert.deepEqual(record.pointers.brain.ranges, [[2, 4], [7, 7]])
  assert.deepEqual(record.pointers.glossary.lines, [7, 13])
  assert.doesNotMatch(text, /^(?:facts|scout): /m)
  const records = fs.readdirSync(w.records)
  for (const f of ['facts.md', 'scout-brief.md', 'scout.json', 'digest.md']) assert.ok(!records.includes(f), `no ${f}: ${records}`)
  assert.equal(record.next.step, 'tests', 'from the brief straight to the tests')
  assert.match(text, /^next: tests: /m)
  // No scout step is left in the loop.
  assert.equal(w.loop('scout', 'record', 'a1').status, 2, 'scout is no step of the loop')
})

test("brain's cited lines are found by the config's pattern: a section citing brain on the old line cites none", () => {
  const w = porting('pointers-old-line', { ports: 'Ports (brain.py lines): 2–4.' })
  planted('pointers-old-line')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.match(brief.err, /^brain: its section cites no lines of brain's behaviour$/m)
  assert.equal(JSON.parse(brief.out).pointers.brain, null)
  assert.doesNotMatch(brief.err, /^glossary: /m, 'a story naming no command has no glossary pointer')
})

test('a brain.py not where the config says is named so, and the brief goes on', () => {
  const w = porting('pointers-no-brain', { brain: 'nowhere/brain.py' })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.match(brief.err, /^brain: lines 2–4, 7 of \S*nowhere\/brain\.py, not there \(the loop's config, reference\.file\):/m)
  assert.equal(JSON.parse(brief.out).next.step, 'tests')
})

test('the builder is told to reach for a tool before writing its own, in the brief and the feat skill', () => {
  const w = porting('pointers-tools')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  for (const [where, text] of [['the brief', brief.err], ['the feat skill', read('.claude/skills/pinax/skills/feat/SKILL.md')]]) {
    const said = flat(text)
    assert.match(said, /before writing a parser, a format, a matcher, a date or path routine, a worker pool or a test helper/, `${where}: what it asks before`)
    assert.match(said, /the standard library, a crate the workspace has, a maintained crate or a feature of git, git-crypt, gpg or dstask/, `${where}: what comes first`)
    assert.match(said, /our own code only where none does the job, with the reason in a comment where it is written/, `${where}: our own code only then`)
  }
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

test('the feat skill has the builder read the section, then brain and the glossary for its tests, and find the rest its own way, a scout its to start', () => {
  const skill = read('.claude/skills/pinax/skills/feat/SKILL.md')
  const step = flat(skill.split(/\n(?=\d+\. \*\*)/).find((s) => s.startsWith('1. **Brief**')) || '')
  assert.ok(step, 'the feat skill has its Brief step')
  assert.match(step, /Read the section/)
  assert.match(step, /read brain's cited lines and the glossary's entries when you write the tests/)
  assert.match(step, /Find the rest your own way/)
  assert.match(step, /`pinax-scout` \(the Agent tool, `subagent_type: pinax-scout`, description `scout`\) with a question/)
  assert.doesNotMatch(flat(skill), /facts file|scout record|digest\.md|Issue together the reads/, 'no facts file, no scout step, no P43')
  assert.match(flat(skill), /The loop's verdicts \(ready, red, the gate, a settled review, CI\) come from its scripts/)
  const scout = read('.claude/agents/pinax-scout.md')
  assert.match(scout, /^model: haiku$/m)
  assert.match(scout, /^tools: Bash, Read, Grep, Glob$/m, 'read-only')
  assert.match(flat(scout), /with a question/)
  const config = JSON.parse(read('.claude/skills/pinax/loop/config.json'))
  assert.equal(config.models.scout, undefined, 'no scout trial')
  assert.equal(config.facts, undefined, 'no facts file')
  assert.ok(!config.measures.list.some((m) => m.key === 'scout'), 'no scout measure')
  assert.ok(!fs.existsSync(path.join(CHECKOUT, '.claude/skills/pinax/loop/scout.mjs')))
  for (const rel of ['.claude/skills/pinax/README.md', 'AGENTS.md']) assert.match(flat(read(rel)), /D-024/, `${rel} names D-024`)
})
