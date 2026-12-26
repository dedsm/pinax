// The build loop's offline tests of `drive/pulse`, one look at everything that builds, and of what `drive/watch` prints
// once a build ended: `scripts/dev test .claude/skills/pinax/test/drive-pulse.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The machine each test builds is harness-worktrees.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP } from './harness.mjs'
import { compiled, machine, started } from './harness-worktrees.mjs'

const ago = (minutes) => new Date(Date.now() - minutes * 60000).toISOString()
const live = (state, minutes) => JSON.stringify({ state: 'live', status: { state }, created_ms: Date.now() - minutes * 60000 })
// The hourly package run of main is newer than CI's.
const RUNS = JSON.stringify([
  { workflowName: 'mac package', status: 'completed', conclusion: 'success', headSha: 'f'.repeat(40), createdAt: ago(3), url: 'https://ci/2' },
  { workflowName: 'ci', status: 'completed', conclusion: 'failure', headSha: '0123456789abcdef0123456789abcdef01234567', createdAt: ago(20), url: 'https://ci/1' },
])
const CHECK = (name, conclusion, status = 'COMPLETED') => ({ __typename: 'CheckRun', name, status, conclusion })
const PRS = JSON.stringify([
  { number: 7, title: 'feat(x): a thing', headRefName: 'story/ST07', url: 'https://pr/7', statusCheckRollup: [CHECK('check (linux, 1/4)', 'SUCCESS'), CHECK('check (linux, 2/4)', 'FAILURE'), CHECK('loop tests', '', 'IN_PROGRESS')] },
  { number: 8, title: 'docs: specs', headRefName: 'story/spec-1', url: 'https://pr/8', statusCheckRollup: [CHECK('check (linux, 1/4)', 'SUCCESS')] },
])
const events = (list) => list.map(([step, minutes, exit]) => JSON.stringify({ step, at: ago(minutes + 1), end: ago(minutes), exit, session: 'other' })).join('\n') + '\n'
// The lines about one story: its own and those indented under it.
const about = (out, story) => {
  const all = out.split('\n')
  const from = all.findIndex((l) => l.startsWith(story))
  assert.ok(from >= 0, `${story} in ${out}`)
  const rest = all.slice(from + 1)
  const end = rest.findIndex((l) => !/^\s+\S/.test(l))
  return [all[from], ...rest.slice(0, end < 0 ? rest.length : end)].join('\n')
}
const minutesIn = (text, what) => {
  const found = what.exec(text)
  assert.ok(found, `${what} in ${text}`)
  return Number(found[1])
}
// A build of ST01 at work for 72 minutes, its worktree changed.
const building = (name, files) => {
  const m = machine(name, files)
  compiled(m)
  started(m)
  fs.rmSync(path.join(m.d, 'session'))
  m.answer('session-st01', live('working', 72))
  return m
}

// A worktree of another story, as drive/start leaves it.
const treeOf = (m, story) => {
  const name = story.toLowerCase()
  m.sh(['git', 'worktree', 'add', '-q', '--detach', m.at(name), 'main'], m.repo)
  m.put(path.join(m.sh(['git', 'rev-parse', '--path-format=absolute', '--git-dir'], m.at(name)), 'pinax-build'), `${story}\n`)
}
const config = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
config.models.window = { tokens: 1000000 }

