// The build loop's offline tests of how a step ends once it has printed all it had to say (ST250): with its own status,
// however slowly its output is read and when nobody reads it to its end: `scripts/dev test
// .claude/skills/pinax/test/step-ends.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world } from './harness.mjs'

// A step that has filled the pipe it prints to, however much that takes, before its own words, and holds something open that would keep it alive.
// Its clock runs 20 times as fast, so what it would do in 20 s, had it given its reader a time, it does in one.
const SAID_BEFORE = `--import data:text/javascript,${encodeURIComponent(`if (process.argv[1]?.endsWith('loop.mjs')) { const later = setTimeout; globalThis.setTimeout = (f, ms, ...args) => later(f, ms / 20, ...args); while (!process.stdout.writableLength) process.stdout.write('.'.repeat(1024)); setInterval(() => {}, 1000) }`)}`
// The step run with what it prints going where `reads` takes it: its status, null when it had not ended after 20 s.
const ended = async (w, args, reads, { together = false } = {}) => {
  const err = path.join(w.fake, 'said-beside')
  const over = path.join(w.fake, 'over')
  for (const file of [err, over]) fs.rmSync(file, { force: true })
  const step = `"$NODE" "$LOOP" ${args.join(' ')} 2>${together ? '&1' : '"$BESIDE"'}`
  const events = path.join(w.records, 'events.jsonl')
  const had = fs.existsSync(events) ? fs.readFileSync(events, 'utf8').split('\n').length - 1 : 0
  const env = { ...w.env, EVENTS: events, OVER: over, HAD: String(had), NODE: process.execPath, LOOP: path.join(w.work, '.claude/skills/pinax/loop/loop.mjs'), STEP_OPTIONS: SAID_BEFORE, BESIDE: err }
  const child = spawn('bash', ['-c', `{ NODE_OPTIONS="$STEP_OPTIONS" timeout -s KILL 20 ${step}; echo "ended $?" >&3; : >"$OVER"; } | ${reads}`], { cwd: w.work, env, stdio: ['ignore', 'pipe', 'ignore', 'pipe'] })
  const said = { 1: '', 3: '' }
  for (const i of [1, 3]) child.stdio[i].on('data', (data) => (said[i] += data))
  await new Promise((done) => child.on('close', done))
  const status = Number(/^ended (\d+)$/m.exec(said[3])?.[1])
  return { status: status === 137 ? null : status, out: said[1].replace(/^\.+/, ''), err: fs.existsSync(err) ? fs.readFileSync(err, 'utf8') : '' }
}
// Read, whole, only once the step has recorded its event, which it does as it ends, and has had a second more to end by
// itself, 20 of its own; or at once when it is over, whatever it recorded.
const SLOWLY = '{ until [[ -e $OVER ]] || (( $(cat "$EVENTS" 2>/dev/null | wc -l) > HAD )); do sleep 0.02; done; for i in {1..50}; do [[ -e $OVER ]] || sleep 0.02; done; cat; }'
const FIRST_WORDS = 'head -c 5'

test('ac250b: a step whose output is read slowly ends once all of it is read, with its own status', async () => {
  const w = world('ac250b-slowly')
  const brief = await ended(w, ['brief', 'EP1', 'ST01', '--json'], SLOWLY)
  assert.equal(brief.status, 0, brief.err)
  assert.equal(JSON.parse(brief.out).story.id, 'ST01', 'and its words are whole')
  // What it says of its refusal goes the same way as its output.
  const refused = await ended(w, ['review', 'answer'], SLOWLY, { together: true })
  assert.equal(refused.status, 2, `refused, and no fault of the loop's: ${refused.out}`)
  assert.match(refused.out, /loop review: usage: review answer <id> .*--reject <why>\n/, 'and its words are whole')
  assert.doesNotMatch(refused.out, /the loop failed/)
})

test('ac250b: a step whose reader stops early ends with its own status', async () => {
  const w = world('ac250b-early')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  for (const [args, status] of [[['next'], 0], [['ready'], 1], [['review', 'answer'], 2]]) {
    assert.equal(w.loop(...args).status, status, 'read whole')
    for (const together of [false, true]) {
      const done = await ended(w, args, FIRST_WORDS, { together })
      assert.equal(done.status, status, `${args.join(' ')}${together ? ', its errors read with its words' : ''}: ${done.err}`)
      if (!together) assert.doesNotMatch(done.err, /EPIPE|the loop failed/)
    }
  }
})
