// The build loop's offline tests of the report `send` writes once it has merged, and of what a build's minutes are:
// `scripts/dev test .claude/skills/pinax/test/landed-report.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { nextOf, pushStory, reportOf as planted, request, tallied, toolResult, usage, world } from './harness.mjs'
import { nextIn } from './harness-next.mjs'
import { remoteRev, reportOf } from './harness-ci.mjs'
import { reportsOn } from './harness-records.mjs'

const round = { config: (c) => Object.assign(c.ci, { timeout: 120, poll: 1 }) }
const landed = (w) => {
  const done = w.loop('send')
  assert.equal(done.status, 0, done.out + done.err)
  assert.match(done.out, /^merged pull request #5/m)
  return done.out
}

test('ac205b: send writes the report once it has merged, prints its line and shares it', () => {
  const w = world('ac205b-send', { ...round, at: 'gated' })
  const out = landed(w)
  assert.ok(fs.existsSync(path.join(w.records, 'report.json')), `a report: ${out}`)
  assert.equal(reportOf(w).status, 'landed')
  assert.match(out, /^feat ST01 landed: /m)
  assert.equal(nextIn(out).step, 'done')
  assert.equal([...out.matchAll(/^ST01: /gm)].length, 1, `what is next, once: ${out}`)
  assert.deepEqual(reportsOn(w).map((r) => r.story), ['ST01'])
})

test('ac205b: while send writes the report the records say so, and no more once it ended', () => {
  const w = world('ac205b-reporting', { ...round, at: 'pushed' })
  const marker = path.join(w.records, 'reporting')
  // The report's push to the records' branch, seen from its hook.
  const hook = path.join(w.remote, 'hooks/pre-receive')
  fs.mkdirSync(path.dirname(hook), { recursive: true })
  fs.writeFileSync(hook, `#!/bin/sh\ngrep -q loop-records && { [ -f '${marker}' ] && echo yes || echo no; } >> '${w.fake}/seen'\nexit 0\n`, { mode: 0o755 })
  landed(w)
  assert.match(fs.readFileSync(path.join(w.fake, 'seen'), 'utf8'), /^yes$/m)
  assert.ok(!fs.existsSync(marker))
})

test('ac205b: the report send writes is made by the loop the merge left on main', () => {
  const w = world('ac205b-copy', { ...round, copy: true })
  pushStory(w)
  landed(w)
  assert.ok(fs.existsSync(path.join(w.records, 'report.json')), 'a report')
  assert.equal(reportOf(w).measures?.loop, remoteRev(w, 'main'))
})

test('ac205b: a report that cannot be written leaves the change landed, says why, and is what next names', () => {
  const w = world('ac205b-none', { ...round, at: 'pushed' })
  delete w.env.CLAUDE_CODE_SESSION_ID
  const out = landed(w)
  assert.match(out, /report was not written: .*no session/)
  assert.equal(nextIn(out).step, 'report')
  w.env.CLAUDE_CODE_SESSION_ID = 'session-1'
  assert.equal(w.loop('send').status, 0, 'and send again writes it')
  assert.equal(nextOf(w, '--story', 'ST01').step, 'done')
})

test("ac205c: a landed build's minutes end at its merge, whenever its report is written", () => {
  const w = world('ac205c-merge', { ...round, at: 'landed' })
  const merge = Date.parse(w.sh(['git', 'show', '-s', '--format=%cI', 'origin/main']))
  const after = (minutes) => new Date(merge + minutes * 60000).toISOString()
  // Begun half an hour before it merged.
  const file = path.join(w.records, 'events.jsonl')
  const events = fs.readFileSync(file, 'utf8').trim().split('\n').map((l) => JSON.parse(l))
  fs.writeFileSync(file, events.map((e) => `${JSON.stringify(e.step === 'brief' ? { ...e, at: after(-30), end: after(-30) } : e)}\n`).join(''))
  // Its work, the night, and the request that reports it the next morning.
  w.transcript([-24, -10, -1, 600].map((m) => request(`m${m}`, after(m), usage(1000, 10, 10))))
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const { minutes, idle_minutes } = reportOf(w).usage
  assert.deepEqual([minutes, idle_minutes], [24, 0], 'the night after the merge is in neither')
})

const CALL = (id, name = 'Bash', input = { command: 'scripts/dev test' }) => [{ type: 'tool_use', id, name, input }]
const notice = (id, at) => ({ type: 'queue-operation', operation: 'enqueue', timestamp: at, content: `<task-notification>\n<task-id>b1</task-id>\n<tool-use-id>${id}</tool-use-id>\n<status>completed</status>\n</task-notification>` })
// A stopped run of ST01 whose transcript and events are those given, by the minute.
const spent = (name, lines, events) => {
  const w = world(name)
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const t0 = Date.now() + 60000
  const at = (minute) => new Date(t0 + minute * 60000).toISOString()
  w.transcript(lines(at))
  fs.appendFileSync(path.join(w.records, 'events.jsonl'), events(at).map((e) => `${JSON.stringify(e)}\n`).join(''))
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  return { ...reportOf(w).usage, out: done.out }
}
const ask = (id, at, content) => request(id, at, usage(1000, 10, 10), content)

test('ac205c: a stretch longer than an hour in which nothing ran is left out and told, and one that is not longer stays', () => {
  const spentOn = spent('ac205c-idle', (at) => [ask('m1', at(0)), ask('m2', at(60)), ask('m3', at(121)), ask('m4', at(131))], () => [])
  assert.equal(spentOn.minutes, 70)
  assert.equal(spentOn.idle_minutes, 61)
  assert.match(spentOn.out, /70 min \(61 more in which nothing ran/)
})

test('ac205c: a long command is work, in the foreground, in the background, and as a step of the loop', () => {
  const { minutes, idle_minutes } = spent(
    'ac205c-long',
    (at) => [
      ask('m1', at(0), CALL('t1')),
      toolResult('t1', at(90), 'ok'),
      ask('m2', at(91), CALL('t2', 'Bash', { command: 'scripts/dev test --repeat 50 x', run_in_background: true })),
      toolResult('t2', at(91), 'Command running in background with ID: b1'),
      notice('t2', at(191)),
      ask('m3', at(192)),
      ask('m4', at(300)),
    ],
    (at) => [{ step: 'repeat', at: at(193), end: at(299), exit: 0 }],
  )
  assert.equal(minutes, 300)
  assert.equal(idle_minutes, 0)
})

test('ac205c: a wait for CI in a stretch left out is not taken off twice', () => {
  const { minutes, build_minutes } = spent(
    'ac205c-wait',
    (at) => [ask('m1', at(0)), ask('m2', at(200))],
    (at) => [{ step: 'push', at: at(10), end: at(10), exit: 0 }, { step: 'ci', at: at(190), end: at(190), exit: 0, ok: true }],
  )
  assert.equal(minutes, 20)
  assert.equal(build_minutes, 20)
})

// A build landed at 10:24 or later, as a report from before said it: its minutes ran to the next morning.
const DAY = '2026-12-26T'
const NEXT = '2026-12-27T09:27:00Z'
const before = (story, size, landed_at, minutes, session = 'session-1') => {
  const r = { ...planted(story, { size, start: `${DAY}10:00:00Z`, end: NEXT, at: NEXT }), landed_at, session }
  Object.assign(r.usage, { minutes, build_minutes: minutes - 4, ci_wait_minutes: 4 })
  r.usage.agents[0].id = session
  return r
}

test('ac205c: the tally and health end the minutes of a build already landed at its merge, leave out what they can read, and name what they cannot', () => {
  const w = world('ac205c-tally', { config: (c) => (c.models.trials = []) })
  const at = (h, m) => `${DAY}${h}:${m}:00Z`
  w.transcript([ask('m1', at('10', '00')), ask('m2', at('10', '20')), ask('m3', at('13', '20')), ask('m4', at('13', '40')), ask('m5', NEXT)])
  w.report('ST21', before('ST21', 'XS', at('10', '24'), 1407))
  w.report('ST22', before('ST22', 'S', at('14', '00'), 1407))
  w.report('ST23', before('ST23', 'M', at('14', '00'), 1407, 'gone'))
  // As another machine published it: no times but its own and its merge's.
  const { span: _, session: _s, ...published } = before('ST24', 'M', at('14', '00'), 1407)
  published.run = 'run-0123456789abcdef'
  published.usage.agents = [{ label: 'session', role: 'builder' }]
  w.report('ST24', published)
  const { out, text } = tallied(w)
  const minutes = Object.fromEntries(Object.entries(out.health).map(([k, h]) => [k, h.minutes]))
  assert.deepEqual(minutes, { XS: 20, S: 56, M: 236 })
  const named = /^build minutes that may hold hours .*: (.*) \(no transcripts/m
  assert.match(text, named)
  assert.deepEqual(text.match(named)[1].split(', ').sort(), ['ST23', 'ST24'])
  const health = w.loop('health').out
  assert.match(health, named)
  assert.match(health, /XS 1 run[^;]* 20 build min/)
})
