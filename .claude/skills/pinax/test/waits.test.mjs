// The build loop's offline tests of how the builder waits (EP16's AC103e): the tally's shell measure gives the seconds
// the builder's `sleep` commands slept and the commands its shell moved to the background, summed by size, and the
// measure's entry names the decisions they serve. `scripts/dev test .claude/skills/pinax/test/waits.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { LOOP, world, reportOf, request, toolResult, usage, lineOf } from './harness.mjs'

const t0 = Date.parse('2026-12-01T10:00:00Z')
const at = (s) => new Date(t0 + s * 1000).toISOString()
// A request of the builder that runs one shell command, its result 40 characters back.
const bash = (n, second, command, background = false) => [
  request(`m${n}`, at(second), usage(200000, 100, 100), [{ type: 'tool_use', id: `t${n}`, name: 'Bash', input: { command, ...(background ? { run_in_background: true } : {}) } }]),
  // Claude Code gives the task's id in the result of a command that ran in the background, asked for or moved there.
  { ...toolResult(`t${n}`, at(second + 1), 'x'.repeat(40)), ...(background ? { toolUseResult: { stdout: '', stderr: '', backgroundTaskId: `a${n}` } } : {}) },
]

// A command the shell moved to the background as Claude Code records it: its result says so, with the task's id.
const moved = (n, second, command) => [
  request(`m${n}`, at(second), usage(200000, 100, 100), [{ type: 'tool_use', id: `t${n}`, name: 'Bash', input: { command } }]),
  { ...toolResult(`t${n}`, at(second + 1), `Command did not complete within its 120s timeout and was moved to the background (ID: b${n}).`), toolUseResult: { stdout: '', stderr: '', backgroundTaskId: `b${n}`, timedOutAfterMs: 120000 } },
]

test('ac103e_the_tally_gives_the_seconds_slept_and_the_commands_moved_to_the_background_by_size', () => {
  const w = world('waits-by-size')
  // The first M build: two sleeps (60 s and 2 m), one command the builder asked to run in the background (counted apart: its
  // own choice), one the shell moved there. Then the S build: one sleep. Then a second M build: two more sleeps (5 s and 100 s, the second moved), summed with the first's.
  w.transcript([
    ...bash(1, 0, 'sleep 60 && cat tmp/out'),
    ...bash(2, 10, 'sleep 2m'),
    ...bash(3, 20, 'scripts/dev check', true),
    ...moved(4, 30, 'scripts/dev test tests/tests/a.rs'),
    request('m5', at(40), usage(300000, 10, 10)),
    ...bash(6, 1000, 'sleep 30'),
    ...bash(7, 1010, 'git log -1'),
    request('m8', at(1020), usage(300000, 10, 10)),
    ...bash(9, 2000, 'sleep 5'),
    ...moved(10, 2010, 'sleep 100'),
    request('m11', at(2020), usage(300000, 10, 10)),
  ])
  w.report('ST03', reportOf('ST03', { size: 'M', start: at(2000), end: at(2025), at: at(2030) }))
  w.report('ST01', reportOf('ST01', { size: 'M', start: at(0), end: at(45), at: at(50) }))
  w.report('ST02', reportOf('ST02', { size: 'S', start: at(1000), end: at(1025), at: at(1030) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const out = JSON.parse(tally.out)
  assert.equal(out.shell.find((k) => k.kind === 'sleep')?.calls, 5, 'the kinds are still counted')
  assert.ok(out.waits, 'the tally gives the builder\'s waits')
  assert.deepEqual(out.waits.by_size.M, { builds: 2, sleeps: 4, sleep_seconds: 285, asked: 1, background: 2 })
  assert.deepEqual(out.waits.by_size.S, { builds: 1, sleeps: 1, sleep_seconds: 30, asked: 0, background: 0 })
  assert.deepEqual(
    { sleeps: out.waits.sleeps, sleep_seconds: out.waits.sleep_seconds, asked: out.waits.asked, background: out.waits.background },
    { sleeps: 5, sleep_seconds: 315, asked: 1, background: 2 },
    'the totals over the builds',
  )
  const text = w.loop('tally').out
  lineOf(text, "builder's shell waits", '5 sleeps', '315 s', '2 moved to the background', '1 asked to run there')
  lineOf(text, "builder's shell waits", 'M:', '285 s')
  lineOf(text, "builder's shell waits", 'S:', '30 s')
})

test("ac103e_a_build_that_never_waited_counts_none", () => {
  const w = world('waits-none')
  w.transcript([...bash(1, 0, 'git status'), request('m2', at(10), usage(300000, 10, 10))])
  w.report('ST01', reportOf('ST01', { size: 'S', start: at(0), end: at(12), at: at(15) }))
  const out = JSON.parse(w.loop('tally', '--json').out)
  assert.ok(out.waits, 'the tally gives the builder\'s waits')
  assert.deepEqual(out.waits.by_size.S, { builds: 1, sleeps: 0, sleep_seconds: 0, asked: 0, background: 0 })
})

test("ac103e_the_shell_measure_names_how_the_builder_waits_and_how_much_output_it_carries_among_its_decisions", () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  const shell = cfg.measures.list.find((m) => m.key === 'shell')
  assert.ok(shell, 'the shell measure is declared')
  assert.match(shell.decision, /how the builder waits/)
  assert.match(shell.decision, /how much of a command's output it carries/)
  assert.match(shell.decision, /which shell reads a script takes over/, 'the decision it served before is kept')
})
