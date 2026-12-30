// The build loop's offline tests of what is told of the turns full checks take (ST253): the time waited for one, in the
// gate's record, the build's report and the tally, and who `drive/pulse` says has one: `scripts/dev test
// .claude/skills/pinax/test/turns-told.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's, its turns harness-turns.mjs's, the machine harness-worktrees.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP, lineOf, reportOf, request, tallied, usage, world } from './harness.mjs'
import { begun } from './harness-ci.mjs'
import { spent } from './harness-minutes.mjs'
import { reportsOn } from './harness-records.mjs'
import { ONE, SHORT, TURNS, TWO, WAITS, built, checks, hold, passed, secondsOf } from './harness-turns.mjs'
import { machine } from './harness-worktrees.mjs'

test("ac253c: the time a gate waited is in its record and in the build's report, apart from what its check took", async () => {
  const w = built('ac253c-gate', ONE)
  w.answers({ 'hold-check': '' })
  const holder = await hold(w.env, 1)
  const began = Date.now()
  const going = begun(w, 'gate')
  await going.until(() => WAITS.test(going.said()), 'it waits')
  await secondsOf(4)
  await holder.end()
  await going.until(() => checks(w) === 1, 'its turn has come')
  const most = (Date.now() - began) / 1000 + 1
  await secondsOf(4)
  fs.rmSync(path.join(w.fake, 'hold-check'))
  const out = await passed(going)
  const { waited, suite } = JSON.parse(fs.readFileSync(path.join(w.records, `gate-${w.sh(['git', 'rev-parse', 'HEAD^{tree}'])}.json`), 'utf8'))
  assert.ok(waited?.seconds >= 4 && waited.seconds <= most, `${waited?.seconds} s of ${most}`)
  lineOf(out, `waited ${waited.seconds} s for a turn`)
  assert.ok(suite.wall_seconds >= 3.5 && suite.wall_seconds < 4 + most - waited.seconds + 3, `the check's own: ${suite.wall_seconds}`)

  // The report of this very gate, its session's requests on both sides of it.
  const at = (time) => new Date(time).toISOString()
  w.transcript([request('m1', at(began - 1000), usage(1000, 10, 10)), request('m2', at(Date.now()), usage(1000, 10, 10))])
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const steps = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).usage.step_minutes
  assert.ok(steps.turns >= 0.1 && Math.abs(steps.turns - waited.seconds / 60) < 0.11, JSON.stringify(steps))
})

test("ac253c: a build's report and the shared records keep the minutes waited for a turn apart from the gates', and they add up", () => {
  const waited = (from, to) => ({ waited: [from, to] })
  const { w, out, usage: u } = spent(
    'ac253c-report',
    [0, 60],
    [
      ['gate', 10, 17, waited(11, 14)],
      // One that found no turn.
      ['gate', 20, 25, { ...waited(20, 25), exit: 2, no_turn: true }],
      ['gate', 30, 34],
    ],
    [],
  )
  assert.deepEqual(u.step_minutes, { red: 0, turns: 8, gates: [4, 0, 4], reviews: [], builder: 44 })
  assert.deepEqual(reportsOn(w)[0].usage.step_minutes, u.step_minutes, 'the shared records')
  assert.equal(u.build_minutes, 60)
  lineOf(out, 'waits for a turn 8', 'gates 4, 0 and 4')
})

test('ac253c: the tally sums what the builds waited for a turn, those reported before there were any having waited for none', () => {
  const w = world('ac253c-tally')
  for (const [i, turns] of [4, 0, undefined, 2.5].entries()) {
    const at = `2026-12-10T0${i}:00:00Z`
    const r = reportOf(`ST1${i}`, { size: 'M', at, start: at, end: at })
    w.report(`ST1${i}`, { ...r, usage: { ...r.usage, step_minutes: { red: 1, ...(turns === undefined ? {} : { turns }), gates: [3], reviews: [], builder: 20 } } })
  }
  const { out, text } = tallied(w)
  assert.deepEqual(out.step_minutes.turns, { builds: 2, minutes: 6.5 })
  lineOf(text, 'waited for a turn', '6.5 min', '2 of 4 builds')
})

