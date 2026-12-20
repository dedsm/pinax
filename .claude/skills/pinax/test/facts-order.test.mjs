// The build loop's offline tests of the facts file's order (ST86's AC126): `scripts/dev test
// .claude/skills/pinax/test/facts-order.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, EPIC, TABLE, epicJson, world, GLOSSARY, bulk, atBase, builderFacts } from './harness.mjs'

// ST30's case (ST86's AC126): two cited ranges of brain.py, 431 lines, and the glossary's text of five commands, one
// of them (`check`) only touched, its paragraphs many. At 2e92d94 the glossary's text went first and left both ranges
// out.
test("brain's cited lines come whole before the glossary's text and every outline, and the text of a command the story only touches is cut first", () => {
  const name = 'facts-st30'
  const title = 'Workspaces: where, track, ignore, snooze and where --hook'
  const ports = "Brain's behaviour (brain.py lines): 13359–13762 (identity, claims, where, track), 9613–9639 (the store lines)."
  const epic = EPIC.replace('### ST01: A thing', `### ST01: ${title}`).replace('What the thing does.', `What the thing does.\n\n${ports}`)
  const w = world(name, { epic, declaration: TABLE, config: (c) => { c.facts = { ...(c.facts || {}), reference: path.join(BASE, name, 'brain', 'brain.py') } } })
  const paragraph = (opening, tag, n) => [opening, ...bulk(n, tag).trimEnd().split('\n')].join('\n')
  const glossary = [
    '# Glossary',
    '',
    '### Command-line surface',
    'pinax check [paths] [--strict] · where [--dir D] [--json] [--hook] · track P [--dir D] · ignore · snooze [--days N] · q [--json].',
    '',
    '### Workspaces',
    paragraph('`pinax where [--dir D] [--hook]` names the workspace of a folder.', 'w', 60),
    '',
    paragraph('`pinax track P` adds the workspace to the claims of P.', 't', 20),
    '',
    '`pinax ignore` and `pinax snooze [--days N]` record the other two answers.',
    '',
    '### Check',
    ...Array.from({ length: 8 }, (_, i) => [paragraph(`\`pinax check\` finds what rule ${i + 1} refuses.`, `k${i + 1}`, 30), '']).flat(),
  ].join('\n')
  atBase(w, { [GLOSSARY]: glossary })
  fs.mkdirSync(path.join(BASE, name, 'brain'), { recursive: true })
  fs.writeFileSync(path.join(BASE, name, 'brain', 'brain.py'), bulk(15656, 'b'))
  const said = epicJson()
  said.story = { ...said.story, title, size: 'M', size_reason: 'one capability', contexts: ['Kernel'], commands: ['where', 'track', 'ignore', 'snooze', 'check'], section: { start: 3, end: epic.trimEnd().split('\n').length } }
  w.answers({ 'epic.json': said })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.ok(Buffer.byteLength(facts) <= 32768, `within 32 KB: ${Buffer.byteLength(facts)}`)
  assert.match(facts, /^### brain\.py lines 9613–9639 \(27 lines, 1080 bytes\)$/m, `the store lines whole: ${facts.slice(0, 4000)}`)
  assert.match(facts, /^### brain\.py lines 13359–13762 \(404 lines, 16160 bytes\)$/m, 'and the workspaces whole')
  for (const n of [9613, 9639, 13359, 13762]) assert.match(facts, new RegExp(`^ +${n}\\tb ${String(n).padStart(5, '0')} `, 'm'), `brain.py line ${n}`)
  assert.ok(facts.indexOf('\tb 13762 ') < facts.indexOf('names the workspace of a folder'), "brain's lines before the glossary's text")
  assert.ok(facts.indexOf('\tb 13762 ') < facts.indexOf('## Outlined'), 'and before every outline')
  // The text of the commands its title names, whole; the text of `check`, which it only touches, cut first.
  for (const line of ['names the workspace of a folder', 'w 00060 ', 'adds the workspace to the claims', 't 00020 ', 'record the other two answers']) {
    assert.ok(facts.includes(line), `the glossary's text of the commands it builds: ${line}`)
  }
  assert.doesNotMatch(facts, /\tk8 00030 /, "the text of the command it only touches is cut")
  assert.match(facts, /Cut at a line's end/)
})
