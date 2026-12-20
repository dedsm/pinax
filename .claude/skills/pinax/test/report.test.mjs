// The build loop's offline tests of report: `scripts/dev test .claude/skills/pinax/test/report.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, RERATING, world, request, toolResult, usage, buildLines, pushStory, specDir, ranLine, porting, declaring, builtToGate, briefOf } from './harness.mjs'

test("a build's report records the builder's longest wait and its cache writes at the 5-minute rate", () => {
  const w = world('report-cache')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  const report = w.loop('report', '--status', 'stopped')
  assert.equal(report.status, 0, report.err)
  const builder = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).usage.roles.builder
  assert.equal(builder.longest_wait_seconds, 400)
  assert.deepEqual(builder.cache_writes, { tokens: 1600, dollars: 0.016, at_5m: 0.01 })
})

test('a change to the specs alone is reported as specs, counting its own work since it began', () => {
  const w = world('spec-report')
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  // Work from before the change began (a retro, an earlier task) is not the change's.
  w.transcript([request('before', '2020-01-01T00:00:00Z', usage(900000, 9000, 9000)), ...buildLines(at)])
  // Not pushed, so not landed (AC35): the run is reported as it stands.
  const report = w.loop('report', '--status', 'stopped')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /^specs spec-[0-9a-f]{12} stopped: /m)
  assert.doesNotMatch(report.out, /\bfeat\b/)
  const dir = fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-'))
  const said = JSON.parse(fs.readFileSync(path.join(w.work, 'tmp', 'loop', dir, 'report.json'), 'utf8'))
  assert.equal(said.kind, 'specs')
  assert.equal(said.usage.roles.builder.requests, 3, 'only the requests since the change began')
})

