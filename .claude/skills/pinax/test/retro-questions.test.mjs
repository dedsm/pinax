// The build loop's offline tests of the questions every retro answers beside the test suites' speed: what costs most for
// what it buys, in dollars and in minutes, what in the product costs more to keep than to replace or drop, and which file
// past its limit is split.
// `scripts/dev test .claude/skills/pinax/test/retro-questions.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { test } from 'node:test'
import { ANSWERS, assessed, atBase, proposalsOf, proposer, series, tallied, world } from './harness.mjs'
import { LOOP_LONG } from './harness-long.mjs'

const SPEED = { none: 'no suite grew: 1200 CPU s against 1190' }
const FILE = ['.claude/skills/pinax/loop/gate.mjs']

test('AC150p: a retro whose block leaves one of the three questions unanswered is not recorded, and each takes a proposal or the figures that say why none', () => {
  const w = world('ac150p-answers')
  const refused = (id, answers, why, proposals = [assessed('a script', FILE)]) => {
    const done = w.loop('retro', 'record', proposer(w, id, proposals, SPEED, answers))
    assert.equal(done.status, 1, `${id}: ${done.out}${done.err}`)
    assert.match(done.out + done.err, why, id)
    assert.equal(proposalsOf(w), null, `${id}: nothing recorded`)
  }
  for (const key of Object.keys(ANSWERS)) {
    const { [key]: _, ...rest } = ANSWERS
    refused(`no-${key}`, rest, new RegExp(`"${key}"`))
  }
  refused('no-figure', { ...ANSWERS, product: { none: 'nothing costs too much' } }, /figures/)
  refused('no-title', { ...ANSWERS, dollars: { proposal: 'no such title' } }, /no such title/)
  const named = w.loop('retro', 'record', proposer(w, 'named', [assessed('drop the reviewer', FILE), assessed('drop the wrapper', FILE)], SPEED, { ...ANSWERS, dollars: { proposal: 'drop the reviewer' }, product: { proposal: 'drop the wrapper' } }), '--json')
  assert.equal(named.status, 0, named.out + named.err)
  const said = JSON.parse(named.out)
  assert.deepEqual([said.dollars, said.minutes, said.product], [{ proposal: 'P1' }, ANSWERS.minutes, { proposal: 'P2' }])
})

test("AC150p: the retro's brief asks the three questions with what they rest on, and says anything may be proposed for removal", () => {
  const w = world('ac150p-brief')
  const choice = (words) => ({ 'docs/design/decisions/d-011-a-choice.md': `# D-011: A choice\n\n${words}\n` })
  atBase(w, { ...choice('First.'), 'crates/pinax-kernel/src/git.rs': '// D-042\npub fn git() {}\n', 'crates/pinax-kernel/src/plain.rs': 'pub fn plain() {}\n', 'docs/design/decisions/d-012-kept.md': '# D-012: Kept\n' })
  for (const words of ['Second.', 'Third.']) atBase(w, choice(words), `docs(architecture): ${words}`)
  // M medium's settled baseline is 32.8 min and $10.39: builds of twice that cross health's threshold on both.
  series(w, '20', 6, null, { minutes: 66, dollars: 21, risk: 'medium' })
  const brief = w.loop('retro', 'brief', '--json')
  assert.equal(brief.status, 0, brief.err)
  const text = fs.readFileSync(JSON.parse(brief.out).path, 'utf8')
  for (const key of Object.keys(ANSWERS)) assert.ok(text.includes(`"${key}"`), `asks for ${key}`)
  const flat = text.replace(/\s+/g, ' ')
  assert.match(flat, /costs most for what it buys/)
  assert.match(flat, /costs more to keep than to replace or drop/)
  assert.match(flat, /any rule, reviewer, check, dependency or feature may be proposed for removal/i)
  assert.match(flat, /ending a thing is weighed before trimming it/i)
  // A rise past the threshold is accounted for, by its window and figures.
  assert.match(text, /^- M medium minutes: 66 against 32\.8/m)
  assert.match(text, /^- M medium dollars: /m)
  // The product's part starts from the code that works round an outside program and the decisions amended again and again.
  assert.match(text, /crates\/pinax-kernel\/src\/git\.rs/)
  assert.doesNotMatch(text, /src\/plain\.rs/, 'code that cites no such decision')
  assert.match(text, /d-011-a-choice\.md[^\n]*\b2\b/)
  assert.doesNotMatch(text, /d-012-kept/, 'a decision never amended')
})

const LONG = 'crates/pinax-kernel/src/long.rs'
const LONGER = 'crates/pinax-kernel/src/longer.rs'
const lines = (n) => 'x\n'.repeat(n)
// What is said of the loop's own long files, which every world holds, beside those of the test.
const saying = (...said) => ({ ...ANSWERS, long_files: [...(ANSWERS.long_files || []), ...said] })
const recorded = (w, id, proposals, answers) => {
  const done = w.loop('retro', 'record', proposer(w, id, proposals, SPEED, answers), '--json')
  assert.equal(done.status, 0, done.out + done.err)
  return JSON.parse(done.out)
}
const briefed = (w) => {
  const brief = w.loop('retro', 'brief', '--json')
  assert.equal(brief.status, 0, brief.err)
  return fs.readFileSync(JSON.parse(brief.out).path, 'utf8')
}

