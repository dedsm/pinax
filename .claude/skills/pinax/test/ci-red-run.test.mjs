// The build loop's offline tests of whose a red CI run is: a run stacked on another's red push, and the commits a red
// push claims: `scripts/dev test .claude/skills/pinax/test/ci-red-run.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world, pushStory, nextOf, landChange } from './harness.mjs'
import { nextIn, stepNext } from './harness-next.mjs'
import { fast, runOf, headOf, ciOf } from './harness-ci.mjs'

const jobsOf = (name, conclusion) => ({ jobs: [{ name, status: 'completed', conclusion, steps: [{ name: 'step 1', number: 1, status: 'completed', conclusion }] }] })

test("a red run whose failing jobs failed at the head it was stacked on, another story's, is that run's, and waits for the base's CI to pass again", () => {
  const w = world('stacked-red', fast)
  const other = landChange(w, 'ST09', 'crates/pinax-kernel/src/other.rs')
  w.sh(['git', 'merge', '-q', '--ff-only', 'origin/main'])
  pushStory(w)
  const mine = headOf(w)
  w.answers({
    [`runs-${other.head}.json`]: runOf(5, 'failure'),
    'jobs-5.json': jobsOf('check (linux)', 'failure'),
    'runs.json': runOf(6, 'failure'),
    'jobs-6.json': jobsOf('check (linux)', 'failure'),
  })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, `no verdict against this run: ${ci.out}${ci.err}`)
  assert.match(ci.out, /ST09/)
  let next = nextIn(ci.out)
  assert.equal(next.step, 'ci', next.why)
  assert.match(next.why, /ST09's/)
  assert.match(next.why, new RegExp(other.head.slice(0, 12)))
  assert.doesNotMatch(next.why, /fix it/)
  // Still red at the base: still waiting.
  assert.equal(stepNext(w, 0, 'ci').step, 'ci')

  // ST09's fix lands on the base and its CI passes: no pass for this pull request, whose own head never ran on the fixed
  // base; land has GitHub rebase it there, and its checks are followed again.
  w.land({ 'crates/pinax-kernel/src/again.rs': 'fixed by ST09\n' }, 'fix(kernel): ST09 is green again')
  w.sh(['git', 'fetch', '-q', 'origin'])
  const fixed = w.sh(['git', 'rev-parse', 'origin/main'])
  // The macOS package's runs on that commit, which nothing waits for and none reruns: red, or waiting for a Mac.
  const mac = (id, conclusion, status = 'completed') => ({ ...runOf(id, conclusion)[0], name: 'mac package', status })
  w.answers({ [`runs-${fixed}.json`]: [...runOf(7, 'success'), mac(9, 'failure'), mac(10, '', 'queued')] })
  const again = w.loop('ci')
  assert.equal(again.status, 0, again.out + again.err)
  assert.match(again.out, /passed since at .*run land, which has GitHub rebase pull request #5 onto it/)
  assert.equal(ciOf(w).ok, null, 'no verdict of passed')
  assert.equal(ciOf(w).head, mine, 'the record follows its own head')
  next = nextIn(again.out)
  assert.equal(next.step, 'land', next.why)
  const updated = w.loop('land')
  assert.equal(updated.status, 0, updated.out + updated.err)
  assert.match(updated.out, /its red was fixed on origin\/main: GitHub rebased it/)
  assert.equal(w.sh(['git', 'rev-parse', 'main'], w.remote), fixed, 'nothing merged')
  assert.equal(nextIn(updated.out).step, 'ci')
  // The rebased head fails the same job on the fixed base: its own red now, a verdict.
  const red = w.loop('ci')
  assert.equal(red.status, 1, red.out + red.err)
  next = nextIn(red.out)
  assert.equal(next.step, 'fix', next.why)
})

test('a red run stacked on another story whose failing job did not fail there is its own to fix', () => {
  const w = world('stacked-own-red', fast)
  const other = landChange(w, 'ST09', 'crates/pinax-kernel/src/other.rs')
  w.sh(['git', 'merge', '-q', '--ff-only', 'origin/main'])
  pushStory(w)
  w.answers({
    [`runs-${other.head}.json`]: runOf(5, 'failure'),
    'jobs-5.json': jobsOf('check (linux)', 'failure'),
    'runs.json': runOf(6, 'failure'),
    'jobs-6.json': jobsOf('check (macos)', 'failure'),
  })
  const next = stepNext(w, 1, 'ci')
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, /CI failed/)
})

// A story pushed and run red in CI, and a change to the specs committed after it with no story: what `next` takes the
// change for. Its red head is on the base, as a push left it before D-026 (or one by hand): a pull request's red head
// stays off the base, its commits the change's still.
const redThenSpec = (name) => {
  const w = world(name, { ...fast, at: 'pushed' })
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  const red = headOf(w)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  return { w, red }
}
const specAfter = (w) => {
  w.write('docs/design/epics/ep01-a.md', `${fs.readFileSync(path.join(w.work, 'docs/design/epics/ep01-a.md'), 'utf8')}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  return headOf(w)
}

test("a stopped run's red push, or one a later CI run of the base passed past, claims none of the commits after it", () => {
  // Stopped: its report written, the red head left; the next change is the specs' own, not the stopped story's.
  const { w: stopped } = redThenSpec('red-stopped')
  assert.equal(stopped.loop('report', '--status', 'stopped').status, 0)
  specAfter(stopped)
  let next = nextOf(stopped)
  assert.match(String(next.story), /^spec-/, `the change after a stopped run's red push is its own: ${JSON.stringify(next)}`)

  // Not reported, but a later CI run passed at a commit holding its red head (another change's, recorded in its own
  // folder): the red is past, and the change after it is its own.
  const { w: passed } = redThenSpec('red-passed-past')
  const later = specAfter(passed)
  fs.mkdirSync(path.join(passed.work, 'tmp/loop/ST02'), { recursive: true })
  fs.writeFileSync(path.join(passed.work, 'tmp/loop/ST02/ci.json'), JSON.stringify({ head: later, ok: true, red: [], at: new Date().toISOString() }))
  next = nextOf(passed)
  assert.match(String(next.story), /^spec-/, `the change after a red push a later run passed is its own: ${JSON.stringify(next)}`)

  // Neither: the red push still claims what follows it, its fix (AC93).
  const { w: open, red } = redThenSpec('red-still-open')
  specAfter(open)
  next = nextOf(open)
  assert.equal(next.story, 'ST01', `a red push with no report and nothing passed past it still claims its fix: ${JSON.stringify(next)}`)
  assert.ok(red)
})

test("a pull request's red head stays off the base: a change committed after it is the story's, stopped or not, until the branch starts again from the base", () => {
  const w = world('red-pr-then-spec', { ...fast, at: 'pushed' })
  w.answers({ 'runs.json': runOf(8, 'failure') })
  assert.equal(w.loop('ci').status, 1)
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  specAfter(w)
  let next = nextOf(w)
  assert.equal(next.story, 'ST01', `none of ST01 left the branch, so what follows it is its change: ${JSON.stringify(next)}`)
  // Started again from the base: the change after it is its own.
  w.sh(['git', 'reset', '-q', '--hard', 'origin/main'])
  specAfter(w)
  next = nextOf(w)
  assert.match(String(next.story), /^spec-/, JSON.stringify(next))
})
