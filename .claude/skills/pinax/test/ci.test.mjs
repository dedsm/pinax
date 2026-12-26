// The build loop's offline tests of ci: `scripts/dev test .claude/skills/pinax/test/ci.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, reviewBy, nextOf, specDir } from './harness.mjs'
import { nextIn } from './harness-next.mjs'

test('a red CI run asks for its fix before the next story', () => {
  const w = world('ci-red', { at: 'pushed' })
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/8' }] })
  const ci = w.loop('ci')
  assert.equal(ci.status, 1)
  const next = nextIn(ci.out)
  assert.equal(next.step, 'fix')
  assert.match(next.why, /CI failed .*CI failure \(https:\/\/ci\/8\)/)
})

test('the ci step returns while a run goes on, says it is still running, and next names ci again', () => {
  const w = world('ci-running', { at: 'pushed', config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'in_progress', conclusion: '', url: 'https://ci/9' }] })
  const started = Date.now()
  const ci = w.loop('ci')
  const took = (Date.now() - started) / 1000
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(ci.out, /still running/)
  assert.ok(took < 30, `the ci step returned within its bound, not when the run ended: ${took} s`)
  const next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'ci', next.why)
  assert.match(next.why, /still running/)

  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/9' }] })
  const again = w.loop('ci')
  assert.equal(again.status, 0, again.out + again.err)
  assert.match(again.out, /passed/)
  assert.equal(nextIn(again.out).step, 'land')
})

test('a change pushed by hand still gets its CI verdict and its report once it is in the base', () => {
  const w = world('hand-push', { at: 'ready' })
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  let next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(ci.out, /passed/)
  next = nextIn(ci.out)
  assert.equal(next.step, 'report', next.why)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /feat ST01 landed/)
  assert.equal(nextIn(report.out).step, 'done')
})

test('ci tells a job that never ran for want of a runner from a failure, reruns it once, and shows each job', () => {
  const w = world('ci-runner', { at: 'pushed', config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  const step = (n) => ({ name: `step ${n}`, number: n, status: 'completed', conclusion: 'success' })
  const linux = { name: 'check (linux)', status: 'completed', conclusion: 'success', steps: [step(1), step(2)] }
  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [linux, { name: 'check (macos)', status: 'completed', conclusion: 'cancelled', steps: [] }] },
  })
  const reruns = () => (fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8').match(/^run rerun 11 --failed$/gm) || []).length
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(ci.out, /check \(macos\): not run: no runner/)
  assert.match(ci.out, /check \(linux\): done/)
  assert.doesNotMatch(ci.out, /: failed/)
  assert.equal(reruns(), 1, 'the run is rerun once')
  let next = nextIn(ci.out)
  assert.equal(next.step, 'ci', next.why)
  assert.match(next.why, /runner/)

  // Asked again before the rerun shows: rerun no more, still no verdict, and no word of a second shortage.
  const early = w.loop('ci')
  assert.equal(early.status, 0, early.out + early.err)
  assert.doesNotMatch(early.out, /again after a rerun/)
  assert.equal(reruns(), 1, 'never rerun twice')
  assert.equal(nextIn(early.out).step, 'ci')

  // The rerun goes on: one job done, one still waiting for a runner.
  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'in_progress', conclusion: '', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [linux, { name: 'check (macos)', status: 'queued', conclusion: '', steps: [] }, { name: 'package (nix)', status: 'in_progress', conclusion: '', steps: [step(1)] }] },
  })
  const going = w.loop('ci')
  assert.equal(going.status, 0, going.out + going.err)
  assert.match(going.out, /check \(macos\): queued/)
  assert.match(going.out, /package \(nix\): running/)
  assert.match(going.out, /check \(linux\): done/)
  assert.equal(nextIn(going.out).step, 'ci')

  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [linux, { ...linux, name: 'check (macos)' }] },
  })
  const passed = w.loop('ci')
  assert.equal(passed.status, 0, passed.out + passed.err)
  assert.match(passed.out, /passed/)
  assert.equal(nextIn(passed.out).step, 'land')
})

test('a change to the specs alone pushed by hand still gets its CI verdict and its report', () => {
  const w = world('spec-hand-push')
  // A story briefed earlier in the worktree, which a landed specs change must not be taken for.
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  const id = nextIn(reviewBy(w, specDir(w), 'spec', 'sp1')).story
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  let next = nextOf(w)
  assert.equal(next.story, id, next.why)
  assert.equal(next.step, 'ci', next.why)
  assert.match(w.loop('ci').out, /passed/)
  next = nextOf(w)
  assert.equal(next.step, 'report', next.why)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /^specs spec-[0-9a-f]{12} landed/m)
  assert.equal(nextIn(report.out).step, 'done')
})

// A commit of main carries the macOS package's runs beside CI's, which nothing waits for and none reruns: here a red
// one, one waiting for a Mac and one that never got a runner.
test('ac151c: ci on a commit of main neither waits on, fails on nor reruns a run of the Mac package', () => {
  const w = world('hand-push-mac', { at: 'ready' })
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  const mac = (databaseId, status, conclusion) => ({ databaseId, name: 'mac package', status, conclusion, url: `https://ci/${databaseId}`, attempt: 1 })
  // The hourly runs pile up on main's tip while it stays the tip: more of them than one listing holds, newer than CI's.
  const hourly = Array.from({ length: 60 }, (_, i) => mac(100 + i, 'completed', 'success'))
  w.answers({
    'runs.json': [
      ...hourly,
      { databaseId: 1, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/1' },
      mac(2, 'completed', 'failure'),
      mac(3, 'queued', ''),
      mac(4, 'completed', 'cancelled'),
    ],
    'jobs-4.json': { jobs: [{ name: 'package (macos, cache)', status: 'completed', conclusion: 'cancelled', steps: [] }] },
  })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(ci.out, /passed/)
  assert.doesNotMatch(fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8'), /^run rerun/m, 'no run is rerun')
  assert.equal(nextIn(ci.out).step, 'report')
})