test('ac167a: drive/pulse prints a build with its state, how long it has run, its last steps, what it changed and how full its context is', () => {
  // The model's window is the config's to say: a million tokens here.
  const m = building('ac167a', { '.claude/skills/pinax/loop/config.json': JSON.stringify(config) })
  m.put(m.at('st01', 'tmp/loop/ST01/events.jsonl'), events([['brief', 70, 0], ['red', 50, 1], ['red', 41, 0], ['review run', 12, 0]]))
  m.commitIn(m.at('st01'), { 'src/b.txt': 'b\nc\n' }, 'feat: half of it')
  m.put(m.at('st01', 'src/new.txt'), 'new\n')
  m.put(m.at('st01', 'src/a.txt'), 'changed\n')
  // What landed since is none of its change.
  m.land({ 'src/theirs.txt': 'x\n', 'src/theirs2.txt': 'x\n' })
  m.sh(['git', 'fetch', '-q', 'origin'], m.at('st01'))
  // The session's own transcript, and a newer one of a reviewer it started in the same folder.
  const session = /--session-id (\S+)/.exec(m.asked('hc').find((l) => l.startsWith('run ')))
  assert.ok(session, 'the session is started with an id of its own')
  const used = (n) => JSON.stringify({ type: 'assistant', timestamp: ago(1), message: { id: `m${n}`, model: 'claude-opus-5-6', content: [], usage: { input_tokens: 2, cache_read_input_tokens: n - 1002, cache_creation_input_tokens: 1000, output_tokens: 5 } } })
  const projects = path.join(m.dir, 'home/.claude/projects', m.at('st01').replace(/[^A-Za-z0-9]/g, '-'))
  m.put(path.join(projects, `${session[1]}.jsonl`), `${used(50000)}\n${used(200000)}\n`)
  m.put(path.join(projects, 'reviewer.jsonl'), `${used(33000)}\n`)
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  const said = about(done.out, 'ST01')
  assert.match(said, /working/)
  assert.match(said, /1 h 1[23] min/)
  for (const step of ['red', 'review run']) assert.ok(said.includes(step), said)
  assert.ok(Math.abs(minutesIn(said, /review run[^,;\n]*?(\d+) min ago/) - 12) <= 1, said)
  assert.match(said, /1 commit\b/)
  assert.match(said, /3 files/)
  assert.match(said, /2 (files )?not committed/)
  assert.match(said, /200k/)
  assert.match(said, /20%/)
  assert.doesNotMatch(done.out, /nothing builds/)
})

test('ac167a: each build with a session is printed with its own state, one idle with no report among them', () => {
  const m = building('ac167a-two')
  treeOf(m, 'ST02')
  m.answer('session-st02', live('idle', 5))
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  assert.match(about(done.out, 'ST01'), /working/)
  assert.match(about(done.out, 'ST02'), /idle/)
  assert.doesNotMatch(about(done.out, 'ST02'), /working|stayed/)
  assert.doesNotMatch(about(done.out, 'ST01'), /idle/)
})

test('ac167a: a review that runs is said, since its step is noted only once it ended', () => {
  const m = building('ac167a-review')
  m.put(m.at('st01', 'tmp/loop/ST01/events.jsonl'), events([['red', 30, 0]]))
  assert.doesNotMatch(about(m.run('pulse').out, 'ST01'), /a review runs/)
  // The gate writes the briefs of the reviewers due: none runs yet.
  m.put(m.at('st01', 'tmp/loop/ST01/review-brief-general-abc.md'), 'read it\n')
  assert.doesNotMatch(about(m.run('pulse').out, 'ST01'), /a review runs/)
  m.put(m.at('st01', 'tmp/loop/ST01/reviewing.json'), JSON.stringify({ pid: process.pid, kinds: ['general'] }))
  assert.match(about(m.run('pulse').out, 'ST01'), /a review runs/)
})

test('ac167a: a build that has run no step yet, and whose transcript is not there yet, is printed all the same', () => {
  const m = building('ac167a-new')
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  const said = about(done.out, 'ST01')
  assert.match(said, /working/)
  assert.match(said, /no step yet/)
  assert.match(said, /nothing changed/)
})

