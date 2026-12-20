// The build loop's offline tests of retro: `scripts/dev test .claude/skills/pinax/test/retro.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { test } from 'node:test'
import { world, LOOP_FILE, proposer, assessed, proposalsOf } from './harness.mjs'

const GUARANTEES = ['red', 'the gate', 'review', 'ready and push', 'ci', 'the done check', 'the risk floor', 'the judge']

const factsOf = (w, ...paths) => {
  const done = w.loop('retro', 'facts', ...paths, '--json')
  assert.equal(done.status, 0, done.out + done.err)
  return Object.fromEntries(JSON.parse(done.out).facts.map((f) => [f.path, f]))
}

test('retro facts says whether each path is in the loop and which guarantees it enforces', () => {
  const w = world('retro-facts')
  const found = factsOf(
    w,
    LOOP_FILE('red.mjs'),
    LOOP_FILE('gate.mjs'),
    LOOP_FILE('review.mjs'),
    LOOP_FILE('brief.mjs'),
    LOOP_FILE('lib.mjs'),
    LOOP_FILE('loop.mjs'),
    LOOP_FILE('tally.mjs'),
    '.claude/agents/pinax-reader.md',
    '.claude/skills/pinax/README.md',
    'crates/pinax-kernel/src/lib.rs',
    'scripts/dev',
    'docs/design/decisions/d-099-a-thing.md',
  )
  const has = (file, ...gs) => {
    assert.equal(found[file].loop, true, `${file} is in the loop`)
    for (const g of gs) assert.ok(found[file].guarantees.includes(g), `${file} enforces ${g}: ${found[file].guarantees}`)
  }
  has(LOOP_FILE('red.mjs'), 'red')
  has(LOOP_FILE('gate.mjs'), 'the gate', 'ready and push', 'ci', 'the done check')
  has(LOOP_FILE('review.mjs'), 'review')
  has(LOOP_FILE('brief.mjs'), 'review', 'the done check', 'the risk floor')
  has(LOOP_FILE('lib.mjs'), 'red', 'the risk floor')
  has(LOOP_FILE('loop.mjs'), 'red', 'the gate', 'review', 'ready and push', 'ci')
  has(LOOP_FILE('tally.mjs'), 'the judge')
  has('.claude/agents/pinax-reader.md', 'review')
  assert.deepEqual(found['.claude/skills/pinax/README.md'], { path: '.claude/skills/pinax/README.md', loop: true, guarantees: [] })
  assert.deepEqual(found['crates/pinax-kernel/src/lib.rs'], { path: 'crates/pinax-kernel/src/lib.rs', loop: false, guarantees: [] })
  // The loop's files are its config's loop paths, one list (EP16's AC111): its dev script too, and no decision record
  // its tests do not read (ST80).
  assert.equal(found['scripts/dev'].loop, true, 'scripts/dev is one of the loop paths')
  assert.equal(found['docs/design/decisions/d-099-a-thing.md'].loop, false, 'a decision record no loop test reads is no loop path')
  assert.equal(w.loop('retro', 'facts').status, 2, 'facts of no path is refused')
})

test("the proposer's brief gives it the loop's files and the guarantees each enforces before it proposes", () => {
  const w = world('retro-brief')
  const done = w.loop('retro', 'brief', '--json')
  assert.equal(done.status, 0, done.out + done.err)
  const out = JSON.parse(done.out)
  assert.ok(fs.existsSync(out.path), `the brief written: ${out.path}`)
  assert.ok(fs.existsSync(out.tally), `the tally written beside it: ${out.tally}`)
  const text = fs.readFileSync(out.path, 'utf8')
  assert.ok(text.includes(out.tally), 'the brief names the tally its proposer reads')
  for (const g of GUARANTEES) assert.ok(text.includes(g), `the brief names the guarantee ${g}`)
  assert.ok(text.includes(LOOP_FILE('red.mjs')) && text.includes(LOOP_FILE('gate.mjs')), "the brief gives the loop's files")
  assert.ok(text.includes('retro facts'), 'the brief says how to ask for any other path')
  assert.ok(text.includes('David'), 'the brief says every proposal waits for David')
  const red = out.facts.find((f) => f.path === LOOP_FILE('red.mjs'))
  assert.ok(red && red.guarantees.includes('red'), `the brief's facts: ${JSON.stringify(out.facts)}`)
  assert.ok(out.facts.every((f) => f.loop), 'the brief lists the files of the loop')
})

test("each recorded proposal keeps the script's facts for its files, its expectations and its advice, and waits for David", () => {
  const w = world('retro-record')
  const gateFile = LOOP_FILE('gate.mjs')
  const claims = assessed("Narrow the gate's output", [gateFile], { facts: [{ path: gateFile, loop: false, guarantees: [] }] })
  const other = assessed('Widen the fact sheet', ['crates/pinax-kernel/src/lib.rs'], { advice: { route: 'design', why: 'the brief decides what the builder reads' } })
  const done = w.loop('retro', 'record', proposer(w, 'p1', [claims, other]))
  assert.equal(done.status, 0, done.out + done.err)
  assert.match(done.out, /David/)
  const [gate, kernel] = proposalsOf(w)
  assert.deepEqual(gate.files, [gateFile])
  assert.equal(gate.facts.length, 1)
  assert.equal(gate.facts[0].loop, true, "the script's facts, never the proposer's word")
  assert.ok(gate.facts[0].guarantees.includes('the gate'), `the script's facts: ${JSON.stringify(gate.facts)}`)
  assert.deepEqual(kernel.facts, [{ path: 'crates/pinax-kernel/src/lib.rs', loop: false, guarantees: [] }])
  assert.deepEqual(gate.expectations, claims.expectations)
  assert.deepEqual(gate.advice, claims.advice)
  assert.deepEqual(kernel.advice, { route: 'design', why: 'the brief decides what the builder reads' })
  assert.ok([gate, kernel].every((p) => p.state === 'open'), 'an obvious proposal waits for David as a design one does')
})

test('a block in which a proposal lacks its files, expectations or advice is refused, and none of it is recorded', () => {
  const w = world('retro-refused')
  const good = assessed('Widen the fact sheet', [LOOP_FILE('tally.mjs')])
  const without = (key) => Object.fromEntries(Object.entries(good).filter(([k]) => k !== key))
  const bad = [
    without('files'),
    { ...good, files: [] },
    without('expectations'),
    without('advice'),
    { ...good, advice: { route: 'maybe', why: 'unsure' } },
    { ...good, advice: { route: 'design', why: ' ' } },
    { ...good, expectations: [{ size: 'M', measure: 'dollars' }] },
    { ...good, expectations: [{ size: 'M', measure: 'vibes', change: 1 }] },
    { ...good, expectations: [{ size: 'XL', measure: 'dollars', change: 1 }] },
    { ...good, expectations: [{ size: 'M', measure: '__proto__', change: 1 }] },
    { ...good, expectations: [{ size: 'constructor', measure: 'dollars', change: 1 }] },
  ]
  bad.forEach((proposal, i) => {
    const done = w.loop('retro', 'record', proposer(w, `bad${i}`, [good, proposal]))
    assert.equal(done.status, 1, `case ${i} was recorded: ${done.out}${done.err}`)
    assert.equal(proposalsOf(w), null, `case ${i} wrote the list`)
  })
})
