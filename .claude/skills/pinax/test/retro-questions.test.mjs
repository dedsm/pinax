// The build loop's offline tests of the questions every retro answers beside the test suites' speed: what costs most for
// what it buys, in dollars and in minutes, what in the product costs more to keep than to replace or drop, and which file
// past its limit is split.
// `scripts/dev test .claude/skills/pinax/test/retro-questions.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { test } from 'node:test'
import { ANSWERS, EPIC, assessed, atBase, proposalsOf, retroBrief, retroBy, series, tallied, world } from './harness.mjs'
import { LOOP_LONG } from './harness-long.mjs'

const SPEED = { none: 'no suite grew: 1200 CPU s against 1190' }
const FILE = ['.claude/skills/pinax/loop/gate.mjs']

test('AC150p: a retro whose block leaves one of the three questions unanswered is not recorded, and each takes a proposal or the figures that say why none', () => {
  const w = world('ac150p-answers')
  const refused = (id, answers, why, proposals = [assessed('a script', FILE)]) => {
    const done = retroBy(w, proposals, SPEED, answers)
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
  const named = retroBy(w, [assessed('drop the reviewer', FILE), assessed('drop the wrapper', FILE)], SPEED, { ...ANSWERS, dollars: { proposal: 'drop the reviewer' }, product: { proposal: 'drop the wrapper' } })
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
  series(w, '20', 6, { minutes: 66, dollars: 21, risk: 'medium' })
  const { text } = retroBrief(w)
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
const recorded = (w, proposals, answers) => {
  const done = retroBy(w, proposals, SPEED, answers)
  assert.equal(done.status, 0, done.out + done.err)
  return JSON.parse(done.out)
}
const briefed = (w) => retroBrief(w).text
// The base's epic with ST07, the story that splits a file: to be built, or landed.
const epicWith07 = (status) => ({ 'docs/design/epics/ep01-a.md': `${EPIC}\n### ST07: The split\n\nIt splits the file.\n\n- **Status**: ${status}\n` })
const landed = (w) => atBase(w, epicWith07('done'), 'refactor(kernel): the split')

test('AC214h: a retro is asked about each long file, and an answer that leaves one out, or says neither how it is split nor why it stands, is not recorded', () => {
  const w = world('ac214h-answers')
  atBase(w, { [LONG]: lines(1200), [LONGER]: lines(1300) })
  const text = briefed(w)
  assert.ok(text.includes('"long_files"'), 'the answer it asks for')
  for (const [file, n] of [[LONG, 1200], [LONGER, 1300], ...LOOP_LONG.map((f) => [f.path, f.lines])]) assert.ok(text.split('\n').some((l) => l.includes(file) && l.includes(`${n} lines`)), `${file} asked about: ${text}`)
  const split = assessed('split the long one', [LONG, 'crates/pinax-kernel/src/lib.rs'])
  const other = assessed('a script', FILE)
  const refused = (id, said, why) => {
    const done = retroBy(w, [split, other], SPEED, saying(...said))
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
  const entry = recorded(w, [split, other], saying(whole, { path: LONG, proposal: 'split the long one' }))
  const of = (file) => entry.long_files.find((f) => f.path === file)
  assert.deepEqual(of(LONG), { path: LONG, lines: 1200, proposal: 'P1' })
  assert.deepEqual(of(LONGER), { path: LONGER, lines: 1300, whole: whole.whole })
  // One whose split is proposed is asked about until it is split: the next retro may name the proposal that waits.
  assert.deepEqual(tallied(w).out.long_files.asked.map((f) => f.path), [LONG])
  assert.match(briefed(w), /src\/long\.rs/)
  const next = recorded(w, [], { ...ANSWERS, long_files: [{ path: LONG, proposal: 'P1' }] })
  assert.deepEqual(next.long_files, [{ path: LONG, lines: 1200, proposal: 'P1' }])
  // One that is about another file, dropped, or accepted, and so built or on its way to be, waits for nobody's decision.
  const splitsNothing = (proposal, why) => {
    const done = retroBy(w, [], SPEED, { ...ANSWERS, long_files: [{ path: LONG, proposal }] })
    assert.equal(done.status, 1, why)
    assert.ok(done.err.includes(LONG), done.err)
  }
  const decided = (...how) => assert.equal(w.loop('retro', 'decide', 'P1', ...how).status, 0)
  splitsNothing('P2', 'a proposal about another file')
  decided('--drop', 'not now')
  splitsNothing('P1', 'a dropped proposal')
  decided('--accept', 'ST07')
  landed(w)
  splitsNothing('P1', 'an accepted proposal whose story has landed')
  decided('--accept', 'loop-2026-12-20')
  splitsNothing('P1', 'one accepted into what no epic holds, built long ago')
})

test('AC217g: a long file with an accepted split is answered with its id, waits unasked for its story, and is asked about again once that has landed or the proposal is dropped', () => {
  const w = world('ac217g')
  atBase(w, { [LONG]: lines(1200), ...epicWith07('open') })
  recorded(w, [assessed('split the long one', [LONG])], saying({ path: LONG, whole: 'one table, read as one' }))
  const decided = (...how) => assert.equal(w.loop('retro', 'decide', 'P1', ...how).status, 0)
  decided('--accept', 'ST07')
  // Grown by a quarter, it is asked about: its split is accepted, and no retro has said so of it yet.
  atBase(w, { [LONG]: lines(1500) })
  assert.match(briefed(w).replace(/\s+/g, ' '), /split is accepted[^.]*its id/)
  const entry = recorded(w, [], saying({ path: LONG, proposal: 'P1' }))
  assert.deepEqual(entry.long_files.find((f) => f.path === LONG), { path: LONG, lines: 1500, proposal: 'P1' })

  // However long it grows meanwhile.
  atBase(w, { [LONG]: lines(2500) })
  const { out, text } = tallied(w)
  assert.deepEqual([out.long_files.asked, out.long_files.standing].map((l) => l.some((f) => f.path === LONG)), [false, false])
  const [waits] = out.long_files.waiting
  assert.deepEqual([waits.path, waits.lines, waits.proposal, waits.story], [LONG, 2500, 'P1', 'ST07'])
  const line = text.split('\n').find((l) => l.includes(LONG))
  for (const word of ['2500 lines', 'waits for ST07', 'P1']) assert.ok(line.includes(word), line)
  assert.doesNotMatch(briefed(w), /src\/long\.rs/, 'the retro is not asked about it')
  recorded(w, [], ANSWERS)

  const isAsked = (why) => {
    const { long_files: said } = tallied(w).out
    assert.deepEqual([said.asked.some((f) => f.path === LONG), said.waiting], [true, []], why)
    assert.match(briefed(w), /src\/long\.rs/, why)
  }
  decided('--drop', 'not now')
  isAsked('its split is dropped')
  decided('--accept', 'ST07')
  assert.equal(tallied(w).out.long_files.waiting.length, 1)
  decided('--accept', 'loop-2026-12-20')
  isAsked('no epic holds the story')
  decided('--accept', 'ST07')
  landed(w)
  isAsked('its story landed and it is still past its limit')
})
test('AC214h: a file said to stand whole is listed apart with why, and asked about again only once it has grown by a quarter', () => {
  const w = world('ac214h-whole')
  atBase(w, { [LONG]: lines(1200) })
  const why = 'one table of the units, read as one'
  recorded(w, [], saying({ path: LONG, whole: why }))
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
  recorded(w, [], { ...ANSWERS, long_files: [{ path: LONG, whole: 'still one table' }] })
  atBase(w, { [LONG]: lines(1800) })
  assert.equal(seen().standing.whole, 'still one table')
  // What an earlier retro said of a file holds through one that was not asked about it.
  assert.deepEqual(tallied(w).out.long_files.standing.map((f) => f.path).sort(), [LONG, ...LOOP_LONG.map((f) => f.path)].sort())
})

test('AC214h: a retro with no file to judge is not asked', () => {
  const w = world('ac214h-none')
  if (LOOP_LONG.length) recorded(w, [], ANSWERS)
  assert.doesNotMatch(briefed(w), /long_files/)
  const { long_files: _, ...rest } = ANSWERS
  const entry = recorded(w, [], rest)
  assert.equal(entry.long_files, undefined)
  assert.doesNotMatch(briefed(w), /long_files/, 'nor at the retro after one that was not asked')
})