test('ac167a: then each build paused or whose worktree stayed, each open pull request with its checks, and the last CI run of main', () => {
  const m = building('ac167a-rest')
  m.put(m.at('st01', 'tmp/loop/ST01/events.jsonl'), events([['brief', 70, 0]]))
  for (const story of ['ST02', 'ST03']) treeOf(m, story)
  m.put(m.at('st02', 'tmp/loop/ST02/paused.md'), 'what it knows\n')
  m.put(m.at('st03', 'tmp/loop/ST03/report.json'), JSON.stringify({ story: 'ST03', status: 'stopped' }))
  // One made by hand is no build.
  m.sh(['git', 'worktree', 'add', '-q', '--detach', m.at('lane2'), 'main'], m.repo)
  m.answer('prs', PRS)
  m.answer('runs', RUNS)
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  assert.match(about(done.out, 'ST02'), /paused/)
  assert.match(about(done.out, 'ST03'), /stayed/)
  assert.match(about(done.out, 'ST03'), /stopped/)
  assert.doesNotMatch(done.out, /lane2/)
  const seven = done.out.split('\n').find((l) => l.includes('#7'))
  for (const said of [/story\/ST07/, /1 passed/, /check \(linux, 2\/4\)/, /failed/, /1 running/]) assert.match(seven, said)
  assert.match(done.out.split('\n').find((l) => l.includes('#8')), /1 passed/)
  const ci = done.out.split('\n').find((l) => /^main\b/.test(l))
  for (const said of [/failure|failed/, /0123456789ab/, /https:\/\/ci\/1/]) assert.match(ci, said)
  assert.ok(m.asked('gh').every((l) => l.includes('--branch main')), "main's runs alone")
  assert.ok(m.asked('gh').some((l) => l.includes(`--workflow ${config.ci.workflow} `)), "the workflow the loop's config names")
  const order = ['ST01', 'ST02', '#7', 'main'].map((x) => done.out.split('\n').findIndex((l) => l.includes(x) && (x !== 'main' || /^main\b/.test(l))))
  assert.deepEqual([...order].sort((a, b) => a - b), order, done.out)
})

