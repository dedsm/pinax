// The build loop's offline tests of the facts file's order (ST86's AC126): `scripts/dev test
// .claude/skills/pinax/test/facts-order.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, EPIC, TABLE, epicJson, world, GLOSSARY, bulk, pubFns, atBase, builderFacts } from './harness.mjs'

// ST30's world (ST86's AC126): two cited ranges of brain.py, 431 lines, and the glossary's text of five commands, one
// of them (`check`) only touched, its paragraphs many; given, its title, its Read line, the files origin/main holds
// beside the glossary, and the glossary with `check`'s paragraphs before the others'.
const PORTS = "Brain's behaviour (brain.py lines): 13359–13762 (identity, claims, where, track), 9613–9639 (the store lines)."
const TITLE = 'Workspaces: where, track, ignore, snooze and where --hook'
const st30 = (name, { title = TITLE, read = [], texts = {}, checkFirst = false } = {}) => {
  const epic = EPIC.replace('### ST01: A thing', `### ST01: ${title}`).replace('What the thing does.', `What the thing does.\n\n${PORTS}`)
  const w = world(name, { epic, declaration: TABLE, config: (c) => { c.facts = { ...(c.facts || {}), reference: path.join(BASE, name, 'brain', 'brain.py') } } })
  const paragraph = (opening, tag, n) => [opening, ...bulk(n, tag).trimEnd().split('\n')].join('\n')
  const workspaces = [
    '### Workspaces',
    paragraph('`pinax where [--dir D] [--hook]` names the workspace of a folder.', 'w', 60),
    '',
    paragraph('`pinax track P` adds the workspace to the claims of P.', 't', 20),
    '',
    '`pinax ignore` and `pinax snooze [--days N]` record the other two answers.',
    '',
  ]
  const check = ['### Check', ...Array.from({ length: 8 }, (_, i) => [paragraph(`\`pinax check\` finds what rule ${i + 1} refuses.`, `k${i + 1}`, 30), '']).flat()]
  const glossary = [
    '# Glossary',
    '',
    '### Command-line surface',
    'pinax check [paths] [--strict] · where [--dir D] [--json] [--hook] · track P [--dir D] · ignore · snooze [--days N] · q [--json].',
    '',
    ...(checkFirst ? [...check, ...workspaces] : [...workspaces, ...check]),
  ].join('\n')
  atBase(w, { [GLOSSARY]: glossary, ...texts })
  fs.mkdirSync(path.join(BASE, name, 'brain'), { recursive: true })
  fs.writeFileSync(path.join(BASE, name, 'brain', 'brain.py'), bulk(15656, 'b'))
  const said = epicJson()
  said.story = { ...said.story, title, size: 'M', size_reason: 'one capability', contexts: ['Kernel'], commands: ['where', 'track', 'ignore', 'snooze', 'check'], read, section: { start: 3, end: epic.trimEnd().split('\n').length } }
  w.answers({ 'epic.json': said })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.ok(Buffer.byteLength(facts) <= 32768, `within 32 KB: ${Buffer.byteLength(facts)}`)
  return facts
}
// Both of brain's ranges, whole, before the glossary's text and every outline.
const brainWhole = (facts) => {
  assert.match(facts, /^### brain\.py lines 9613–9639 \(27 lines, 1080 bytes\)$/m, `the store lines whole: ${facts.slice(0, 4000)}`)
  assert.match(facts, /^### brain\.py lines 13359–13762 \(404 lines, 16160 bytes\)$/m, 'and the workspaces whole')
  for (const n of [9613, 9639, 13359, 13762]) assert.match(facts, new RegExp(`^ +${n}\\tb ${String(n).padStart(5, '0')} `, 'm'), `brain.py line ${n}`)
  assert.ok(facts.indexOf('\tb 13762 ') < facts.indexOf(`### \`${GLOSSARY}\``), "brain's lines before the glossary's text")
  assert.ok(facts.indexOf('\tb 13762 ') < facts.indexOf('## Outlined'), 'and before every outline')
}
const BUILT = ['names the workspace of a folder', 'w 00060 ', 'adds the workspace to the claims', 't 00020 ', 'record the other two answers']

// At 2e92d94 the glossary's text went first and left both ranges out.
test("brain's cited lines come whole before the glossary's text and every outline, and the text of a command the story only touches is cut first", () => {
  const facts = st30('facts-st30')
  brainWhole(facts)
  // The text of the commands its title names, whole; the text of `check`, which it only touches, cut first.
  for (const line of BUILT) assert.ok(facts.includes(line), `the glossary's text of the commands it builds: ${line}`)
  assert.doesNotMatch(facts, /\tk8 00030 /, 'the text of the command it only touches is cut')
  assert.match(facts, /Cut at a line's end/)
  // `check`'s paragraphs first in the glossary: the text of the commands it builds still comes first.
  const before = st30('facts-st30-check-first', { checkFirst: true })
  for (const line of BUILT) assert.ok(before.includes(line), `the commands it builds first, wherever the glossary has them: ${line}`)
  assert.doesNotMatch(before, /\tk8 00030 /)
})

test("brain's cited lines come first though the Read line names a command's own module, and the facts file stays within its bound", () => {
  const module = 'crates/pinax-cli/src/cmd/where.rs'
  const facts = st30('facts-st30-module', { read: [{ path: module, why: 'the closest command' }], texts: { [module]: pubFns(400, 'm') } })
  brainWhole(facts)
  assert.ok(facts.indexOf('\tb 13762 ') < facts.indexOf(`### \`${module}\``), "brain's lines before the module, though the list names it first")
})

test("a title that names none of its commands touches none: the glossary's text keeps the glossary's order", () => {
  const facts = st30('facts-st30-untitled', { title: 'Workspaces', checkFirst: true })
  brainWhole(facts)
  assert.match(facts, /\tk1 00030 /, "`check`'s text first, as the glossary has it")
  assert.doesNotMatch(facts, /\tw 00060 /, 'and the rest cut')
})
