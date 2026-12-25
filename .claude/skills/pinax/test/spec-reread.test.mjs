// The build loop's offline tests of when a change to the specs alone is read again, what that second read is given and
// what the spec reviewer is asked: `scripts/dev test .claude/skills/pinax/test/spec-reread.test.mjs`, and every file of
// the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { EPIC, briefText, reviewBy, specDir, world } from './harness.mjs'
import { gateNext, nextIn } from './harness-next.mjs'

const FILE = 'docs/design/epics/ep01-a.md'
const story = (id, criterion) => `### ${id}: ${id} thing

What it does.

- **Status**: open

- AC1 test: ${criterion}
`
// The epic with ST01 as every world holds it and the stories given after it.
const epic = (stories) => `${EPIC}\n${Object.entries(stories).map(([id, c]) => story(id, c)).join('\n')}`
const lineOf = (text, words) => text.split('\n').findIndex((l) => l.includes(words)) + 1
const write = (w, text, subject) => {
  w.write(FILE, text)
  w.sh(['git', 'add', FILE])
  w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.'])
  return w.sh(['git', 'rev-parse', 'HEAD'])
}
// A change that adds ST02 and ST03, gated and read, the findings given its reviewer's.
const START = { ST02: 'the second works', ST03: 'the third works' }
const read = (name, findings) => {
  const w = world(name)
  write(w, epic(START), 'docs(epics): two stories')
  assert.equal(gateNext(w).step, 'review')
  reviewBy(w, specDir(w), 'spec', 'sp1', findings)
  return w
}
const about = (severity, id, title) => ({ severity, title, where: `${FILE}:${lineOf(epic(START), `### ${id}:`) + 2}`, why: 'y' })
const answer = (w, id, sha) => assert.equal(w.loop('review', 'answer', id, '--fixed', sha).status, 0)
// The spec reviewer is due, and next, ready and push each say so; the brief it is then given.
const readAgain = (w, why) => {
  const next = gateNext(w)
  assert.equal(next.step, 'review', `${why}: ${next.why}`)
  assert.deepEqual(next.kinds, ['spec'], why)
  for (const step of ['ready', 'push']) assert.equal(w.loop(step).status, 1, `${why}: ${step} refuses until it ran`)
  assert.equal(nextIn(reviewBy(w, specDir(w), 'spec', 'again')).step, 'push', `${why}: read once`)
  return briefText(specDir(w), 'spec')
}

test('AC150a: stories a change to the specs adds after its findings are answered are read before it lands, those commits and stories alone', () => {
  const w = read('ac150a-added', [about('low', 'ST02', 'a word')])
  const fixed = { ...START, ST02: 'the second works well' }
  answer(w, 'R1', write(w, epic(fixed), 'docs(epics): the word'))
  write(w, epic({ ...fixed, ST04: 'the fourth works' }), 'docs(epics): a fourth')
  write(w, epic({ ...fixed, ST04: 'the fourth works', ST05: 'the fifth works' }), 'docs(epics): a fifth')
  const brief = readAgain(w, 'two stories added')
  assert.match(brief, /^\+- AC1 test: the fourth works$/m)
  assert.match(brief, /^\+- AC1 test: the fifth works$/m)
  assert.doesNotMatch(brief, /^\+- AC1 test: the (second|third)/m, 'nothing it read, nor the fix that owes no read')
  assert.match(brief, /ST04[^\n]*ST05/, 'the stories they touch, named')
  assert.doesNotMatch(brief, /ST03[^\n]*ST04[^\n]*ST05/)
})

test('AC150a: a commit that fixes a finding of one story and rewrites a criterion of another is read, and one that fixes findings in the stories they are about calls nobody', () => {
  const both = [about('medium', 'ST02', 'a gap'), about('medium', 'ST03', 'another gap')]
  const quiet = read('ac150a-in-place', both)
  const sha = write(quiet, epic({ ST02: 'the second works whole', ST03: 'the third works whole' }), 'docs(epics): two gaps')
  answer(quiet, 'R1', sha)
  answer(quiet, 'R2', sha)
  const next = gateNext(quiet)
  assert.equal(next.step, 'push', next.why)

  const w = read('ac150a-another', [about('low', 'ST02', 'a word')])
  answer(w, 'R1', write(w, epic({ ST02: 'the second works well', ST03: 'the third does something else' }), 'docs(epics): the word, and more'))
  const brief = readAgain(w, "another story's criterion rewritten")
  assert.match(brief, /^\+- AC1 test: the third does something else$/m)
  assert.match(brief, /^-- AC1 test: the third works$/m)
})

test('AC150a: a story the line a finding cites only mentions is not one the finding is about', () => {
  const START_TOO = { ...START, ST02: 'the second works once ST03 does' }
  const w = world('ac150a-mentioned')
  write(w, epic(START_TOO), 'docs(epics): two stories')
  gateNext(w)
  reviewBy(w, specDir(w), 'spec', 'sp1', [{ severity: 'low', title: 'a word', where: `${FILE}:${lineOf(epic(START_TOO), 'once ST03')}`, why: 'y' }])
  answer(w, 'R1', write(w, epic({ ST02: 'the second works after ST03', ST03: 'the third does something else' }), 'docs(epics): the word, and more'))
  const next = gateNext(w)
  assert.deepEqual(next.kinds, ['spec'], next.why)
})

test('AC150a: a fix that removes a story besides is read, that commit alone', () => {
  const w = read('ac150a-removed', [about('low', 'ST02', 'a word')])
  answer(w, 'R1', write(w, epic({ ST02: 'the second works well' }), 'docs(epics): the word, the third gone'))
  const brief = readAgain(w, 'a story removed')
  assert.match(brief, /^-### ST03: ST03 thing$/m)
  assert.doesNotMatch(brief, /^\+### ST02/m)
})

test('AC150a: a fix that adds a story besides is read, that commit alone', () => {
  const w = read('ac150a-slipped', [about('low', 'ST02', 'a word')])
  answer(w, 'R1', write(w, epic({ ST02: 'the second works well', ST03: START.ST03, ST04: 'the fourth works' }), 'docs(epics): the word, and a fourth'))
  assert.match(readAgain(w, 'a story added'), /^\+### ST04: ST04 thing$/m)
})

test("AC150a: a criterion above the stories is the story's it names: another's rewritten is read, the finding's own calls nobody", () => {
  const above = (second, third) => epic(START).replace('\n### ST01', `\n## Acceptance criteria\n\n- **AC8** \`test\`: (ST02) ${second}.\n- **AC9** \`test\`: (ST03) ${third}.\n\n### ST01`)
  assert.notEqual(above('a', 'b'), epic(START))
  for (const [name, third, step] of [['ac150a-above', 'the third', 'push'], ['ac150a-above-other', 'something else', 'review']]) {
    const w = world(name)
    write(w, above('the second', 'the third'), 'docs(epics): two stories')
    gateNext(w)
    reviewBy(w, specDir(w), 'spec', 'sp1', [{ severity: 'low', title: 'a word', where: `${FILE}:${lineOf(above('the second', 'the third'), '**AC8**')}`, why: 'y' }])
    answer(w, 'R1', write(w, above('the second, whole', third), 'docs(epics): the word'))
    const next = gateNext(w)
    assert.equal(next.step, step, next.why)
  }
})

test('AC150a: a fixed high finding and a commit that answers none are one run of the whole change', () => {
  const w = read('ac150a-both', [about('high', 'ST02', 'a contradiction')])
  answer(w, 'R1', write(w, epic({ ST02: 'the second works, once' }), 'docs(epics): the contradiction, the third gone'))
  write(w, epic({ ST02: 'the second works, once and for all' }), 'docs(epics): a thought')
  const brief = readAgain(w, 'both due')
  assert.match(brief, /^\+### ST02: ST02 thing$/m, 'the whole change')
  assert.match(brief, /^\+- AC1 test: the second works, once and for all$/m)
})

test('AC150q: the spec reviewer is asked of each story and decision record what would be simpler and what nobody asked for, each a finding', () => {
  const w = world('ac150q')
  write(w, epic(START), 'docs(epics): two stories')
  gateNext(w)
  assert.equal(w.loop('review', 'brief', 'spec').status, 0)
  const brief = briefText(specDir(w), 'spec').replace(/\s+/g, ' ')
  assert.match(brief, /each story and (each )?decision record[^.]*something simpler would do what was asked[^.]*what in it nobody asked for[^.]*(either|each) is a finding/i)
})
