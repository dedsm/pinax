// The build loop's offline tests of the re-read a change to the specs alone owes a fixed critical or high finding, made once:
// `scripts/dev test .claude/skills/pinax/test/review-fixes-once.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { EPIC, world, reviewBy, specDir } from './harness.mjs'
import { gateNext } from './harness-next.mjs'

test('a fixed critical or high finding owes one spec re-read: a round of lower fixes after it calls no other', () => {
  const w = world('spec-reread-once')
  const specFix = (text, subject) => {
    w.write('docs/design/epics/ep01-a.md', `${EPIC}\n${text}\n`)
    w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
    w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.'])
    return w.sh(['git', 'rev-parse', 'HEAD'])
  }
  specFix('A clearer line.', 'docs(epics): a clearer line')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1', [{ severity: 'high', title: 'a gap', where: 'docs/design/epics/ep01-a.md:3', why: 'y' }])
  const severe = specFix('A clearer line, the gap closed.', 'docs(epics): the gap closed')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', severe).status, 0)
  let next = gateNext(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /critical or high finding was fixed/)
  reviewBy(w, specDir(w), 'spec', 'sp2', [{ severity: 'low', title: 'a word', where: 'docs/design/epics/ep01-a.md:3', why: 'y' }])
  const low = specFix('A clearer line, the gap closed, the word right.', 'docs(epics): the word')
  assert.equal(w.loop('review', 'answer', 'R2', '--fixed', low).status, 0)
  next = gateNext(w)
  assert.equal(next.step, 'push', `the re-read was made after the high finding's fix: ${next.why}`)
})
