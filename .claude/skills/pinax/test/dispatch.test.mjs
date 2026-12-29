// The build loop's offline tests of how a step runs origin/main's copy of the loop (ST68), the named set that proves it (each world `copy`; every other test runs the branch's loop): in the step's own process,
// its argv, output and exit status as the copy gives them, and a copy that fails to load a loop fault naming the file.
// `scripts/dev test .claude/skills/pinax/test/dispatch.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world } from './harness.mjs'

const COPY = '.claude/skills/pinax/loop'
test("a step runs origin/main's copy in its own process, with its argv, its output and its exit status", () => {
  const w = world('in-process', { copy: true })
  // origin/main's loop.mjs, as another change landed it: it says where it runs, from what, with which arguments.
  w.land(
    {
      [`${COPY}/loop.mjs`]: [
        "import fs from 'node:fs'",
        'fs.writeFileSync(`${process.env.FAKE_DIR}/copy.json`, JSON.stringify({ pid: process.pid, argv: process.argv.slice(2), source: process.env.LOOP_SOURCE, commit: process.env.LOOP_COMMIT }))',
        "process.stdout.write('the copy ran\\n')",
        'process.exit(5)',
        '',
      ].join('\n'),
    },
    'chore: a loop that says where it runs',
  )
  w.sh(['git', 'fetch', '-q', 'origin'])
  const base = w.sh(['git', 'rev-parse', 'origin/main'])
  const done = w.loop('next', '--json')
  assert.equal(done.status, 5, done.out + done.err)
  assert.equal(done.out, 'the copy ran\n')
  const said = JSON.parse(fs.readFileSync(path.join(w.fake, 'copy.json'), 'utf8'))
  assert.equal(said.pid, done.pid, "the copy ran in the step's own process")
  assert.deepEqual(said.argv, ['next', '--json'])
  assert.equal(said.source, 'origin/main')
  assert.equal(said.commit, base)
})

test("a copy that fails to load ends the step with the loop's fault, naming the file that failed", () => {
  const w = world('load-fails', { copy: true })
  const lib = fs.readFileSync(path.join(w.work, COPY, 'lib.mjs'), 'utf8')
  w.land({ [`${COPY}/lib.mjs`]: `${lib}\nexport const broken = (\n` }, 'chore: a loop whose lib.mjs does not parse')
  w.sh(['git', 'fetch', '-q', 'origin'])
  const done = w.loop('next')
  assert.equal(done.status, 3, done.out + done.err)
  assert.match(done.err, /lib\.mjs/)
})

test("a step's own module that fails to load, loaded after the copy, ends the step with the loop's fault, naming it", () => {
  const w = world('step-fails', { copy: true })
  const state = fs.readFileSync(path.join(w.work, COPY, 'review-state.mjs'), 'utf8')
  w.land({ [`${COPY}/review-state.mjs`]: `${state}\nexport const broken = (\n` }, 'chore: a loop whose review-state.mjs does not parse')
  w.sh(['git', 'fetch', '-q', 'origin'])
  const done = w.loop('next')
  assert.equal(done.status, 3, done.out + done.err)
  assert.match(done.err, /review-state\.mjs/)
  assert.doesNotMatch(done.err, /lib\.mjs/)
})
