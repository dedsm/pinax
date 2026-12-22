// The build loop's offline tests of the records every clone shares through the repository (EP16's AC115b, AC115d,
// AC115f): a run or a retro recorded in one clone counted in another, two clones recording at once, a push that waits,
// and what stays on the machine that ran it named as not measured. `scripts/dev test
// .claude/skills/pinax/test/records-shared.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { publishedOf } from '../loop/records.mjs'
import { assessed, buildLines, lineOf, proposer, reportOf, request, usage, world } from './harness.mjs'
import { BRANCH, cloneOf, eventsOf, onBranch, reportsOn, retrosOn, sharedOf } from './harness-records.mjs'

const tallyOf = (c) => {
  const done = c.loop('tally', '--json')
  assert.equal(done.status, 0, done.err)
  return { out: JSON.parse(done.out), text: done.err }
}
const stopped = (c, story) => {
  eventsOf(c, story)
  return c.loop('report', '--story', story, '--status', 'stopped')
}
const landedOn = (c, story, minute, extra = {}) => {
  const at = `2026-12-01T${String(10 + Math.floor(minute / 60)).padStart(2, '0')}:${String(minute % 60).padStart(2, '0')}:00Z`
  c.report(story, { ...reportOf(story, { dollars: 1, start: at, end: at, at }), ...extra })
}
const BEHIND = /may be behind/

test("ac115b: a run reported in one clone is counted once by the next tally, health and retro of another, with no step made by hand", () => {
  const w = world('shared-run', { at: 'pushed', config: (c) => (c.models.trials = []) })
  for (const step of ['ci', 'land']) assert.equal(w.loop(step).status, 0, step)
  const t0 = Date.now() + 60000
  w.transcript(buildLines((s) => new Date(t0 + s * 1000).toISOString()))
  const other = cloneOf(w, 'other')
  assert.equal(tallyOf(other).out.landed, 0, 'nothing is shared yet')
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.deepEqual(reportsOn(w).map((r) => [r.story, r.status]), [['ST01', 'landed']], 'the report is on the branch')

  const health = other.loop('health')
  assert.equal(health.status, 0, health.err)
  assert.match(health.out, /over the last 1 runs: S/)
  assert.doesNotMatch(health.out, BEHIND)
  const there = tallyOf(other).out
  const here = tallyOf(w).out
  assert.deepEqual([there.landed, there.runs], [1, 1])
  assert.deepEqual([here.landed, here.runs], [1, 1], 'once where it was recorded')
  assert.deepEqual(there.health, here.health, 'with the same dollars and minutes')
  // The retro reads it too, as the first step of a clone: the proposer's tally, and the entry a retro records.
  const brief = cloneOf(w, 'briefs').loop('retro', 'brief', '--json')
  assert.equal(JSON.parse(fs.readFileSync(JSON.parse(brief.out).tally, 'utf8')).landed, 1)
  const records = cloneOf(w, 'records', { session: 'session-1' })
  const retro = records.loop('retro', 'record', proposer(records, 'p1', [assessed('A thing', ['scripts/dev'])]), '--json')
  assert.equal(retro.status, 0, retro.err)
  assert.equal(JSON.parse(retro.out).landed, 1)
  // The branch shares no history with main.
  assert.equal(w.sh(['git', '-C', w.remote, 'rev-list', '--max-parents=0', '--count', BRANCH]), '1')
  assert.throws(() => w.sh(['git', '-C', w.remote, 'merge-base', 'main', BRANCH]))
  // Reported again, it is still one run.
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const again = tallyOf(other).out
  assert.equal(again.landed, 1)
  assert.equal(again.retro.landed_since, 0, 'it landed before the retro, whenever it is reported')
  assert.equal(reportsOn(w).length, 1)
})

