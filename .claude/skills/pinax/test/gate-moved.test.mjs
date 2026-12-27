// The build loop's offline tests of a gate asked for after `main` moved: `scripts/dev test
// .claude/skills/pinax/test/gate-moved.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, nextOf, world } from './harness.mjs'
import { gateNext, nextIn } from './harness-next.mjs'
import { FIXED, LANE, fast, rebaseHere, reportOf } from './harness-ci.mjs'

const BUILT = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }
// What the stand-in for scripts/dev was asked to run, but for the epic reader, which `next` asks too.
const callsOf = (w) => path.join(w.fake, 'calls')
const ran = (w) => (fs.existsSync(callsOf(w)) ? fs.readFileSync(callsOf(w), 'utf8') : '').split('\n').filter((c) => c && !c.startsWith('epic'))
const refused = (w) => {
  const before = ran(w)
  // The gate first: nothing has fetched main since it moved.
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  assert.match(gate.out, /origin\/main has moved/)
  assert.match(gate.out, /git rebase origin\/main/)
  assert.equal(nextIn(gate.out).step, 'rebase')
  assert.deepEqual(ran(w), before, 'nothing was run')
}
const named = (w) => {
  const next = nextOf(w)
  assert.equal(next.step, 'rebase', `next says so before it names the gate: ${next.why}`)
  assert.equal(next.run, 'git rebase origin/main')
}

test('ac205a: a gate of a change not sent yet runs nothing once main moved, names the rebase, and is no gate of the report', () => {
  const w = world('ac205a-unsent', { at: 'tested' })
  w.commit(BUILT, 'feat(new): the thing')
  w.land(LANE, 'feat(kernel): another lane')
  refused(w)
  named(w)
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  assert.deepEqual(reportOf(w).gates, { runs: 0, failed: 0 })
  rebaseHere(w)
  gateNext(w)
})

test('ac205a: a gate of fixes still to be sent is refused the same way, and next asks where main is by itself', () => {
  const w = world('ac205a-fixes', { ...fast, at: 'pushed' })
  w.commit(FIXED, 'fix(new): the nit')
  w.land(LANE, 'feat(kernel): another lane')
  named(w)
  refused(w)
})

test('ac205a: a change to the specs alone is refused the same way', () => {
  for (const first of [refused, named]) {
    const w = world(`ac205a-specs-${first.name}`)
    w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
    w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
    w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
    w.land(LANE, 'feat(kernel): another lane')
    first(w)
  }
})

test('ac205a: a change that passed and only waits to land is gated as before', () => {
  const w = world('ac205a-waits', { ...fast, at: 'pushed' })
  w.land(LANE, 'feat(kernel): another lane')
  const before = ran(w).length
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.ok(ran(w).length > before)
  assert.doesNotMatch(gate.out, /not asked/)
})

test('ac205a: with no network the gate runs, and says that main was not asked', () => {
  const w = world('ac205a-offline', { at: 'tested' })
  w.commit(BUILT, 'feat(new): the thing')
  fs.renameSync(w.remote, `${w.remote}.away`)
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.match(gate.out, /origin\/main was not asked/)
})
