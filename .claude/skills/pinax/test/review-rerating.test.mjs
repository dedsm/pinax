// The build loop's offline tests of the general reviewer's re-rating and the risk it sets after the code:
// `scripts/dev test .claude/skills/pinax/test/review-rerating.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { RERATING, world, TABLE, briefText, refusedBy, reviewBy, nextOf, HELD, declaring, builtToGate } from './harness.mjs'
import { gateNext, nextIn } from './harness-next.mjs'

test('the general reviewer is given the declared calls and the facts, and its review is refused without a re-rating', () => {
  const w = world('rerate-brief', { at: 'tested', declaration: TABLE })
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'scripts/check.d/more': '#!/bin/sh\n' })
  assert.match(refusedBy(w, 'general', { findings: [] }), /re-rating/)
  const said = briefText(w.records, 'general')
  assert.match(said, /one small behaviour in one crate/, "the size's reason")
  assert.match(said, /it adds one function and publishes nothing/, "the risk's reason")
  assert.match(said, /the sandbox, the dev commands or CI \(medium\)/, "the risk the diff's paths trigger")
  assert.match(said, /\d+ lines, code and tests together/, 'the lines measured')
  assert.match(said, /contexts the diff reaches: [^\n]*New things/, 'the contexts the diff reaches')
  assert.match(said, /"risk_reason"/, 'its answer holds the re-rating')
  for (const wrong of [{ risk_reason: ' ' }, { size_reason: ' ' }, { risk: 'extreme' }, { size: 'XL' }]) {
    assert.match(refusedBy(w, 'general', { findings: [], ...RERATING, ...wrong }), /re-rating/, 'a re-rating needs each reason, a size and a risk there are')
  }
  const recorded = reviewBy(w, w.records, 'general', 'g2')
  assert.match(recorded, /re-rated: size S/)
  assert.match(recorded, /risk now: medium/, 'the re-rating held at its floor, the diff')
  assert.match(nextIn(recorded).why, /one closing reviewer/, 'no security reviewer at medium: the closing read is next')
})

test('after the code the risk is the highest re-rating, at its floors: the security reviewer follows it, in the same round', () => {
  // Re-rated higher: the security reviewer, then, the finding fixed, the closing read alone.
  const up = world('rerate-up', { at: 'gated' })
  reviewBy(up, up.records, 'general', 'g1', [{ severity: 'low', title: 'a nit', where: 'x:1', why: 'y' }], { risk: 'high', risk_reason: 'it reaches the commit path after all' })
  let next = nextOf(up)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)
  reviewBy(up, up.records, 'security', 's1')
  const fix = up.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the nit')
  assert.equal(up.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  next = gateNext(up)
  assert.deepEqual(next.kinds, ['closing'], next.why)

  // Several general reviews: the highest re-rating counts, a later lower one taking nothing away.
  const many = world('rerate-many', { at: 'gated' })
  reviewBy(many, many.records, 'general', 'g1', [], { risk: 'high', risk_reason: 'it reaches the commit path after all' })
  const later = reviewBy(many, many.records, 'general', 'g2', [], { risk: 'low' })
  assert.match(later, /risk now: high/)
  next = nextOf(many)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)

  // Re-rated low, a spec's own Risk: high. under it: the spec holds it there.
  const spec = world('rerate-spec', { at: 'gated', story: { done_when: '`scripts/dev test tests/tests/a.rs && scripts/dev check`. Risk: high.', spec_risk: 'high' } })
  reviewBy(spec, spec.records, 'general', 'g1')
  next = nextOf(spec)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)

  // Declared high above every path its diff triggers, and re-rated medium (ST76's case: declared high so the security
  // reviewer would read the harness's link): the declared risk is a floor, and the security reviewer is still due.
  const down = world('rerate-down', { at: 'gated', story: declaring(HELD) })
  const held = reviewBy(down, down.records, 'general', 'g1', [], { risk: 'medium', risk_reason: 'it adds a link and nothing else' })
  assert.match(held, /risk now: high, held at its floor \([^)]*the declared high\)/)
  next = nextOf(down)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)

  // Re-rated low, its floor high: the diff's paths hold it there.
  const floor = world('rerate-floor', { at: 'tested' })
  builtToGate(floor, { 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n' })
  reviewBy(floor, floor.records, 'general', 'g1')
  next = nextOf(floor)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)
})

test('the general reviewer is asked for its re-rating flat beside its findings, and it is recorded so', () => {
  const w = world('rerate-flat', { at: 'gated' })
  const flat = reviewBy(w, w.records, 'general', 'g1', [], { risk: 'medium' })
  const said = briefText(w.records, 'general')
  assert.match(said, /^\{"findings": \[.*\], "size": "XS\|S\|M\|past M", "size_reason": [^\n]*"risk": "low\|medium\|high", "risk_reason": [^\n]*\}$/m, 'the re-rating flat beside the findings')
  assert.doesNotMatch(said, /"rerating"/, 'not nested')
  assert.match(flat, /re-rated: size S \(one function in one crate, as predicted\); risk medium/)
})