test('ac115b: two clones that record at the same time both keep their records, a retro as a run', () => {
  const w = world('shared-race')
  const other = cloneOf(w, 'other', { session: 'session-1' })
  assert.equal(stopped(w, 'ST01').status, 0)
  // As this clone pushes its retro, the other records one of its own first; as it pushes again, the other reports a run.
  eventsOf(other, 'ST03')
  const agent = proposer(other, 'p2', [assessed('Another thing', ['scripts/dev'])])
  const quoted = (words) => words.map((a) => `'${String(a).replaceAll("'", "'\\''")}'`).join(' ')
  const theirs = (...args) => quoted(['env', '-i', ...Object.entries(other.env).map(([k, v]) => `${k}=${v}`), process.execPath, path.join(other.work, '.claude/skills/pinax/loop/loop.mjs'), ...args])
  const raced = path.join(w.fake, 'raced')
  const hook = path.join(w.work, '.git', 'hooks', 'pre-push')
  fs.mkdirSync(path.dirname(hook), { recursive: true })
  fs.writeFileSync(
    hook,
    `#!/bin/sh
echo x >> '${raced}'
cd '${other.work}'
case $(wc -l < '${raced}') in
  *1) ${theirs('retro', 'record', agent)} >/dev/null 2>&1 ;;
  *2) ${theirs('report', '--story', 'ST03', '--status', 'stopped')} >/dev/null 2>&1 ;;
esac
exit 0
`,
    { mode: 0o755 },
  )
  const done = w.loop('retro', 'record', proposer(w, 'p1', [assessed('A thing', ['scripts/dev'])]))
  assert.equal(done.status, 0, done.err)
  assert.ok(fs.existsSync(raced), 'the other clone recorded while this one pushed')
  assert.deepEqual(reportsOn(w).map((r) => r.story).sort(), ['ST01', 'ST03'])
  assert.deepEqual(retrosOn(w).map((r) => r.run).sort(), ['p1', 'p2'].map((agent) => publishedOf({ agent }).run).sort())
})

test('ac115b: only the builds landed after the latest retro on any machine count towards the next', () => {
  const w = world('shared-retro', { config: (c) => (c.models.trials = []) })
  const other = cloneOf(w, 'other', { session: 'session-1' })
  for (let i = 0; i < 20; i++) landedOn(w, `ST${100 + i}`, i)
  for (let i = 0; i < 3; i++) landedOn(other, `ST${200 + i}`, 30 + i)
  // Each has held a retro before its builds: the one that counts is the latest by its time, whatever clone or line holds it.
  const heldIn = (c, at) => {
    fs.mkdirSync(sharedOf(c), { recursive: true })
    fs.appendFileSync(path.join(sharedOf(c), 'retros.jsonl'), `${JSON.stringify({ at, landed: 0, crossed: [], proposals: [], agent: 'before' })}\n`)
  }
  heldIn(w, '2026-11-30T10:00:00.000Z')
  assert.equal(tallyOf(w).out.retro.landed_since, 20)
  const done = other.loop('retro', 'record', proposer(other, 'p1', [assessed('A thing', ['scripts/dev'])]))
  assert.equal(done.status, 0, done.out + done.err)
  assert.equal(retrosOn(w).length, 1, 'the retro is on the branch')
  const { out, text } = tallyOf(w)
  assert.equal(out.retro.landed_since, 0, 'none has landed since the other clone\'s retro')
  assert.equal(out.retro.due, false, out.retro.why)
  lineOf(text, 'retro not due', '0 landed since the last retro')
  heldIn(other, '2026-11-29T10:00:00.000Z')
  assert.equal(tallyOf(other).out.retro.landed_since, 0)
  // One landed after it counts, wherever it ran.
  const after = new Date(Date.now() + 60000).toISOString()
  w.report('ST300', reportOf('ST300', { dollars: 1, start: after, end: after, at: after }))
  assert.equal(tallyOf(w).out.retro.landed_since, 1)
})

test('ac115d: with origin out of reach the step that recorded succeeds and says the record waits, the tally, health and the retro say they may be behind, and it goes with the next push', () => {
  const w = world('shared-offline')
  const url = w.sh(['git', 'remote', 'get-url', 'origin'])
  assert.equal(stopped(w, 'ST01').status, 0)
  w.sh(['git', 'remote', 'set-url', 'origin', path.join(path.dirname(w.work), 'nowhere.git')])
  landedOn(w, 'ST09', 1)
  const offline = stopped(w, 'ST02')
  assert.equal(offline.status, 0, offline.err)
  lineOf(offline.out, 'ST02--session-1', 'waits')
  const { out, text } = tallyOf(w)
  assert.equal(out.landed, 1, 'what the clone has is read')
  assert.match(text, BEHIND)
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  assert.match(health.out, BEHIND)
  const brief = w.loop('retro', 'brief')
  assert.equal(brief.status, 0, brief.err)
  assert.match(brief.out, BEHIND)
  assert.match(w.loop('brief', 'EP1', 'ST01').out, BEHIND, "a story's brief counts a trial's builds")
  const retro = w.loop('retro', 'record', proposer(w, 'p1', [assessed('A thing', ['scripts/dev'])]))
  assert.equal(retro.status, 0, retro.err)
  assert.match(retro.out, /waits/)
  assert.deepEqual(reportsOn(w).map((r) => r.story), ['ST01'])
  // Within reach again: both go with the next.
  w.sh(['git', 'remote', 'set-url', 'origin', url])
  const next = stopped(w, 'ST03')
  assert.equal(next.status, 0, next.err)
  assert.doesNotMatch(next.out, /waits/)
  assert.deepEqual(reportsOn(w).map((r) => r.story).sort(), ['ST01', 'ST02', 'ST03'])
  assert.equal(retrosOn(w).length, 1)
  assert.doesNotMatch(tallyOf(w).text, BEHIND)
})

