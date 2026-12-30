// The build loop's offline tests of what send says at its end of a reviewer that gave no answer (ST250): why, whatever the
// drawing of its screens said before: `scripts/dev test .claude/skills/pinax/test/send-reasons.test.mjs`, and every file of
// the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { answering } from './harness-claude.mjs'
import { lineOf, world } from './harness.mjs'

const DAY = 'web/src/screens/day.tsx'
const drawn = (name, code = {}) => world(name, { config: (c) => Object.assign(c.ci, { timeout: 120, poll: 1 }), at: 'gated', base: { [DAY]: 'before\n' }, code: { [DAY]: 'after\n', ...code } })
// What send's list says of the design reviewer.
const saidOf = (w) => {
  const done = w.loop('send')
  assert.equal(done.status, 1, done.out + done.err)
  return lineOf(done.out.split('to answer, one list:')[1] || '', 'the design reviewer gave no answer')
}

test("ac250f: when the design reviewer gives no answer, send's list says why, and not what the drawing said first", () => {
  const w = drawn('ac250f-failed')
  answering(w.fake, 'design', [{ fail: 'the API is down' }, { fail: 'the API is still down' }])
  const line = saidOf(w)
  for (const why of ['the API is down', 'the API is still down', 'send starts it again']) assert.ok(line.includes(why), `${why}: ${line}`)
  assert.doesNotMatch(line, /drawn in|the base's tree starts/)
})

test("ac250f: when the screens could not be drawn, send's list gives the drawing's last words, which say why", () => {
  const w = drawn('ac250f-undrawn', { 'web/broken': 'yes\n' })
  w.write('scripts/dev', w.sh(['cat', 'scripts/dev']).replace('if [[ -s web/broken ]]; then', 'if [[ -s web/broken ]]; then printf "building %s\\n" one two three four >&2;') + '\n', 0o755)
  w.sh(['git', 'commit', '-q', '-a', '-m', 'chore: a drawing that says more', '-m', 'Why.', '-m', 'Story: ST01'])
  assert.equal(w.loop('gate').status, 0)
  const line = saidOf(w)
  assert.match(line, /could not be drawn at the change/)
  assert.match(line, /the screen harbour declares no state/)
  assert.doesNotMatch(line, /building one/)
})
