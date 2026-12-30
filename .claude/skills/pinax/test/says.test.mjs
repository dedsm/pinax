// The build loop's offline tests of what it says of a change (ST236): the type and the scope of its title, what its quick
// gate left out, the failed job it asks an answer on, and its commits' own words in its pull request:
// `scripts/dev test .claude/skills/pinax/test/says.test.mjs`, and every file of the folder in scripts/check.d/loop. The
// world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, junit, nextOf, reviewBy, world } from './harness.mjs'
import { artifact, ciOf, ghCalls, jobOf, runOf } from './harness-ci.mjs'
import { titleOf } from '../loop/push.mjs'

const CONFIG = JSON.parse(fs.readFileSync(new URL('../loop/config.json', import.meta.url), 'utf8'))
const DONE = { 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }
// The title of a story of these commits, each its subject and the files it changed.
const titled = (...commits) =>
  titleOf(
    CONFIG,
    'ST01',
    { story: { title: 'A thing' }, epic_path: 'docs/design/epics/ep01-a.md' },
    commits.map(([subject, ...files]) => ({ subject, files: files.map((f) => ({ path: f, status: 'M' })) })),
  )
const TESTS = ['test(sqlite): the search waits', 'tests/tests/find.rs']
const MENDS = ['fix(sqlite): a search leaves no words', 'crates/pinax-sqlite/src/words.rs', 'crates/pinax-cli/src/cmd/find.rs']

test('ac236a: a change whose commits only mend is titled fix, whatever else than a feature stands beside its fixes', () => {
  const declared = ['docs(arch): the lock is declared', 'docs/design/architecture/architecture.toml']
  assert.equal(titled(TESTS, MENDS, TESTS, declared), 'fix(sqlite): A thing', 'as ST216 was')
  assert.equal(titled(declared, MENDS), 'fix(sqlite): A thing', 'whichever came first')
  for (const type of ['build', 'chore', 'ci', 'perf', 'refactor', 'style']) assert.equal(titled(TESTS, MENDS, [`${type}(sqlite): more`, 'crates/pinax-sqlite/src/lib.rs']), 'fix(sqlite): A thing', type)
  assert.equal(titled(TESTS, MENDS, ['feat(sqlite): a new search', 'crates/pinax-sqlite/src/new.rs']), 'feat(sqlite): A thing', 'a feature beside the fixes')
  assert.equal(titled(TESTS, MENDS, ['feat(sqlite)!: a new search', 'crates/pinax-sqlite/src/new.rs'], declared), 'feat(sqlite)!: A thing', 'one that breaks')
})

test('ac236b: the scope is what most of the change is in, not what most of its commits name', () => {
  const web = ['feat(web): the screen', 'web/src/app.tsx', 'web/src/a.tsx', 'web/src/b.tsx']
  const small = (n) => [`fix(views): part ${n}`, 'crates/pinax-views/src/lib.rs']
  assert.equal(titled(web, small(1), small(2), small(3), small(4)), 'feat(web): A thing', 'four commits on one file weigh one file')
  assert.equal(titled(small(1), web), 'feat(web): A thing')
  assert.equal(titled(['feat(web): x', 'web/src/app.tsx'], ['fix(views): y', 'crates/pinax-views/src/lib.rs']), 'feat(web): A thing', 'the first among equals')
  const every = ['docs/design/epics/ep01-a.md', 'docs/design/epics/ep02-b.md', 'changelog.d/ST01.new.md', 'changelog.d/ST01.fixed.md']
  assert.equal(titled(['feat(web): x', 'web/src/app.tsx', 'web/src/a.tsx'], ['fix(views): y', 'crates/pinax-views/src/lib.rs', ...every]), 'feat(web): A thing', 'what any story writes is no part of it')
})