test('ac115d: a push origin refuses leaves the record waiting, and it goes with the next one that is pushed', () => {
  const w = world('shared-refused')
  const hook = path.join(w.remote, 'hooks', 'pre-receive')
  fs.mkdirSync(path.dirname(hook), { recursive: true })
  fs.writeFileSync(hook, '#!/bin/sh\necho "no records today" >&2\nexit 1\n', { mode: 0o755 })
  const refused = stopped(w, 'ST01')
  assert.equal(refused.status, 0, refused.err)
  lineOf(refused.out, 'ST01--session-1', 'waits')
  assert.equal(onBranch(w).tip, null)
  assert.match(tallyOf(w).text, BEHIND, 'the clone holds a record no other clone has')
  for (const step of [['health'], ['retro', 'brief']]) assert.match(w.loop(...step).out, BEHIND, step.join(' '))
  fs.rmSync(hook)
  // Another program holds the clone's own name for the branch: what was pushed is pushed all the same.
  const lock = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'refs', 'remotes', 'origin', `${BRANCH}.lock`)
  fs.writeFileSync(lock, '')
  const pushed = stopped(w, 'ST02')
  fs.rmSync(lock)
  assert.equal(pushed.status, 0, pushed.err)
  assert.doesNotMatch(pushed.out, /waits/)
  assert.deepEqual(reportsOn(w).map((r) => r.story).sort(), ['ST01', 'ST02'])
})

test("ac115f: a run whose transcripts are not on this machine is named as not measured, never given the report's smaller count", () => {
  const w = world('shared-transcripts', { config: (c) => (c.models.trials = []) })
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  // ST01 ran here: one Read, and one read through the shell its report does not count.
  const lines = buildLines(at)
  lines.push(request('m4', at(465), usage(1000, 10, 10), [{ type: 'tool_use', id: 't4', name: 'Bash', input: { command: 'cat crates/x.rs' } }]), request('m5', at(466), usage(1000, 10, 10), [{ type: 'tool_use', id: 't5', name: 'Bash', input: { command: 'sleep 5' } }]))
  w.transcript(lines)
  w.report('ST01', reportOf('ST01', { start: at(0), end: at(470), at: at(480) }))
  // ST02 ran on another machine: its report counts two reads, its transcripts are there. Its reviewer's too.
  const away = reportOf('ST02', { start: at(1000), end: at(1400), at: at(1500) })
  away.session = 'session-away'
  away.usage.agents = [{ ...away.usage.agents[0], id: 'session-away' }, { id: 'reader-away', label: 'reviewer:general', role: 'reviewer:general', model: 'claude-opus-5-5', start: at(1100), end: at(1200) }]
  away.usage.roles.builder.tools = { Read: 2, Bash: 1 }
  away.usage.roles['reviewer:general'] = { ...away.usage.roles.builder, tools: { Read: 7 }, dollars: 1 }
  w.report('ST02', away)
  const { out, text } = tallyOf(w)
  const role = (name) => out.roles.find((r) => r.role === name)
  assert.equal(role('builder').reads.calls, 2, `ST01's own reads alone: ${JSON.stringify(role('builder').reads)}`)
  assert.equal(role('builder').reads.shell, 1)
  assert.deepEqual(role('builder').reads.not_measured, ['ST02'])
  assert.equal(role('reviewer:general').reads.calls, null, 'measured in no run: no count')
  assert.deepEqual(role('reviewer:general').reads.not_measured, ['ST02'])
  assert.equal(role('builder').dollars, 20, 'what a report holds is still counted')
  lineOf(text, 'role builder', '2 reads', 'not measured', 'ST02')
  lineOf(text, 'role reviewer:general', 'not measured', 'ST02')
  assert.doesNotMatch(lineOf(text, 'role reviewer:general'), /\b[07] reads/)
  assert.equal(out.waits.builds, 1)
  assert.deepEqual(out.waits.not_measured, ['ST02'])
  lineOf(text, "builder's shell", 'not measured', 'ST02')
})

