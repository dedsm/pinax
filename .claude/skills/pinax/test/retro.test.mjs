// The build loop's offline tests of retro: `scripts/dev test .claude/skills/pinax/test/retro.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world, CHECKOUT, LOOP_FILE, retroBrief, retroBy, assessed, proposalsOf } from './harness.mjs'

const GUARANTEES = ['red', 'the gate', 'review', 'ready and push', 'ci', 'the done check', 'the risk floor']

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
    LOOP_FILE('push.mjs'),
    LOOP_FILE('ci.mjs'),
    LOOP_FILE('review-state.mjs'),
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
  has(LOOP_FILE('gate.mjs'), 'the gate', 'the done check')
  has(LOOP_FILE('push.mjs'), 'ready and push')
  has(LOOP_FILE('ci.mjs'), 'ci')
  has(LOOP_FILE('review.mjs'), 'review')
  has(LOOP_FILE('review-state.mjs'), 'review')
  has(LOOP_FILE('brief.mjs'), 'the done check', 'the risk floor')
  has(LOOP_FILE('lib.mjs'), 'red', 'the risk floor')
  has(LOOP_FILE('loop.mjs'), 'red', 'the gate', 'review', 'ready and push', 'ci')
  has(LOOP_FILE('tally.mjs'))
  has('.claude/agents/pinax-reader.md', 'review')
  assert.deepEqual(found['.claude/skills/pinax/README.md'], { path: '.claude/skills/pinax/README.md', loop: true, guarantees: [] })
  assert.deepEqual(found['crates/pinax-kernel/src/lib.rs'], { path: 'crates/pinax-kernel/src/lib.rs', loop: false, guarantees: [] })
  // The loop's files are its config's loop paths, one list (EP16's AC111): its dev script too, and no decision record
  // its tests do not read (ST80).
  assert.equal(found['scripts/dev'].loop, true, 'scripts/dev is one of the loop paths')
  assert.equal(found['docs/design/decisions/d-099-a-thing.md'].loop, false, 'a decision record no loop test reads is no loop path')
  assert.equal(w.loop('retro', 'facts').status, 2, 'facts of no path is refused')
})

test("AC219c: a change to one step is told to touch that step's guarantee alone, and each guarantee names files the loop holds", () => {
  const w = world('ac219c')
  const steps = {
    'gate.mjs': ['the gate', 'the done check'],
    'epic-problems.mjs': ['the gate', 'land'],
    'test-reports.mjs': ['the gate', 'ready and push', 'ci', 'the done check'],
    'push.mjs': ['ready and push'],
    'ci.mjs': ['ci'],
    'land.mjs': ['land'],
    'pull-request.mjs': ['ready and push', 'ci', 'land'],
    'brief.mjs': ['the done check', 'the risk floor'],
    'review-state.mjs': ['the gate', 'review', 'ready and push', 'ci', 'land', 'the done check'],
    'review-brief.mjs': ['review'],
  }
  const found = factsOf(w, ...Object.keys(steps).map(LOOP_FILE))
  for (const [file, guarantees] of Object.entries(steps)) assert.deepEqual(found[LOOP_FILE(file)].guarantees, guarantees, file)
  const { guarantees } = JSON.parse(fs.readFileSync(path.join(CHECKOUT, LOOP_FILE('config.json')), 'utf8')).retro
  for (const [name, files] of Object.entries(guarantees)) for (const file of files) assert.ok(fs.existsSync(path.join(CHECKOUT, file)), `${name} names ${file}`)
})

test("the proposer's brief gives it the loop's files and the guarantees each enforces before it proposes", () => {
  const w = world('retro-brief')
  const { text, tally } = retroBrief(w)
  assert.ok(text.includes('tmp/loop/retro/tally.json'), 'the brief names the tally its proposer reads, written beside it')
  assert.equal(tally.landed, 0)
  for (const g of GUARANTEES) assert.ok(text.includes(g), `the brief names the guarantee ${g}`)
  assert.ok(text.includes(LOOP_FILE('red.mjs')) && text.includes(LOOP_FILE('gate.mjs')), "the brief gives the loop's files")
  assert.ok(text.includes('retro facts'), 'the brief says how to ask for any other path')
  const red = text.split('\n').find((l) => l.startsWith('- red: '))
  assert.ok(red.includes(LOOP_FILE('red.mjs')) && !red.includes(LOOP_FILE('gate.mjs')), `the files that enforce red: ${red}`)
})

// Who decides a proposal, as what the retro prints says it: the driver takes one that only mends a plain fault, the owner
// any other, and neither has it built.
const whoDecides = (text) => {
  assert.match(text, /only mends a plain fault[^.;:]*\bdriver\b[^.;:]*\baccept\b[^.;:]*\bwrite (it )?as a story\b/i, text)
  assert.match(text, /\bany other\b[^.;:]*\bowner\b/i, text)
  assert.match(text, /\b(none|nothing)\b[^.;:]*\bbuilt\b[^.;:]*\bbefore a person says so\b/i, text)
  assert.doesNotMatch(text, /(each|every) proposal waits|decides every proposal|wait for (David|the owner)[^.;]*whatever/i, text)
}
test('AC235i: the brief of a retro and its record say that the driver takes a proposal that only mends a plain fault, that any other is a person\'s, and that none is built before a person says so', () => {
  const w = world('ac235i')
  whoDecides(retroBrief(w).text)
  const done = retroBy(w, [assessed("Narrow the gate's output", [LOOP_FILE('gate.mjs')])])
  assert.equal(done.status, 0, done.out + done.err)
  whoDecides(done.err)
})

test("each recorded proposal keeps the script's facts for its files, its expectations and its advice, and is open", () => {
  const w = world('retro-record')
  const gateFile = LOOP_FILE('gate.mjs')
  const claims = assessed("Narrow the gate's output", [gateFile], { facts: [{ path: gateFile, loop: false, guarantees: [] }] })
  const other = assessed('Widen the fact sheet', ['crates/pinax-kernel/src/lib.rs'], { advice: { route: 'design', why: 'the brief decides what the builder reads' } })
  const done = retroBy(w, [claims, other])
  assert.equal(done.status, 0, done.out + done.err)
  const [gate, kernel] = proposalsOf(w)
  assert.deepEqual(gate.files, [gateFile])
  assert.equal(gate.facts.length, 1)
  assert.equal(gate.facts[0].loop, true, "the script's facts, never the proposer's word")
  assert.ok(gate.facts[0].guarantees.includes('the gate'), `the script's facts: ${JSON.stringify(gate.facts)}`)
  assert.deepEqual(kernel.facts, [{ path: 'crates/pinax-kernel/src/lib.rs', loop: false, guarantees: [] }])
  assert.deepEqual(gate.expectations, claims.expectations)
  assert.deepEqual(gate.advice, claims.advice)
  assert.deepEqual(kernel.advice, { route: 'design', why: 'the brief decides what the builder reads' })
  assert.ok([gate, kernel].every((p) => p.state === 'open'), 'an obvious proposal is open as a design one is')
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
  bad.push('a thing')
  bad.forEach((proposal, i) => {
    const done = retroBy(w, [good, proposal])
    assert.equal(done.status, 1, `case ${i} was recorded: ${done.out}${done.err}`)
    assert.equal(proposalsOf(w), null, `case ${i} wrote the list`)
  })
})