test('AC214h: a retro is asked about each long file, and an answer that leaves one out, or says neither how it is split nor why it stands, is not recorded', () => {
  const w = world('ac214h-answers')
  atBase(w, { [LONG]: lines(1200), [LONGER]: lines(1300) })
  const text = briefed(w)
  assert.ok(text.includes('"long_files"'), 'the answer it asks for')
  for (const [file, n] of [[LONG, 1200], [LONGER, 1300], ...LOOP_LONG.map((f) => [f.path, f.lines])]) assert.ok(text.split('\n').some((l) => l.includes(file) && l.includes(`${n} lines`)), `${file} asked about: ${text}`)
  const split = assessed('split the long one', [LONG, 'crates/pinax-kernel/src/lib.rs'])
  const other = assessed('a script', FILE)
  const refused = (id, said, why) => {
    const done = w.loop('retro', 'record', proposer(w, id, [split, other], SPEED, saying(...said)))
    assert.equal(done.status, 1, `${id}: ${done.out}${done.err}`)
    for (const part of [/long_files/, why]) assert.match(done.out + done.err, part, id)
    assert.equal(proposalsOf(w), null, `${id}: nothing recorded`)
  }
  const whole = { path: LONGER, whole: 'one table of the units, read as one' }
  refused('one-left-out', [whole], /src\/long\.rs/)
  refused('no-reason', [whole, { path: LONG, whole: ' ' }], /src\/long\.rs/)
  refused('no-answer', [whole, { path: LONG }], /src\/long\.rs/)
  refused('no-title', [whole, { path: LONG, proposal: 'no such title' }], /src\/long\.rs[^]*no such title/)
  refused('another-file', [whole, { path: LONG, proposal: 'a script' }], /src\/long\.rs/)
  const entry = recorded(w, 'each', [split, other], saying(whole, { path: LONG, proposal: 'split the long one' }))
  const of = (file) => entry.long_files.find((f) => f.path === file)
  assert.deepEqual(of(LONG), { path: LONG, lines: 1200, proposal: 'P1' })
  assert.deepEqual(of(LONGER), { path: LONGER, lines: 1300, whole: whole.whole })
  // One whose split is proposed is asked about until it is split: the next retro may name the proposal that waits.
  assert.deepEqual(tallied(w).out.long_files.asked.map((f) => f.path), [LONG])
  assert.match(briefed(w), /src\/long\.rs/)
  const next = recorded(w, 'next', [], { ...ANSWERS, long_files: [{ path: LONG, proposal: 'P1' }] })
  assert.deepEqual(next.long_files, [{ path: LONG, lines: 1200, proposal: 'P1' }])
  // One that is about another file, dropped, or accepted, and so built or on its way to be, waits for nobody's decision.
  const splitsNothing = (id, proposal, why) => {
    const done = w.loop('retro', 'record', proposer(w, id, [], SPEED, { ...ANSWERS, long_files: [{ path: LONG, proposal }] }))
    assert.equal(done.status, 1, why)
    assert.ok(done.out.includes(LONG), done.out)
  }
  const decided = (...how) => assert.equal(w.loop('retro', 'decide', 'P1', ...how).status, 0)
  splitsNothing('elsewhere', 'P2', 'a proposal about another file')
  decided('--drop', 'not now')
  splitsNothing('dropped', 'P1', 'a dropped proposal')
  decided('--accept', 'ST07')
  splitsNothing('accepted', 'P1', 'an accepted proposal, whose story may have landed')
})

test('AC214h: a file said to stand whole is listed apart with why, and asked about again only once it has grown by a quarter', () => {
  const w = world('ac214h-whole')
  atBase(w, { [LONG]: lines(1200) })
  const why = 'one table of the units, read as one'
  recorded(w, 'first', [], saying({ path: LONG, whole: why }))
  const seen = () => {
    const { out, text } = tallied(w)
    assert.ok(out.long_files, 'the tally lists the long files')
    const line = text.split('\n').find((l) => l.includes(LONG)) || ''
    return { asked: out.long_files.asked.some((f) => f.path === LONG), standing: out.long_files.standing.find((f) => f.path === LONG), line, text: briefed(w) }
  }
  for (const n of [1200, 1499]) {
    if (n !== 1200) atBase(w, { [LONG]: lines(n) })
    const now = seen()
    assert.equal(now.asked, false, `at ${n} lines it still stands`)
    assert.equal(now.standing.lines, n)
    assert.equal(now.standing.whole, why)
    assert.ok(now.line.includes(why) && now.line.includes(`${n} lines`) && now.line.includes('stands whole'), now.line)
    assert.doesNotMatch(now.text, /src\/long\.rs/, 'the retro is not asked about it')
  }
  atBase(w, { [LONG]: lines(1500) })
  const grown = seen()
  assert.equal(grown.asked, true, 'grown by a quarter of its 1200 lines')
  assert.equal(grown.standing, undefined)
  assert.match(grown.text, /src\/long\.rs/)
  // Judged again, it stands from the length it has now.
  recorded(w, 'second', [], { ...ANSWERS, long_files: [{ path: LONG, whole: 'still one table' }] })
  atBase(w, { [LONG]: lines(1800) })
  assert.equal(seen().standing.whole, 'still one table')
  // What an earlier retro said of a file holds through one that was not asked about it.
  assert.deepEqual(tallied(w).out.long_files.standing.map((f) => f.path).sort(), [LONG, ...LOOP_LONG.map((f) => f.path)].sort())
})

test('AC214h: a retro with no file to judge is not asked', () => {
  const w = world('ac214h-none')
  if (LOOP_LONG.length) recorded(w, 'first', [], ANSWERS)
  assert.doesNotMatch(briefed(w), /long_files/)
  const { long_files: _, ...rest } = ANSWERS
  const entry = recorded(w, 'second', [], rest)
  assert.equal(entry.long_files, undefined)
  assert.doesNotMatch(briefed(w), /long_files/, 'nor at the retro after one that was not asked')
})