test("ac115f: the reads of a reviewer the loop started are read from its own session's transcript where it is", () => {
  const w = world('shared-reader', { config: (c) => (c.models.trials = []) })
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  const folder = path.join(w.env.CLAUDE_CONFIG_DIR, 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'))
  const read = (n) => request(`r${n}`, at(100 + n), usage(1000, 10, 10), [{ type: 'tool_use', id: `u${n}`, name: 'Bash', input: { command: 'cat crates/x.rs' } }])
  fs.writeFileSync(path.join(folder, 'reader-1.jsonl'), `${[read(1), read(2), read(3)].map((l) => JSON.stringify(l)).join('\n')}\n`)
  const r = reportOf('ST01', { start: at(0), end: at(470), at: at(480) })
  r.usage.agents.push({ id: 'reader-1', label: 'reviewer:general', role: 'reviewer:general', model: 'claude-opus-5-5', start: at(101), end: at(103) })
  r.usage.roles['reviewer:general'] = { ...r.usage.roles.builder, tools: { Bash: 3 }, dollars: 1 }
  w.report('ST01', r)
  const general = tallyOf(w).out.roles.find((x) => x.role === 'reviewer:general')
  assert.equal(general.reads.calls, 3, JSON.stringify(general.reads))
  assert.deepEqual(general.reads.not_measured, [])
})

test("a published record names no session and no agent, and no time but its own and its merge's, in its text, its path or its commit; the clone's copy keeps them, and the run is counted once", () => {
  const w = world('shared-anonymous', { config: (c) => (c.models.trials = []) })
  const session = '0f8fad5b-d9cb-469f-a165-70867728950e'
  const agent = 'a5f2c11710ad7dfeb'
  const time = (m) => `2026-12-01T10:${m}:00.000Z`
  const r = reportOf('ST01', { start: time('01'), end: time('02'), at: time('30') })
  r.session = session
  r.cleaned = true
  r.landed_at = time('29')
  r.span.nested = [{ story: 'ST07', start: time('03'), end: time('04') }]
  r.usage.agents = [{ ...r.usage.agents[0], id: session }, { id: agent, label: agent, role: 'agent', start: time('05'), end: time('06') }]
  r.usage.missing = `no transcript of session ${session}`
  r.line = `feat ST01 landed; no transcript of session ${session}`
  r.compactions = [{ at: time('07'), step: 'gate', pre_tokens: 5, context_after: 1, requests_after: 1, cache_read_after: 1 }]
  r.loop = { faults: [{ step: 'gate', at: time('08'), end: time('09'), minutes: 1, dollars: 0 }] }
  r.ci = { runs: [{ name: 'ci', wall_seconds: 9, jobs: [{ name: 'check', started: time('10'), ended: time('11'), wall_seconds: 9 }] }] }
  r.suite = [{ commit: 'a'.repeat(40), phases: [{ name: 'tests', seconds: 1, cpu: 1, load: { start: 1, end: 2 } }], machine: { id: 'machine-0123456789abcdef', cores: 8, speed: { at: 1797873267.501, factor: 0.5 } } }]
  const kept = path.join(sharedOf(w), 'reports', `ST01--${session}.json`)
  fs.mkdirSync(path.dirname(kept), { recursive: true })
  fs.writeFileSync(kept, JSON.stringify(r))
  fs.writeFileSync(path.join(sharedOf(w), 'retros.jsonl'), `${JSON.stringify({ at: time('20'), landed: 0, crossed: [], proposals: [], agent, cleaned: true })}\n`)
  const before = tallyOf(w).out
  const done = w.loop('records', 'carry', '--push')
  assert.equal(done.status, 0, done.out + done.err)
  const { text, files } = onBranch(w)
  assert.equal(Object.keys(files).length, 2)
  assert.ok(!text.includes(session) && !text.includes(agent), text)
  assert.deepEqual([...new Set(text.match(/2026-12-01T10:\d\d/g))].sort(), [time('20'), time('29'), time('30')].map((t) => t.slice(0, 16)))
  assert.ok(!text.includes('1797873267'))
  const [published] = reportsOn(w)
  assert.deepEqual(published.suite[0].phases[0].load, { start: 1, end: 2 }, 'a load is no time')
  assert.equal(published.usage.minutes, 8)
  assert.equal(published.ci.runs[0].jobs[0].wall_seconds, 9)
  assert.equal(JSON.parse(fs.readFileSync(kept, 'utf8')).session, session, "the clone's copy keeps it")
  // Counted once here, where both copies are, and as much in a clone that has the branch alone.
  for (const t of [tallyOf(w).out, tallyOf(cloneOf(w, 'away')).out]) {
    assert.deepEqual([t.landed, t.runs, t.retro.landed_since, t.health], [before.landed, before.runs, before.retro.landed_since, before.health])
    assert.equal(t.landed, 1)
  }
  assert.equal(w.loop('records', 'carry', '--push').status, 0)
  assert.equal(onBranch(w).text, text, 'run again, it adds nothing')
})
