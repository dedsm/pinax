// The build loop's offline tests of the skill that takes an idea to its stories: `scripts/dev test
// .claude/skills/pinax/test/idea.test.mjs`, and every file of the folder in scripts/check.d/loop. A document is proved
// by reading it: what each step asks of a session is judged by a session told to follow it, never here.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT } from './harness.mjs'

const IDEA = '.claude/skills/pinax/skills/idea/SKILL.md'
const DRIVE = '.claude/skills/pinax/skills/drive/SKILL.md'
const read = (rel) => {
  const file = path.join(CHECKOUT, rel)
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : ''
}
const flat = (rel) => read(rel).replace(/\s+/g, ' ')

test('ac242a: /pinax:idea is a skill a session can find, which takes the idea, and the loop names it', () => {
  assert.match(read(IDEA), /^---\ndescription: \S.*\nargument-hint: '<the idea>'\n---\n/, 'its frontmatter')
  for (const rel of ['.claude/skills/pinax/README.md', '.claude/skills/pinax/.claude-plugin/plugin.json', 'AGENTS.md', DRIVE]) {
    assert.match(read(rel), /\/pinax:idea\b/, `${rel} names it`)
  }
})

// Each step by what it is found by, then what else the criterion asks of it, between that and the next step.
const STEPS = [
  ['what it is for', /what (?:it|the idea) is for/i, /ordinary day/i, /what Pinax (?:has already|already has)/i],
  ['who does it already', /elsewhere|who does it/i, /library/i, /\btool\b/i, /how others solve/i, /never remembered|not remembered/i],
  ['the simplest version first', /simplest version first/i, /one or two others/i, /(?:what (?:it|each)|and what it) gives up/i],
  ['a trial', /\b(?:trial|measure)\b/i, /(?:answer is not known|nobody knows)/i, /(?:trial|tried|measured?)\b.{0,60}before any story/i],
  ['the design', /on one page/i, /drawn/i, /invented store/i, /approved|agree/i],
  ['the stories', /as few stories as/i, /one where the files and the outcome are the same/i, /\border\b/i],
  ['landed', /landed as specs/i, /drive\/spec-land/],
]

test('ac242a: the way from an idea to a story has each step, in its order, whole, each as far as the idea needs', () => {
  const text = flat(IDEA)
  assert.match(text, /only as far as the idea needs/i, 'how far each step goes')
  assert.match(text, /plain fault takes none of these steps/i, 'a plain fault takes none')
  // The steps are a numbered list, each with its name in bold.
  const said = text.split(/ (?=\d+\. \*\*)/).slice(1)
  assert.equal(said.length, STEPS.length, `the steps: ${said.map((s) => s.slice(0, 40)).join(' | ')}`)
  for (const [i, [what, ...clauses]] of STEPS.entries()) {
    for (const re of clauses) assert.match(said[i], re, `step ${i + 1}, ${what}`)
  }
})

test('ac242a: the way ends with the question whether to build, and starts nothing whatever the answer', () => {
  const end = flat(IDEA).split('## The end')[1] || ''
  assert.match(end, /ask whether to build/i, 'the question')
  assert.match(end, /ask whether to build.*(?:starts? nothing|then stop)/i, 'and nothing after it')
  assert.doesNotMatch(end, /drive\/start/, 'no build is started by it')
})

test('ac242a: the driver takes an idea the way the skill says, and has no way of its own', () => {
  const drive = flat(DRIVE)
  assert.match(drive, /idea.{0,80}goes the way `\/pinax:idea` says before a story/i, 'it follows the skill')
  assert.doesNotMatch(drive, /each second way to do one thing/, 'what the page holds is said once, in the skill')
})

test('ac242b: the skill says what went wrong when this was done by habit', () => {
  const text = flat(IDEA)
  assert.match(text, /more (?:was proposed )?than was asked/i, 'more than was asked for')
  assert.match(text, /code of our own where a tool/i, 'our own code where a tool was there')
  assert.match(text, /defences? against what .{0,60}never meets/i, 'a defence against what never happens')
})
