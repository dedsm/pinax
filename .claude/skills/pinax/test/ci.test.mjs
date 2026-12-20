// The build loop's offline tests of ci: `scripts/dev test .claude/skills/pinax/test/ci.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, RED, pushStory, landStory, reviewBy, nextOf, specDir } from './harness.mjs'

test('a red CI run asks for its fix before the next story', () => {
  const w = world('ci-red')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  reviewBy(w, w.records, 'tests', 't1')
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  w.reviewer('a1', path.join(w.records, file), [])
  assert.equal(w.loop('review', 'record', 'general', 'a1').status, 0)
  reviewBy(w, w.records, 'audit', 'au1')
  assert.equal(w.loop('ready').status, 0)
  assert.equal(w.loop('push').status, 0)
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/8' }] })
  const ci = w.loop('ci')
  assert.equal(ci.status, 1)
  const next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'fix')
  assert.match(next.why, /CI failed .*CI failure \(https:\/\/ci\/8\)/)
})

test('the ci step returns while a run goes on, says it is still running, and next names ci again', () => {
  const w = world('ci-running', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushStory(w)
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
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'land')
})

test("once a story's pushed head is in the base, next says it landed and points at the next ready story", () => {
  const w = world('landed')
  pushStory(w)
  landStory(w)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  // The base moves past the story's push: another change lands on main.
  w.write('docs/design/epics/index.md', '# Epics\n')
  w.sh(['git', 'add', 'docs/design/epics/index.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): the index', '-m', 'Why.'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  for (const args of [[], ['--story', 'ST01']]) {
    const next = JSON.parse(w.loop('next', ...args, '--json').out)
    assert.equal(next.story, 'ST01')
    assert.equal(next.step, 'done', `${args.join(' ')}: ${next.why}`)
    assert.match(next.why, /ST01 landed/)
    assert.match(next.run, /^scripts\/dev epic next$/)
  }
})

test("a landed story whose CI was red, or not yet seen to its end, is not left for the next story", () => {
  const w = world('landed-ci', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushStory(w)
  const pushedAt = w.sh(['git', 'rev-parse', 'HEAD'])
  // The base moves past the story's push before its CI was followed.
  w.write('docs/design/epics/index.md', '# Epics\n')
  w.sh(['git', 'add', 'docs/design/epics/index.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): the index', '-m', 'Why.'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  let next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'ci', next.why)
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/8' }] })
  const ci = w.loop('ci')
  assert.equal(ci.status, 1, ci.out + ci.err)
  assert.equal(JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8')).head, pushedAt, "the pushed head's CI is followed, not HEAD's")
  next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, /CI failed/)

  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/8' }] })
  assert.equal(w.loop('ci').status, 0)
  next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'report', next.why)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'done')
})

test('a change pushed by hand still gets its CI verdict and its report once it is in the base', () => {
  const w = world('hand-push')
  pushStory(w, { push: false })
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  let next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(ci.out, /passed/)
  next = nextOf(w)
  assert.equal(next.step, 'report', next.why)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /feat ST01 landed/)
  assert.equal(nextOf(w).step, 'done')
})

test('ci tells a job that never ran for want of a runner from a failure, reruns it once, and shows each job', () => {
  const w = world('ci-runner', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushStory(w)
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
  let next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  assert.match(next.why, /runner/)

  // Asked again before the rerun shows: rerun no more, still no verdict, and no word of a second shortage.
  const early = w.loop('ci')
  assert.equal(early.status, 0, early.out + early.err)
  assert.doesNotMatch(early.out, /again after a rerun/)
  assert.equal(reruns(), 1, 'never rerun twice')
  assert.equal(nextOf(w).step, 'ci')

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
  assert.equal(nextOf(w).step, 'ci')

  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [linux, { ...linux, name: 'check (macos)' }] },
  })
  const passed = w.loop('ci')
  assert.equal(passed.status, 0, passed.out + passed.err)
  assert.match(passed.out, /passed/)
  assert.equal(nextOf(w).step, 'land')
})

test('a change to the specs alone pushed by hand still gets its CI verdict and its report', () => {
  const w = world('spec-hand-push')
  // A story briefed earlier in the worktree, which a landed specs change must not be taken for.
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  const id = nextOf(w).story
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
  assert.equal(nextOf(w).step, 'done')
})

test('a change rebased and pushed by hand is found in the base by its patches, and its CI followed there', () => {
  const w = world('hand-rebase')
  pushStory(w, { push: false })
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  const landedAt = w.sh(['git', 'rev-parse', 'HEAD'])
  const next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.equal(JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8')).head, landedAt, 'the commit that landed, not the one gated')
  assert.equal(nextOf(w).step, 'report')
})

test('report --status landed refuses a run whose CI on its pushed head has not passed, naming the step it is at', () => {
  const landedNow = (w, step, why) => {
    const r = w.loop('report', '--status', 'landed')
    assert.equal(r.status, 2, `refused at ${step}: ${r.out}${r.err}`)
    assert.match(r.err, new RegExp(`next is ${step}: .*${why}`))
    const kept = readJsonFile(path.join(w.records, 'report.json'))
    assert.ok(!kept || kept.status !== 'landed', 'no landed report written')
  }
  let w = world('landed-refused', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  landedNow(w, 'tests', 'no commit')
  pushStory(w)
  landedNow(w, 'ci', 'follow its checks')
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'in_progress', conclusion: '', url: 'https://ci/9' }] })
  assert.equal(w.loop('ci').status, 0)
  landedNow(w, 'ci', 'still running')
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/9' }] })
  assert.equal(w.loop('ci').status, 1)
  landedNow(w, 'fix', 'CI failed')
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/9' }] })
  assert.equal(w.loop('ci').status, 0)
  landedNow(w, 'land', 'passed .*: merge it')
  assert.equal(w.loop('land').status, 0)
  const done = w.loop('report', '--status', 'landed')
  assert.equal(done.status, 0, done.err)
  assert.match(done.out, /feat ST01 landed/)

  w = world('landed-refused-runner', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushStory(w)
  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [{ name: 'check (macos)', status: 'completed', conclusion: 'cancelled', steps: [] }] },
  })
  assert.equal(w.loop('ci').status, 0)
  landedNow(w, 'ci', 'runner')

  // A change to the specs alone, its CI on its pushed head not yet seen.
  w = world('landed-refused-spec')
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  const r = w.loop('report', '--status', 'landed')
  assert.equal(r.status, 2, r.out + r.err)
  assert.match(r.err, /next is gate: /)
})

const readJsonFile = (file) => (fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : null)
