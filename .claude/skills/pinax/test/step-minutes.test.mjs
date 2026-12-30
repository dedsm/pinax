// The build loop's offline tests of the minutes each step of a build took, in its report, in the shared records and in the
// tally: `scripts/dev test .claude/skills/pinax/test/step-minutes.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { lineOf, reportOf, tallied, world } from './harness.mjs'
import { spent } from './harness-minutes.mjs'
import { reportsOn } from './harness-records.mjs'

const reads = (...kinds) => ({ kinds })
const sumOf = (s) => Math.round((s.red + s.turns + s.builder + [...s.gates, ...s.reviews.map((r) => r.minutes)].reduce((n, m) => n + m, 0)) * 10) / 10
const round = (minutes, longest, longest_minutes) => ({ minutes, longest, longest_minutes })

test("AC217a: a build's report says the minutes of red, of each gate, of each round of reviews with its longest reviewer and of the builder between them, which add up to its own, the wait for CI apart, and the shared records hold no time of them", () => {
  const { w, out, usage: u } = spent(
    'ac217a-steps',
    [0, 21, 33, 48, 70],
    [
      ['red', 10, 12],
      ['review run', 12, 20, reads('tests')],
      ['gate', 30, 34],
      ['push', 34, 35],
      ['review run', 35, 45, reads('docs', 'general')],
      ['send', 34, 45],
      ['gate', 50, 52],
      ['push', 52, 53],
      ['review run', 53, 57, reads('closing')],
      ['ci', 57, 67, { ok: true, alone: true }],
      ['land', 67, 68],
      ['send', 52, 68],
    ],
    [['tests', 12, 20], ['docs', 35, 38], ['general', 35, 45], ['closing', 53, 57]],
  )
  assert.deepEqual([u.minutes, u.build_minutes, u.ci_wait_minutes], [70, 60, 10])
  const steps = { red: 2, turns: 0, gates: [4, 2], reviews: [round(8, 'tests', 8), round(10, 'general', 10), round(4, 'closing', 4)], builder: 30 }
  assert.deepEqual(u.step_minutes, steps)
  assert.equal(sumOf(steps), u.build_minutes)
  lineOf(out, 'red 2', 'gates 4 and 2', 'reviews 8 (tests 8), 10 (general 10) and 4 (closing 4)', 'builder 30', 'CI alone 10')

  const [shared] = reportsOn(w)
  assert.deepEqual(shared.usage.step_minutes, steps, 'durations alone')
})

test('AC217a: what ran at once is counted once, a stretch in which nothing ran in no step, and CI is waited for only while nothing else runs', () => {
  const { usage: u } = spent(
    'ac217a-at-once',
    [0, 14, [39, 40], 41, 60, 130, 140],
    [
      // Red proved again and a gate run while a reviewer reads, and two reviewers one of whom starts late.
      ['review run', 5, 20, reads('tests')],
      ['red', 10, 12],
      ['gate', 18, 23],
      ['push', 25, 26],
      ['review run', 27, 33, reads('general')],
      ['review run', 30, 38, reads('docs')],
      ['ci', 40, 41, { ok: true }],
      ['push', 41, 41],
      ['gate', 43, 46],
      ['ci', 50, 51, { ok: true }],
    ],
    [['tests', 5, 20], ['general', 27, 33], ['docs', 30, 38]],
  )
  // 140 less the 70 in which nothing ran. Of the 15 from the first push to its verdict, two reviewers read in 11 and the
  // builder ran a command in one; of the 10 from the second, a gate ran in 3.
  assert.deepEqual([u.idle_minutes, u.minutes, u.ci_wait_minutes, u.build_minutes], [70, 70, 3 + 7, 60])
  // What a reviewer shares with red or a gate is theirs, the longest reviewer's minutes its own whole run's.
  const steps = { red: 2, turns: 0, gates: [5, 3], reviews: [round(11, 'tests', 15), round(11, 'docs', 8)], builder: 28 }
  assert.deepEqual(u.step_minutes, steps)
  assert.equal(sumOf(steps), u.build_minutes)
})

test('AC217a: a run nested in the wait for CI is no part of it, nor of the build', () => {
  const { usage: u } = spent('ac217a-nested', [0, 30, 100], [['push', 40, 40], ['ci', 69, 70, { ok: true }]], [], [45, 65])
  assert.deepEqual([u.minutes, u.ci_wait_minutes, u.build_minutes, u.step_minutes.builder], [80, 10, 70, 70])
})

const DECISION = "which step a retro's proposal on minutes works on"
test("AC217a: the tally prints each step's median by size under its decision, and leaves out the reports from before, saying how many", () => {
  const w = world('ac217a-tally')
  const built = (story, hour, size, step_minutes, ci_wait_minutes = 0) => {
    const at = `2026-12-10T${String(hour).padStart(2, '0')}:00:00Z`
    const r = reportOf(story, { size, at, start: at, end: at })
    w.report(story, { ...r, usage: { ...r.usage, ci_wait_minutes, ...(step_minutes ? { step_minutes } : {}) } })
  }
  const steps = (red, gates, reviews, builder) => ({ red, gates, reviews: reviews.map((minutes) => ({ minutes, longest: 'general', longest_minutes: minutes })), builder })
  built('ST10', 1, 'M', steps(1, [2, 3], [4, 5], 20), 6)
  built('ST11', 2, 'M', steps(2, [4], [10], 30), 0)
  built('ST12', 3, 'M', steps(9, [1, 1, 1], [1], 10), 8)
  built('ST13', 4, 'S', steps(3, [1], [2], 7), 1)
  for (const [i, story] of ['ST14', 'ST15'].entries()) built(story, 5 + i, 'M', null, 50)
  const { out, text } = tallied(w)
  assert.deepEqual(out.step_minutes, {
    by_size: { S: { builds: 1, red: 3, gates: 1, reviews: 2, builder: 7, ci: 1 }, M: { builds: 3, red: 2, gates: 4, reviews: 9, builder: 20, ci: 6 } },
    left_out: 2,
    turns: { builds: 0, minutes: 0 },
  })
  const lines = text.split('\n')
  const at = lines.indexOf(`== ${DECISION}`)
  assert.ok(at >= 0, text)
  const under = lines.slice(at + 1, lines.findIndex((l, i) => i > at && l.startsWith('== ')))
  const said = under.join('\n')
  lineOf(said, 'M (3 builds)', 'red 2', 'gates 4', 'reviews 9', 'builder 20', 'CI alone 6')
  lineOf(said, 'S (1 build)', 'red 3', 'gates 1', 'reviews 2', 'builder 7', 'CI alone 1')
  lineOf(said, '2 builds', 'left out')
})