test('ac236b: a scope is never the type again: what the change is in is named in its place', () => {
  const installed = [
    'feat(build): what is chosen while installing',
    '.claude/skills/pinax/skills/site/SKILL.md',
    'AGENTS.md',
    'Cargo.lock',
    'Cargo.toml',
    'changelog.d/ST01.internal.md',
    'crates/pinax-cli/src/bin/pinax-reference.rs',
    'crates/pinax-cli/src/cmd/setup.rs',
    'crates/pinax-lifecycle/Cargo.toml',
    'crates/pinax-lifecycle/src/agents.rs',
    'crates/pinax-lifecycle/src/reminders.rs',
    'crates/pinax-lifecycle/src/setup.rs',
    'crates/pinax-lifecycle/src/uninstall.rs',
    'docs/design/decisions/d-031-own-code-is-explained-in-a-record.md',
    'docs/design/epics/ep20-site.md',
    'scripts/check.d/site',
    'site/public/install-with-an-agent.md',
    'site/src/content/docs/guides/connect-an-agent.md',
    'site/src/content/docs/reference/commands.md',
    'site/unnamed.yaml',
    'tests/src/site.rs',
    'tests/tests/asks_site.rs',
    'xtask/Cargo.toml',
    'xtask/src/main.rs',
    'xtask/src/switches.rs',
  ]
  assert.equal(titled(installed), 'build(lifecycle): A thing', 'as ST226 was')
  const loop = ['.claude/skills/pinax/loop/gate.mjs', 'scripts/check.d/loop']
  assert.equal(titled(['feat(build): x', ...loop]), 'build(loop): A thing', "the loop's own")
  assert.equal(titled(['fix(build): x', ...loop], ['fix(site): y', 'site/a.md']), 'build(loop): A thing', 'the larger part, though another commit names a scope')
  for (const p of ['.claude/skills/pinax/skills/idea/SKILL.md', '.claude/skills/pinax/drive/start', '.claude/skills/pinax/README.md', 'scripts/dev', '.github/workflows/ci.yml', 'AGENTS.md']) assert.equal(titled(['feat(build): x', p]), 'build(loop): A thing', p)
  for (const [p, scope] of [['site/a.md', 'site'], ['xtask/src/main.rs', 'xtask'], ['tools/archcheck/src/main.rs', 'archcheck'], ['.github/workflows/release.yml', 'github'], ['scripts/site', 'scripts']]) assert.equal(titled(['fix(build): x', p]), `build(${scope}): A thing`, p)
  assert.equal(titled(['docs(docs): x', 'site/a.md']), 'docs(site): A thing', 'any type')
  assert.equal(titled(['feat(build): x', 'README.md']), 'build: A thing', 'none where nothing else names it')
  assert.equal(titled(['feat(build): x', 'crates/pinax-cli/src/main.rs']), 'feat(build): A thing', 'a scope the title does not repeat')
})

