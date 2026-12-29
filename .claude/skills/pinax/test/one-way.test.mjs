// The build loop's offline tests of the one way a review or a retro is recorded, by the run that starts its reader
// (D-087): `scripts/dev test .claude/skills/pinax/test/one-way.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { ANSWERS, RERATING, proposalsOf, refusedBy, retroBy, world } from './harness.mjs'
import { answering, claudeCalls } from './harness-claude.mjs'
import { retrosOn } from './harness-records.mjs'

test('AC215d: review brief, review record, retro brief and retro record are refused as any unknown step is, write nothing, and the usage names none of them', () => {
  const w = world('ac215d-refused', { at: 'gated' })
  const written = () => fs.readdirSync(path.join(w.work, 'tmp/loop'), { recursive: true }).filter((f) => !/events|asked/.test(f)).sort()
  const before = written()
  for (const [step, gone] of Object.entries({ review: [['brief', 'docs'], ['record', 'general', 'g1'], ['record']], retro: [['brief'], ['record', 'p1']] })) {
    const unknown = w.loop(step, 'no-such-step')
    assert.equal(unknown.status, 2)
    assert.match(unknown.err, /usage: /)
    assert.doesNotMatch(unknown.err, /\b(?:brief|record)\b/, `${step}'s usage`)
    for (const args of gone) {
      const said = w.loop(step, ...args)
      assert.deepEqual([said.status, said.out, said.err], [2, unknown.out, unknown.err], `${step} ${args.join(' ')}`)
    }
  }
  assert.deepEqual(written(), before)
  assert.equal(proposalsOf(w), null)
})

test("AC215d: a reviewer's answer with no findings, or with a finding that is none, is refused by the run that started it, both times, and nothing is recorded", () => {
  const w = world('ac215d-review', { at: 'gated' })
  for (const [output, why] of [
    [{ ...RERATING }, /no findings/],
    [{ findings: 'none', ...RERATING }, /no findings/],
    [{ findings: ['a nit'], ...RERATING }, /finding 1 is not an object/],
    [{ findings: [null], ...RERATING }, /finding 1 is not an object/],
  ]) {
    const calls = claudeCalls(w.fake).length
    assert.match(refusedBy(w, 'general', output), why)
    assert.equal(claudeCalls(w.fake).length, calls + 2, 'started again once')
  }
})

test("AC215d: a proposer's answer with no list of proposals is refused by the run that started it, both times, and nothing is recorded", () => {
  const w = world('ac215d-retro')
  for (const proposals of [undefined, 'none']) {
    const calls = claudeCalls(w.fake).length
    const done = retroBy(w, proposals)
    assert.equal(done.status, 1, done.out + done.err)
    assert.match(done.err, /nothing recorded: [^\n]*no proposals/)
    assert.equal(claudeCalls(w.fake).length, calls + 2, 'started again once')
    assert.equal(proposalsOf(w), null)
    assert.deepEqual(retrosOn(w), [], 'no retro is held, so the next one is as due as before')
  }
  const last = { proposals: [], test_speed: { none: 'no suite grew' }, ...ANSWERS }
  answering(w.fake, 'retro', [{ output: { ...last, proposals: null } }, { output: last }])
  const again = w.loop('retro', 'run')
  assert.equal(again.status, 0, again.out + again.err)
  assert.match(again.out, /started again: [^\n]*no proposals/, 'the second try recorded')
  assert.deepEqual(proposalsOf(w), [])
  assert.equal(retrosOn(w).length, 1)
})
