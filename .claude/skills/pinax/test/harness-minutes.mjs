// The harness's run of a build told by the minute, whose report says where its minutes went (not a test file itself),
// beside harness.mjs.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { reportOf, request, toolResult, usage, world } from './harness.mjs'

// A stopped run of ST01 by the minute: the builder's requests, each command of its own `[from, to]`, the loop's steps `[step, from, to, fields]` and the
// reviewers' runs `[kind, from, to]`, and the span of another run of the session nested in it. A step's `waited`, `[from, to]`, is when it waited for a turn.
export const spent = (name, asked, steps, readers, nested = null) => {
  const w = world(name)
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const t0 = Date.now() + 60000
  const at = (minute) => new Date(t0 + minute * 60000).toISOString()
  const ask = (m, content) => request(`m${m}`, at(m), usage(1000, 10, 10), content)
  const command = ([from, to]) => [ask(from, [{ type: 'tool_use', id: `t${from}`, name: 'Bash', input: { command: 'scripts/dev test tests/tests/a.rs' } }]), toolResult(`t${from}`, at(to), 'ok')]
  w.transcript(asked.flatMap((m) => (Array.isArray(m) ? command(m) : [ask(m)])))
  const keep = (file, list) => fs.appendFileSync(path.join(w.records, file), list.map((e) => `${JSON.stringify(e)}\n`).join(''))
  keep('events.jsonl', steps.map(([step, from, to, fields = {}]) => ({ step, at: at(from), end: at(to), exit: 0, ...fields, ...(fields.waited ? { waited: { at: at(fields.waited[0]), end: at(fields.waited[1]), seconds: 60 * (fields.waited[1] - fields.waited[0]) } } : {}) })))
  keep('reader-runs.jsonl', readers.map(([kind, from, to]) => ({ kind, role: `reviewer:${kind}`, started: at(from), ended: at(to) })))
  if (nested) w.report('spec-0123456789ab', reportOf('spec-0123456789ab', { at: at(nested[1]), start: at(nested[0]), end: at(nested[1]) }))
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  return { w, out: done.out, usage: JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).usage }
}