test("ac236c: the quick gate says that it left the loop's own suite out, for a change of what that suite reads alone", () => {
  const w = world('ac236c', { at: 'tested' })
  const LEFT = /^.*the loop's own suite.*left out.*CI.*$/m
  const gated = () => {
    const done = w.loop('gate')
    assert.equal(done.status, 0, done.out + done.err)
    return done.out
  }
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep16-build-loop.md': '# EP16: The build loop\n\nWhy.\n', ...DONE }, 'feat(new): the thing')
  assert.doesNotMatch(gated(), /loop's own suite/, 'a change of none of its paths but the epic, which no suite reads')
  w.commit({ 'scripts/check.d/actions': '#!/bin/sh\n' }, 'feat(build): a path of the loop outside its folder')
  assert.match(gated(), LEFT)
})

const [SHARE, OTHER, GATHERS] = ['check (linux, 2/6)', 'check (linux, 3/6)', 'check (linux, nix)']
const [HALF, SUMS] = ['loop tests (linux, 1/2)', 'loop tests (linux, 1/1)']

test('ac236d: the job that only sums others up is none to answer beside the one that failed, and is when it failed alone', () => {
  const w = world('ac236d', { at: 'gated', config: (c) => Object.assign(c.ci, { timeout: 20, poll: 1 }) })
  const round = (id, ...jobs) => w.answers({ 'runs.json': runOf(id, 'failure'), [`jobs-${id}.json`]: { jobs } })
  artifact(w, 8, SHARE, { 'cargo.xml': junit([['a::ac1_works', 'left: 1']]) })
  round(8, jobOf(SHARE, 'failure'), jobOf(OTHER), jobOf(GATHERS, 'failure'), jobOf(SUMS))
  const sent = w.loop('send')
  assert.equal(sent.status, 1, sent.out + sent.err)
  assert.ok(sent.out.includes(`${SHARE} failed: `), sent.out)
  assert.ok(!sent.out.includes(`${GATHERS} failed`), `the sum of it is none to answer: ${sent.out}`)
  assert.ok(!nextOf(w).why.includes(GATHERS), nextOf(w).why)
  const asked = (id, ...jobs) => {
    round(id, ...jobs)
    const ci = w.loop('ci')
    assert.equal(ci.status, 1, ci.out + ci.err)
    return ciOf(w).runs[0].jobs.filter((j) => j.failed).map((j) => j.name)
  }
  assert.deepEqual(asked(9, jobOf(SHARE), jobOf(OTHER), jobOf(GATHERS, 'failure')), [GATHERS], 'failed by itself')
  assert.deepEqual(asked(10, jobOf(SHARE, 'failure'), jobOf(GATHERS, 'failure'), jobOf(HALF), jobOf(SUMS, 'failure')), [SHARE, SUMS], "beside a failure of the other's jobs")
  assert.deepEqual(asked(12, jobOf(HALF, 'failure'), jobOf(SUMS, 'failure'), jobOf(GATHERS)), [HALF], "the loop's own")
  assert.deepEqual(asked(11, jobOf(SHARE, 'cancelled'), jobOf(GATHERS, 'failure')), [GATHERS], 'beside one that names nothing to answer')
})

test("ac236e: the pull request holds each commit's body whole under its title, without its trailers", () => {
  const w = world('ac236e', { at: 'tested' })
  w.commit({ ...Object.fromEntries(['lib', 'a', 'b', 'c'].map((n) => [`crates/pinax-new/src/${n}.rs`, `pub fn ${n}() {}\n`])), ...DONE }, 'fix(new): the thing')
  const said = (file, ...message) => {
    w.write(file, 'x\n')
    w.sh(['git', 'add', file])
    w.sh(['git', 'commit', '-q', ...message])
    return w.sh(['git', 'log', '-1', '--format=%h', '--abbrev=12'])
  }
  const trial = said('crates/pinax-new/a.txt', '-m', 'docs(build): the trial', '-m', 'Seen: the reminder came whole.', '-m', 'Story: ST01')
  // git takes a last paragraph of `Word: text` lines for trailers, and puts the ones it is given among them.
  const among = said('crates/pinax-new/b.txt', '-m', 'docs(build): a second trial', '-m', 'On a clean system:\n\n- the timer ran\n- the reminder came\n\nStory: as the page tells it.', '-m', 'Seen: it came whole.\nNot tried: a Mac.', '--trailer', 'Story: ST01', '--trailer', 'Fixes-story: ST02', '--trailer', 'Co-Authored-By: A <a@example.invalid>', '--trailer', 'Signed-off-by: A <a@example.invalid>')
  const bare = said('crates/pinax-new/c.txt', '-m', 'docs(build): no more to say', '-m', 'Story: ST01')
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  reviewBy(w, w.records, 'general', 'a1')
  reviewBy(w, w.records, 'closing', 'c1')
  const body = () => fs.readFileSync(path.join(w.fake, 'pr-body'), 'utf8')
  const holds = (text) => {
    const commits = text.slice(text.indexOf('Commits, squashed into this one:'))
    const under = [
      `- ${trial} docs(build): the trial\n  Seen: the reminder came whole.\n`,
      `- ${among} docs(build): a second trial\n  On a clean system:\n\n  - the timer ran\n  - the reminder came\n\n  Story: as the page tells it.\n\n  Seen: it came whole.\n  Not tried: a Mac.\n`,
      `- ${bare} docs(build): no more to say\n`,
    ]
    assert.ok(commits.includes(under.join('')), commits)
    assert.doesNotMatch(commits, /ST01|Fixes-story|-by:/i, 'no trailer')
  }
  const push = () => {
    const done = w.loop('push')
    assert.equal(done.status, 0, done.out + done.err)
    holds(body())
    return w.sh(['git', 'log', '-1', '--format=%B'])
  }
  const first = push()
  assert.ok(ghCalls(w).some((c) => c.startsWith('pr create') && c.includes('--title fix(new): A thing --')), 'ac236a, ac236b: one fix of four files beside three commits of documents')
  assert.equal(first.split('\n')[0], 'fix(new): A thing')
  const trailers = '\n\nStory: ST01\nFixes-story: ST02'
  assert.ok(first.endsWith(trailers), first)
  holds(`${first.slice(0, -trailers.length)}\n`)
  assert.equal(push(), first, 'said again from the squash, the same')
})