test('ac253d: where XDG_STATE_HOME is not set the turns are in the home, one place for every clone and project', async () => {
  const w = built('ac253d-home', SHORT)
  const home = path.join(w.env.HOME, '.local/state')
  delete w.env.XDG_STATE_HOME
  await hold({ XDG_STATE_HOME: home }, 1)
  const gate = w.loop('gate')
  assert.equal(gate.status, 2, gate.out + gate.err)
  assert.equal(checks(w), 0)
})

const machineOf = (name, turns) => {
  const m = machine(name, { '.claude/skills/pinax/loop/config.json': JSON.stringify({ ...JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')), turns }) })
  const pulse = () => {
    const done = m.run('pulse')
    assert.equal(done.status, 0, done.out)
    return done.out
  }
  return { m, pulse, state: { XDG_STATE_HOME: m.env.XDG_STATE_HOME } }
}

test('ac253d: of two turns drive/pulse names the holder of each, and says nothing of a gate that was killed', async () => {
  const { m, pulse, state } = machineOf('ac253d-two', TWO)
  await hold(m.env, 1)
  const w = built('ac253d-second', TWO, state)
  w.answers({ 'hold-check': '' })
  const going = begun(w, 'gate')
  await going.until(() => checks(w) === 1, 'it has the second turn')
  const said = pulse()
  lineOf(said, 'turn 1', 'another project')
  lineOf(said, 'turn 2', 'ST01', w.work)
  for (let n = 3; n <= TURNS; n++) await hold(m.env, n)
  const other = built('ac253d-third', TWO, state)
  const waiting = begun(other, 'gate')
  await waiting.until(() => WAITS.test(waiting.said()), 'the third waits')
  lineOf(pulse(), 'waits for a turn', other.work)
  for (const one of [waiting, going]) one.child.kill('SIGKILL')
  fs.rmSync(path.join(w.fake, 'hold-check'))
  await Promise.all([waiting.ended, going.ended])
  // What they left says a process that lives, as once their number is another's.
  const folder = path.join(state.XDG_STATE_HOME, 'check-turns')
  for (const [i, left] of fs.readdirSync(folder).filter((n) => !/^\d$/.test(n)).entries()) {
    const text = fs.readFileSync(path.join(folder, left), 'utf8').replaceAll(new RegExp(`\\b(?:${waiting.child.pid}|${going.child.pid})\\b`, 'g'), String(process.pid))
    fs.writeFileSync(path.join(folder, `${i ? process.ppid : process.pid}${path.extname(left)}`), text)
  }
  await hold(m.env, 2)
  const after = pulse()
  lineOf(after, 'turn 2', 'another project')
  assert.doesNotMatch(after, WAITS)
  assert.ok(!after.includes(w.work), after)
})

test("ac253d: drive/pulse says who has each turn, another project's program among them, and who waits", async () => {
  const { m, pulse, state } = machineOf('ac253d', ONE)
  lineOf(pulse(), 'turn 1', 'free')
  const holder = await hold(m.env, 1)
  lineOf(pulse(), 'turn 1', 'another project')

  const w = built('ac253d-gate', ONE, state)
  w.answers({ 'hold-check': '' })
  const going = begun(w, 'gate')
  await going.until(() => WAITS.test(going.said()), 'it waits')
  const waiting = pulse()
  lineOf(waiting, 'turn 1', 'another project')
  lineOf(waiting, 'waits for a turn', 'ST01', w.work)
  await holder.end()
  await going.until(() => checks(w) === 1, 'its turn has come')
  const running = pulse()
  lineOf(running, 'turn 1', 'ST01', w.work)
  assert.doesNotMatch(running, WAITS)
  fs.rmSync(path.join(w.fake, 'hold-check'))
  await passed(going)
  lineOf(pulse(), 'turn 1', 'free')
})
