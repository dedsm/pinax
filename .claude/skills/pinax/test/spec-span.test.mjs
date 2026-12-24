// The build loop's offline tests of when a change to the specs alone starts being counted (ST124): at the first edit
// that belongs to it, never at one made for a change that landed before it. `scripts/dev test
// .claude/skills/pinax/test/spec-span.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, request, usage, atBase, reviewBy, landStory, specDir } from './harness.mjs'
import { fast, rebaseHere } from './harness-ci.mjs'

const MINE = 'docs/design/epics/ep01-a.md'
const DOC = 'docs/design/architecture/later.md'
const NOTES = 'docs/design/architecture/notes.md'
// 2026-12-07 is a Monday.
const [MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY] = ['07', '08', '09', '10', '11'].map((d) => (hour) => `2026-12-${d}T${hour}:00:00.000Z`)
const dated = (w, at, act) => {
  Object.assign(w.env, { GIT_AUTHOR_DATE: at, GIT_COMMITTER_DATE: at })
  try {
    return act()
  } finally {
    delete w.env.GIT_AUTHOR_DATE
    delete w.env.GIT_COMMITTER_DATE
  }
}
const commit = (w, at, files, subject) =>
  dated(w, at, () => {
    for (const [rel, text] of Object.entries(files)) w.write(rel, text)
    w.sh(['git', 'add', ...Object.keys(files)])
    w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.'])
  })
let n = 0
const edit = (w, at, rel) => request(`e${++n}`, at, usage(1000, 10, 10), [{ type: 'tool_use', id: `t${n}`, name: 'Edit', input: { file_path: path.join(w.work, rel), old_string: 'a', new_string: 'b' } }])
const other = (at) => request(`o${++n}`, at, usage(1000, 10, 10))
// The run's report as the loop writes it now: any earlier report of it taken away first, which would hold its start.
const reported = (w, status) => {
  const shared = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop', 'reports')
  fs.rmSync(shared, { recursive: true, force: true })
  if (fs.existsSync(path.join(w.work, 'tmp/loop'))) for (const d of fs.readdirSync(path.join(w.work, 'tmp/loop'))) fs.rmSync(path.join(w.work, 'tmp/loop', d, 'report.json'), { force: true })
  const done = w.loop('report', '--status', status)
  assert.equal(done.status, 0, done.out + done.err)
  return JSON.parse(fs.readFileSync(path.join(specDir(w), 'report.json'), 'utf8'))
}
// Edited on Monday for a change landed on Tuesday, then on Thursday for this one, the epic's end reworded.
const tuesdays = `${EPIC}\nTuesday's line.\n`
const thursdays = `${EPIC}\nThursday's line.\n`

test("ac124c: a change to the specs alone starts at the first edit since the last commit to that path, never at an earlier change's", () => {
  const w = world('ac124c-start')
  dated(w, TUESDAY('12'), () => atBase(w, { [MINE]: tuesdays }, 'docs(epics): the change before'))
  w.transcript([edit(w, MONDAY('09'), MINE), other(MONDAY('10')), other(WEDNESDAY('10')), edit(w, THURSDAY('09'), MINE), edit(w, THURSDAY('11'), MINE), other(FRIDAY('09'))])
  commit(w, THURSDAY('15'), { [MINE]: thursdays }, 'docs(epics): this change')
  const r = reported(w, 'stopped')
  assert.equal(r.span.start, THURSDAY('09'))
  assert.equal(r.usage.roles.builder.requests, 3, 'the requests since Thursday morning alone')
})

test('ac124c: a change with no edit of its own on record starts at its first commit, never back at an earlier change\'s edit', () => {
  const w = world('ac124c-no-edit')
  dated(w, TUESDAY('12'), () => atBase(w, { [MINE]: tuesdays }, 'docs(epics): the change before'))
  w.transcript([edit(w, MONDAY('09'), MINE), other(WEDNESDAY('10')), other(FRIDAY('09'))])
  commit(w, THURSDAY('15'), { [MINE]: thursdays }, 'docs(epics): this change, written by a script')
  const r = reported(w, 'stopped')
  assert.equal(r.span.start, THURSDAY('15'))
  assert.equal(r.usage.roles.builder.requests, 1)
})

test('ac124c: each path is held to its own last commit: an edit of another path of the change counts, and a commit to a path outside it moves nothing', () => {
  const w = world('ac124c-paths')
  dated(w, TUESDAY('12'), () => atBase(w, { [MINE]: tuesdays }, 'docs(epics): the change before'))
  dated(w, WEDNESDAY('20'), () => atBase(w, { [NOTES]: 'A note.\n' }, 'docs(architecture): a note'))
  w.transcript([edit(w, MONDAY('09'), MINE), edit(w, WEDNESDAY('08'), DOC), edit(w, THURSDAY('09'), MINE), other(THURSDAY('10'))])
  commit(w, THURSDAY('15'), { [MINE]: thursdays, [DOC]: 'Later.\n' }, 'docs(epics): this change')
  assert.equal(reported(w, 'stopped').span.start, WEDNESDAY('08'), "the new page's first edit, which no commit came after")
})

test("ac124c: another lane's landing on the same epic between the edit and the report moves nothing, before the change's own merge or after it", () => {
  const w = world('ac124c-lane', fast)
  dated(w, TUESDAY('12'), () => atBase(w, { [MINE]: tuesdays }, 'docs(epics): the change before'))
  w.transcript([edit(w, MONDAY('09'), MINE), other(MONDAY('10')), edit(w, THURSDAY('09'), MINE), other(THURSDAY('10')), other(FRIDAY('09'))])
  // The other lane lands on the epic after this change's first edit and before its first commit, which knows nothing of
  // it; the change is then rebased onto it.
  dated(w, THURSDAY('12'), () => w.land({ [MINE]: tuesdays.replace('What the thing does.', 'What the thing does, in short.') }, "docs(epics): another lane's"))
  commit(w, THURSDAY('15'), { [MINE]: thursdays }, 'docs(epics): this change')
  commit(w, THURSDAY('16'), { [MINE]: `${thursdays}\nAnd another.\n` }, 'docs(epics): a second line')
  dated(w, FRIDAY('08'), () => rebaseHere(w))
  assert.equal(reported(w, 'stopped').span.start, THURSDAY('09'), 'rebased, not yet merged')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  assert.equal(w.loop('ready').status, 0)
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  assert.equal(reported(w, 'stopped').span.start, THURSDAY('09'), 'squashed and pushed')
  landStory(w)
  const landed = reported(w, 'landed')
  assert.equal(landed.status, 'landed')
  assert.equal(landed.span.start, THURSDAY('09'), 'after its own merge')
  assert.equal(landed.usage.roles.builder.requests, 3)
})
