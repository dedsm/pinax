// The build loop's offline tests of ci once a story's head is in the base, and of the landed report it gates:
// `scripts/dev test .claude/skills/pinax/test/ci-landed.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, pushStory, landStory, nextOf } from './harness.mjs'

test("once a story's pushed head is in the base, next says it landed and points at the next ready story", () => {
  const w = world('landed', { at: 'pushed' })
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
  const w = world('landed-ci', { at: 'pushed', config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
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

  w = world('landed-refused-runner', { at: 'pushed', config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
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