test('ac167a: with nothing building it says so in a line of its own, and a session herdr says nothing of is never called ended', () => {
  const m = machine('ac167a-none')
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  assert.ok(done.out.split('\n').includes('nothing builds'), done.out)
  // What waits is printed all the same.
  treeOf(m, 'ST02')
  m.put(m.at('st02', 'tmp/loop/ST02/paused.md'), 'what it knows\n')
  m.answer('prs', PRS)
  m.answer('runs', RUNS)
  const waiting = m.run('pulse')
  assert.ok(waiting.out.split('\n').includes('nothing builds'), waiting.out)
  assert.match(about(waiting.out, 'ST02'), /paused/)
  for (const said of [/^#7 /m, /^#8 /m, /^main\b.*https:\/\/ci\/1/m]) assert.match(waiting.out, said)
  const other = building('ac167a-no-answer')
  other.answer('hc-fails')
  const unknown = other.run('pulse')
  assert.match(about(unknown.out, 'ST01'), /herdr does not say/)
  assert.ok(!unknown.out.split('\n').includes('nothing builds'), unknown.out)
})

// The runs of main that nothing waits for, as GitHub lists them, newest first.
const AFTER_MERGE = JSON.stringify([
  { workflowName: 'release pull request', status: 'in_progress', conclusion: '', headSha: 'd'.repeat(40), createdAt: ago(1), url: 'https://ci/9' },
  { workflowName: 'ci', status: 'completed', conclusion: 'success', headSha: 'e'.repeat(40), createdAt: ago(5), url: 'https://ci/8' },
  { workflowName: 'release pull request', status: 'completed', conclusion: 'cancelled', headSha: 'c'.repeat(40), createdAt: ago(9), url: 'https://ci/7' },
  { workflowName: 'site', status: 'completed', conclusion: 'failure', headSha: '1a2b3c4d5e6f7a8b9c0d1a2b3c4d5e6f7a8b9c0d', createdAt: ago(12), url: 'https://ci/6' },
  { workflowName: 'mac package', status: 'completed', conclusion: 'success', headSha: 'b'.repeat(40), createdAt: ago(40), url: 'https://ci/5' },
  { workflowName: 'site', status: 'completed', conclusion: 'success', headSha: 'a'.repeat(40), createdAt: ago(90), url: 'https://ci/4' },
])
const lineOf = (out, name) => {
  const found = out.split('\n').filter((l) => l.startsWith(`${name}: `))
  assert.equal(found.length, 1, `one line of ${name} in ${out}`)
  return found[0]
}

test('ac192f: drive/pulse tells how the last run of each workflow nothing waits for ended on main: the site, the Mac package and the release pull request', () => {
  const m = machine('ac192f')
  m.answer('runs', AFTER_MERGE)
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  assert.match(lineOf(done.out, 'site'), /^site: last run failure at 1a2b3c4d5e6f, begun 1[23] min ago: https:\/\/ci\/6$/)
  assert.match(lineOf(done.out, 'mac package'), /^mac package: last run success at b{12}, begun 4[01] min ago: https:\/\/ci\/5$/)
  assert.match(lineOf(done.out, 'release pull request'), /^release pull request: last run cancelled at c{12}, begun (9|10) min ago: https:\/\/ci\/7$/, 'the last that ended, not the one that runs')
  assert.match(lineOf(done.out, 'main'), /last CI run success at e{12}, .*https:\/\/ci\/8$/)
  assert.ok(m.asked('gh').every((l) => l.includes('--branch main')), "main's runs alone")
  // Each asks of a workflow this repository has, by its file or its name, as gh takes either.
  const folder = path.join(LOOP, '../../../../.github/workflows')
  const has = fs.readdirSync(folder).flatMap((file) => [file, /^name: (.*)$/m.exec(fs.readFileSync(path.join(folder, file), 'utf8'))[1]])
  for (const l of m.asked('gh')) assert.ok(has.some((name) => l.includes(`--workflow ${name} `)), l)
})

test('ac192f: a workflow with no run on main yet is said so, and the others are told all the same', () => {
  const m = machine('ac192f-none')
  m.answer('runs', JSON.stringify(JSON.parse(AFTER_MERGE).filter((r) => r.workflowName !== 'release pull request')))
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  assert.match(lineOf(done.out, 'release pull request'), /no run/)
  assert.match(lineOf(done.out, 'site'), /last run failure/)
  assert.match(lineOf(done.out, 'mac package'), /last run success/)
})

const HEALTH = (retro, trial) => JSON.stringify({ retro: { due: retro, why: '7 landed since the last retro' }, model_trials: [{ name: 'a-trial', verdict: trial, ended: { why: 'a later defect' }, decided: null }, { name: 'an-old-trial', verdict: 'ended', decided: '2026-12-22' }] })
const watched = (m, report) => {
  m.answer('session-st01', JSON.stringify({ state: 'live', status: { state: 'idle' } }))
  m.report(report)
  const file = path.join(m.repo, 'pinax-loop/reports/ST01--s1.json')
  m.put(file, JSON.stringify({ ...JSON.parse(fs.readFileSync(file, 'utf8')), line: 'feat ST01: $13.66, 105 min' }))
  m.answer('runs', RUNS)
  return m.run('watch', 'st01', 'ST01')
}

test("ac167e: when a build ended drive/watch prints its report's line, what is due and main's CI run", () => {
  const m = building('ac167e')
  m.landStory()
  m.answer('health', HEALTH(true, 'ended'))
  const done = watched(m, {})
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /feat ST01: \$13\.66, 105 min/)
  assert.match(done.out, /^due: .*retro.*7 landed since the last retro/m)
  assert.match(done.out, /^due: .*a-trial.*ended/m)
  assert.doesNotMatch(done.out, /an-old-trial/)
  assert.match(done.out, /^main\b.*https:\/\/ci\/1/m)
})

test('ac167e: each verdict that asks for the end of a trial is due, and a health that fails is said, never called nothing', () => {
  for (const verdict of ['due a decision', 'regressed', 'held']) {
    const m = building(`ac167e-${verdict.replace(/ /g, '-')}`)
    m.answer('health', HEALTH(false, verdict))
    const done = watched(m, { status: 'stopped' })
    assert.match(done.out, new RegExp(`^due: .*a-trial.*${verdict}`, 'm'))
    assert.doesNotMatch(done.out, /nothing is due|retro/)
  }
  const m = building('ac167e-health-fails')
  m.answer('health-fails')
  const done = watched(m, { status: 'stopped' })
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /health failed/)
  assert.doesNotMatch(done.out, /nothing is due/)
})

test('ac167e: a build that stopped is told the same, and with nothing due that is said', () => {
  const m = building('ac167e-stopped')
  m.answer('health', HEALTH(false, 'running'))
  const done = watched(m, { status: 'stopped' })
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /feat ST01: \$13\.66/)
  assert.match(done.out, /^nothing is due$/m)
  assert.match(done.out, /^main\b.*https:\/\/ci\/1/m)
})