test("a change to the specs alone counts its own editing from before its first commit", () => {
  const w = world('spec-editing')
  const epic = 'docs/design/epics/ep01-a.md'
  w.write(epic, `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', epic])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  const edit = { type: 'tool_use', id: 'e1', name: 'Edit', input: { file_path: path.join(w.work, epic), old_string: 'a', new_string: 'b' } }
  w.transcript([
    request('retro', '2020-01-01T00:00:00Z', usage(900000, 9000, 9000)),
    request('edit', '2020-01-01T00:10:00Z', usage(1000, 10, 10), [edit]),
    toolResult('e1', '2020-01-01T00:10:01Z', 'ok'),
    request('after', '2020-01-01T00:11:00Z', usage(1000, 10, 10)),
  ])
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const dir = fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-'))
  const said = JSON.parse(fs.readFileSync(path.join(w.work, 'tmp', 'loop', dir, 'report.json'), 'utf8'))
  assert.equal(said.usage.roles.builder.requests, 2, 'the edit of its epic and what followed, not the retro before it')
})

test("a run's report is also kept in the clone's shared git directory, where the tally reads it once its worktree is gone", () => {
  const w = world('shared-report')
  pushStory(w)
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('land').status, 0)
  const t0 = Date.now() + 60000
  w.transcript(buildLines((s) => new Date(t0 + s * 1000).toISOString()))
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const common = w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'])
  // One copy per run: the story and the session that reported it.
  const kept = path.join(common, 'pinax-loop', 'reports', 'ST01--session-1.json')
  assert.ok(fs.existsSync(kept), `the report kept at ${kept}`)
  assert.equal(JSON.parse(fs.readFileSync(kept, 'utf8')).status, 'landed')
  assert.equal(JSON.parse(w.loop('tally', '--json').out).runs, 1, 'the report and its copy are one run')
  // Another session's run of the same story keeps its own copy beside the first.
  assert.equal(w.loop('report', '--status', 'stopped', '--session', 'session-2').status, 0)
  assert.equal(fs.readdirSync(path.dirname(kept)).length, 2, 'each run of the story is kept')
  // The worktree that built it goes, and its records with it.
  fs.rmSync(path.join(w.work, 'tmp', 'loop'), { recursive: true, force: true })
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  assert.equal(JSON.parse(tally.out).runs, 1, 'the build is still tallied from its kept copy')
})

test('a change to the specs alone is charged from its first edit, never from a shell command that only names its path', () => {
  const w = world('spec-shell')
  const epic = 'docs/design/epics/ep01-a.md'
  w.write(epic, `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', epic])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  const read = { type: 'tool_use', id: 'r1', name: 'Bash', input: { command: `cat ${epic}` } }
  const edit = { type: 'tool_use', id: 'e1', name: 'Edit', input: { file_path: path.join(w.work, epic), old_string: 'a', new_string: 'b' } }
  w.transcript([
    request('read', '2020-01-01T00:05:00Z', usage(900000, 9000, 9000), [read]),
    toolResult('r1', '2020-01-01T00:05:01Z', EPIC),
    request('edit', '2020-01-01T00:10:00Z', usage(1000, 10, 10), [edit]),
    toolResult('e1', '2020-01-01T00:10:01Z', 'ok'),
    request('after', '2020-01-01T00:11:00Z', usage(1000, 10, 10)),
  ])
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const said = JSON.parse(fs.readFileSync(path.join(specDir(w), 'report.json'), 'utf8'))
  assert.equal(said.usage.roles.builder.requests, 2, 'the edit and what followed, not the read before it')
})

test("each build's report sets the predicted risk, size and cost beside what happened, the loop its brief ran on, and CI's red runs", () => {
  const w = world('forecast', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  // The Files predict no trigger; the code also changes a dev command, which raises one.
  pushStory(w, { extra: { 'scripts/check.d/more': '#!/bin/sh\n' } })
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/8' }] })
  assert.equal(w.loop('ci').status, 1)
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/8' }] })
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('land').status, 0)
  const done = w.loop('report', '--status', 'landed')
  assert.equal(done.status, 0, done.err)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(r.ran_on, start, 'the loop its brief ran on')
  assert.notEqual(r.loop.commit, start, "the report's own loop is the one after the push")
  assert.equal(r.ci?.red, 1, 'one pushed head whose CI went red')
  const f = r.forecast
  assert.ok(f, `the report sets nothing predicted beside what happened: ${Object.keys(r)}`)
  assert.deepEqual(f.risk.predicted, { level: 'low', declared: 'low', reason: 'it adds one function and publishes nothing' })
  assert.deepEqual(f.risk.rerated, { level: RERATING.risk, reason: RERATING.risk_reason })
  assert.equal(f.risk.actual.level, 'medium')
  assert.deepEqual(f.risk.actual.triggers.map((t) => t.trigger), ['the sandbox, the dev commands or CI'])
  assert.equal(f.risk.miss, 'under', 'the re-rating, held at its floor, the diff')
  assert.deepEqual(f.size, {
    declared: 'S',
    reason: 'one small behaviour in one crate',
    rerated: { size: RERATING.size, reason: RERATING.size_reason },
    lines: r.size.lines,
  })
  // The declared size's baseline as the loop's config records it, whatever the reset set it to.
  const baseline = JSON.parse(fs.readFileSync(path.join(w.work, '.claude/skills/pinax/loop/config.json'), 'utf8')).health.baseline.S.dollars
  assert.deepEqual(f.cost, { declared: { size: 'S', dollars: baseline }, actual: r.usage.dollars })
})

test("a report records each role's requests by model and effort beside the brief's, and the report and next name a builder off its brief", () => {
  const w = world('ran-report')
  const brief = JSON.parse(w.loop('brief', 'EP1', 'ST01', '--json').out)
  assert.deepEqual(brief.models.builder, { model: 'opus', effort: 'medium', trial: true }, 'an S story is briefed into the effort trial')
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  // Two requests at high, then one on Sonnet at the briefed effort, written as two lines (one per content block).
  w.transcript([
    ranLine('m1', at(0), 'claude-opus-5-5', 'high'),
    ranLine('m2', at(10), 'claude-opus-5-5', 'high'),
    ranLine('m3', at(20), 'claude-sonnet-5-5', 'medium'),
    ranLine('m3', at(21), 'claude-sonnet-5-5', 'medium'),
  ])
  w.reviewer('g1', path.join(w.records, 'brief.json'), [])

  const next = w.loop('next')
  assert.equal(next.status, 0, next.err)
  assert.match(next.out, /off its brief \(opus at medium\)/)
  assert.ok(next.out.includes('claude-opus-5-5 at high 2') && next.out.includes('claude-sonnet-5-5 at medium 1'), next.out)

  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.deepEqual(r.usage.roles.builder.ran, [
    { model: 'claude-opus-5-5', effort: 'high', requests: 2 },
    { model: 'claude-sonnet-5-5', effort: 'medium', requests: 1 },
  ])
  assert.deepEqual(r.usage.roles.agent.ran, [{ model: 'claude-opus-5-5', effort: null, requests: 1 }], "every role's, an effort its transcript does not name unknown")
  assert.deepEqual(r.models.builder, brief.models.builder, 'beside what the brief set the builder')
  assert.deepEqual(r.models.off, { model: 1, effort: 2, of: 3 })
  assert.match(done.out, /off its brief \(opus at medium\): claude-opus-5-5 at high 2, claude-sonnet-5-5 at medium 1/)
})

test('the report and next name a builder off its briefed effort alone, on the configured model', () => {
  const w = world('ran-effort')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript([ranLine('m1', at(0), 'claude-opus-5-5', 'high'), ranLine('m2', at(10), 'claude-opus-5-5', 'high')])
  const next = w.loop('next')
  assert.match(next.out, /off its brief \(opus at medium\): claude-opus-5-5 at high 2/)
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  assert.match(done.out, /off its brief \(opus at medium\): claude-opus-5-5 at high 2/)
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).models.off, { model: 0, effort: 2, of: 2 })
})

