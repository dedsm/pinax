// The build loop's offline tests of a window too small for health to say it crossed its baseline, and of the baseline S
// medium is measured against: `scripts/dev test .claude/skills/pinax/test/too-early.test.mjs`, and every file of the
// folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { build, lineOf, tallied, world } from './harness.mjs'

const at = (i) => `2026-12-${String(10 + Math.floor(i / 20)).padStart(2, '0')}T${String(i % 20).padStart(2, '0')}:00:00Z`
const dear = { risk: 'medium', dollars: 100, minutes: 200 }
const crossedIn = (out) => out.crossed.map((c) => `${c.size} ${c.measure}`).sort()

test('AC201h: health counts a measure as crossed only with five builds or more of its size and risk among those it looks at, and prints the others as too early to say', () => {
  const w = world('ac201h-five')
  for (let i = 0; i < 4; i++) build(w, `ST1${i}`, at(i), null, dear)
  const four = tallied(w)
  assert.deepEqual(crossedIn(four.out), [])
  const line = lineOf(four.text, 'loop health over')
  assert.match(line, /M medium 4 runs[^;]*too early to say/)
  assert.match(line, /M medium 4 runs \$100\.00/, 'its figures all the same')
  build(w, 'ST14', at(4), null, dear)
  const five = tallied(w)
  assert.deepEqual(crossedIn(five.out), ['M medium dollars', 'M medium minutes'])
  assert.doesNotMatch(lineOf(five.text, 'loop health over'), /too early/)
  // Enough of others after them, and only four are left among those health looks at.
  for (let i = 5; i < 21; i++) build(w, `ST${20 + i}`, at(i), null, { risk: 'low', dollars: 1, minutes: 1 })
  const past = tallied(w)
  assert.equal(past.out.health['M medium'].runs, 4)
  assert.deepEqual(crossedIn(past.out), [], 'those it no longer looks at count for nothing')
})

test('AC201h: S medium is measured against the medians of its last eight builds, its figures in the config', () => {
  const w = world('ac201h-s-medium')
  for (let i = 0; i < 5; i++) build(w, `ST1${i}`, at(i), null, { size: 'S', risk: 'medium', dollars: 12, minutes: 50 })
  const { out, text } = tallied(w)
  const { baseline } = out.health['S medium']
  assert.deepEqual([baseline.dollars, baseline.minutes, baseline.provisional, baseline.builds.length], [10.63, 47.1, false, 8])
  assert.deepEqual(crossedIn(out), [])
  lineOf(text, 'baseline S medium: $10.63 and 47.1 min')
})