// An agent of session-1, as Claude Code records one: its lines as given, its meta's description.
const agentLog = (w, id, lines, description = 'an agent') => {
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
  fs.mkdirSync(folder, { recursive: true })
  fs.writeFileSync(path.join(folder, `agent-${id}.jsonl`), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
  fs.writeFileSync(path.join(folder, `agent-${id}.meta.json`), JSON.stringify({ description }))
}
// The prompt an agent's transcript opens with, stamped as Claude Code stamps it: with the parent session's start.
const prompt = (at) => ({ type: 'user', timestamp: at, message: { role: 'user', content: 'Read the brief and do what it says.' } })
// Another run's report kept in the clone's shared git directory, as a report in another worktree of the session keeps it.
const keptReport = (w, story, span, extra = {}) => {
  const dir = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop', 'reports')
  fs.mkdirSync(dir, { recursive: true })
  const data = { story, kind: story.startsWith('spec-') ? 'specs' : 'feat', status: 'landed', session: 'session-1', at: span.end, span, ...extra }
  fs.writeFileSync(path.join(dir, `${story}--session-1.json`), JSON.stringify(data))
}
const reportJson = (dir) => JSON.parse(fs.readFileSync(path.join(dir, 'report.json'), 'utf8'))
const specCommit = (w, date) => {
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.', ...(date ? ['--date', date] : [])])
}
const editOf = (w, id) => ({ type: 'tool_use', id, name: 'Edit', input: { file_path: path.join(w.work, 'docs/design/epics/ep01-a.md'), old_string: 'a', new_string: 'b' } })

test("a report counts an agent from its first request, never its transcript's first line", () => {
  const w = world('span-agent')
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  specCommit(w)
  w.transcript([request('edit', at(0), usage(1000, 10, 10), [editOf(w, 'e1')]), toolResult('e1', at(1), 'ok'), request('after', at(60), usage(1000, 10, 10))])
  // Its first line carries the session's start, long before the change began; its requests come after it began.
  agentLog(w, 'g1', [prompt('2020-01-01T00:00:00Z'), request('g1-1', at(120), usage(1000, 10, 10))], 'review: spec')
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const r = reportJson(specDir(w))
  assert.deepEqual(r.usage.agents.filter((a) => a.role !== 'builder').map((a) => a.id), ['g1'], 'the reviewer counts, dated by its first request')
  assert.equal(r.usage.roles['reviewer:spec']?.requests, 1)
})

test('a feat build counts from its first brief in the session, less the span of a run nested in it, kept in the shared directory', () => {
  const w = world('span-feat')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript([
    // The session's work before the brief (a retro, an earlier task) is not the build's.
    request('before', '2020-01-01T00:00:00Z', usage(900000, 9000, 9000)),
    request('m1', at(60), usage(1000, 10, 10)),
    // A change to the specs, from another worktree of the session, ran from 100 s to 200 s and reported first.
    request('nested-1', at(120), usage(1000, 10, 10)),
    request('nested-2', at(180), usage(1000, 10, 10)),
    request('m2', at(300), usage(1000, 10, 10)),
  ])
  keptReport(w, 'spec-0123456789ab', { start: at(100), end: at(200) })
  agentLog(w, 'g1', [prompt('2020-01-01T00:00:00Z'), request('g1-1', at(150), usage(1000, 10, 10))], 'review: spec')
  agentLog(w, 'g2', [prompt('2020-01-01T00:00:00Z'), request('g2-1', at(250), usage(1000, 10, 10))], 'review: general')
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  const r = reportJson(w.records)
  assert.equal(r.usage.roles.builder.requests, 2, 'from the brief on, the nested run left out')
  assert.deepEqual(r.usage.agents.filter((a) => a.role !== 'builder').map((a) => a.id), ['g2'], "the nested run's reviewer is its own")
  assert.deepEqual((r.span?.nested || []).map((n) => n.story), ['spec-0123456789ab'], `the span names the run nested in it: ${JSON.stringify(r.span)}`)
  assert.equal(r.usage.minutes, 2.3, 'from its first request to its last, less the nested run\'s 100 s')
})

test("a change to the specs alone counts from its own first event, never from the end of another run's report", () => {
  const w = world('span-spec')
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  specCommit(w, at(500))
  w.transcript([
    request('edit', at(0), usage(1000, 10, 10), [editOf(w, 'e1')]),
    toolResult('e1', at(1), 'ok'),
    request('other', at(30), usage(1000, 10, 10)),
    request('after', at(60), usage(1000, 10, 10)),
  ])
  // A build of the session ran inside it, from 20 s to 40 s, and reported there.
  keptReport(w, 'ST02', { start: at(20), end: at(40) })
  fs.mkdirSync(path.join(w.work, 'tmp', 'loop', 'ST02'), { recursive: true })
  fs.writeFileSync(path.join(w.work, 'tmp', 'loop', 'ST02', 'events.jsonl'), `${JSON.stringify({ step: 'report', at: at(39), end: at(40), exit: 0, session: 'session-1' })}\n`)
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const r = reportJson(specDir(w))
  assert.equal(r.usage.roles.builder.requests, 2, 'its edit and what followed, less the build nested in it')
  assert.equal(r.span?.start, at(0))
})

test('the session\'s other runs come from the shared reports: an edit inside another worktree\'s run is not the change\'s first', () => {
  const w = world('span-shared')
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  specCommit(w, at(150))
  w.transcript([
    // Another worktree's change to the specs edited the same epic, and reported, in its own span.
    request('theirs', at(0), usage(1000, 10, 10), [editOf(w, 'e0')]),
    toolResult('e0', at(1), 'ok'),
    request('mine', at(100), usage(1000, 10, 10), [editOf(w, 'e1')]),
    toolResult('e1', at(101), 'ok'),
    request('after', at(160), usage(1000, 10, 10)),
  ])
  keptReport(w, 'spec-ba9876543210', { start: at(-10), end: at(10) })
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const r = reportJson(specDir(w))
  assert.equal(r.usage.roles.builder.requests, 2, 'from its own first edit, not the other run\'s')
})

test('a later report of a run never starts later than an earlier report of it', () => {
  const w = world('span-earlier')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  const earlier = new Date(t0 - 3600000).toISOString()
  keptReport(w, 'ST01', { start: earlier, end: at(10) }, { status: 'stopped' })
  w.transcript([request('early', new Date(t0 - 1800000).toISOString(), usage(1000, 10, 10)), request('m1', at(60), usage(1000, 10, 10))])
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const r = reportJson(w.records)
  assert.equal(r.span?.start, earlier, 'the earlier report\'s start holds')
  assert.equal(r.usage.roles.builder.requests, 2)
})

test('a report records its findings by reviewer kind and severity', () => {
  const w = world('findings-by-kind')
  pushStory(w, { push: false })
  // The general review's record: the tests review's, at the tests commit, is another.
  const file = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)).map((n) => path.join(w.records, n)).find((f) => JSON.parse(fs.readFileSync(f, 'utf8')).reviews.some((v) => v.kind === 'general'))
  const record = JSON.parse(fs.readFileSync(file, 'utf8'))
  record.reviews.push({ kind: 'docs', agent: 'd1', findings: [{ id: 'R1', severity: 'low', title: 'a word' }, { id: 'R2', severity: 'high', title: 'a claim' }] })
  record.reviews[0].findings = [{ id: 'R3', severity: 'medium', title: 'a branch', answer: { fixed: 'abc' } }]
  fs.writeFileSync(file, JSON.stringify(record))
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const r = reportJson(w.records)
  assert.deepEqual(r.review?.by_kind, {
    docs: { findings: 2, severities: { high: 1, low: 1 } },
    general: { findings: 1, severities: { medium: 1 } },
    tests: { findings: 0, severities: {} },
  })
})

test("the report records the builder's reading before its first write, through any tool that writes", () => {
  const writers = {
    edit: { type: 'tool_use', id: 'w1', name: 'Edit', input: { file_path: 'tests/tests/a.rs', old_string: 'a', new_string: 'b' } },
    sed: { type: 'tool_use', id: 'w1', name: 'Bash', input: { command: "sed -i 's/a/b/' tests/tests/a.rs" } },
    python: { type: 'tool_use', id: 'w1', name: 'Bash', input: { command: "python3 - <<'EOF'\nopen('tests/tests/a.rs', 'w').write('x')\nEOF" } },
    'sed -e … -i': { type: 'tool_use', id: 'w1', name: 'Bash', input: { command: "sed -e 's/a/b/' -i tests/tests/a.rs" } },
    'a heredoc redirected after its delimiter': { type: 'tool_use', id: 'w1', name: 'Bash', input: { command: "cat <<'EOF' > tests/tests/a.rs\nfn a() {}\nEOF" } },
  }
  // One world and one brief: each writer's transcript is reported in turn, the report written again.
  const w = porting('report-reading')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  let n = 0
  for (const [name, writer] of Object.entries(writers)) {
    const t0 = Date.now() + 60000 + 1000000 * n++
    const at = (s) => new Date(t0 + s * 1000).toISOString()
    const read = (id, file) => ({ type: 'tool_use', id, name: 'Read', input: { file_path: path.join(w.work, file) } })
    const shell = (id, command) => ({ type: 'tool_use', id, name: 'Bash', input: { command } })
    w.transcript([
      // Its opening context: 25,010 tokens.
      request('m1', at(10), usage(20000, 10, 5000), [read('r1', 'docs/design/epics/ep01-a.md')]),
      toolResult('r1', at(11), 'f'.repeat(3000)),
      // Two reads in one request, one through the shell.
      request('m2', at(20), usage(26000, 10, 1000), [read('r2', 'crates/pinax-kernel/src/lib.rs'), shell('r3', 'cat Cargo.toml')]),
      toolResult('r2', at(21), 'k'.repeat(500)),
      toolResult('r3', at(21), 'f'.repeat(200)),
      // A ranged read through the shell, and another file.
      request('m3', at(30), usage(30000, 10, 1000), [shell('r4', 'sed -n 1,5p crates/pinax-kernel/src/lib.rs'), read('r5', 'Cargo.toml')]),
      toolResult('r4', at(31), 'k'.repeat(100)),
      toolResult('r5', at(31), 'c'.repeat(700)),
      // The first write: its context 61,010 tokens.
      request('m4', at(40), usage(60000, 10, 1000), [writer]),
      toolResult('w1', at(41), 'ok'),
      // After it, nothing counts.
      request('m5', at(50), usage(62000, 10, 1000), [read('r6', 'Cargo.toml')]),
      toolResult('r6', at(51), 'f'.repeat(999)),
    ])
    const done = w.loop('report', '--status', 'stopped')
    assert.equal(done.status, 0, done.err)
    const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
    assert.deepEqual(
      r.reading,
      { first_write: at(40), requests: 3, context: 36000 },
      `${name}: the requests before the first write and its context there less the opening one`,
    )
  }
})

test("a declared risk re-rated lower is a miss over in the report's forecast, though it holds the reviewers at it", () => {
  const w = world('forecast-declared-over', { story: declaring('high: the security reviewer should read the link') })
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  w.reviewer('g1', briefOf(w.records, 'general'), [], { ...RERATING, risk: 'medium', risk_reason: 'a link and nothing else' })
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 0)
  const report = w.loop('report', '--status', 'stopped')
  assert.equal(report.status, 0, report.out + report.err)
  const f = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).forecast
  assert.equal(f.risk.miss, 'over', JSON.stringify(f.risk))
  assert.deepEqual(f.risk.rerated, { level: 'medium', reason: 'a link and nothing else' })
})
