// The build loop's offline tests of a build's one round of reviews and its closing read, which reads the fixes and the
// builder's trail together, and of what calls a reviewer after it: `scripts/dev test
// .claude/skills/pinax/test/closing.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world, briefOf, briefText, builtToGate, reviewBy, reviewsBy, nextOf, request, toolResult, usage } from './harness.mjs'
import { gateNext, nextIn, stepNext } from './harness-next.mjs'
import { claudeCalls } from './harness-claude.mjs'

const RECORD = 'docs/design/decisions/d-009-a-choice.md'
const LIB = 'crates/pinax-new/src/lib.rs'
const code = (n) => ({ [LIB]: `pub fn new() -> u8 {\n    ${n}\n}\n` })
const finding = (severity, title, where = `${LIB}:1`) => ({ severity, title, where, why: 'y' })
const answered = (w, sha, ...ids) => {
  for (const id of ids) {
    const done = w.loop('review', 'answer', id, '--fixed', sha)
    assert.equal(done.status, 0, done.out + done.err)
  }
}
// Which commits' lines a brief gives: the values the code took in them.
const given = (text) => [...text.matchAll(/^\+ {4}(\d+)$/gm)].map((m) => Number(m[1]))
const ran = (w) => claudeCalls(w.fake).map((c) => c.kind)
// What is left once no reviewer is due: the whole suites, then the push.
const settled = (next, why) => assert.ok(['gate', 'push'].includes(next.step) && !next.kinds, `${why}: ${next.step}: ${next.why}`)

test('AC150k: each reviewer reads the change once, in one round, then one closing reviewer reads the fixes and the trail together', () => {
  const w = world('ac150k-round', { at: 'tested' })
  const due = nextIn(builtToGate(w, { ...code(1), [RECORD]: '# D-009: A choice\n' }))
  assert.deepEqual([...due.kinds].sort(), ['architecture', 'docs', 'general'], 'every reviewer the change calls, in one round')
  const found = reviewsBy(w, { general: [finding('high', 'a crash'), finding('low', 'a nit')], docs: [], architecture: [finding('medium', 'a word', `${RECORD}:1`)] })
  assert.equal(nextIn(found).step, 'fix', 'their findings are answered first')
  answered(w, w.commit(code(2), 'fix(new): the crash'), 'R1')
  answered(w, w.commit(code(3), 'fix(new): the nit'), 'R2')
  answered(w, w.commit({ [RECORD]: '# D-009: A choice, reworded\n' }, 'docs(new): the word'), 'R3')
  const at = (s) => new Date(Date.now() + s * 1000).toISOString()
  w.transcript([request('m1', at(1), usage(1, 1, 1), [{ type: 'text', text: 'Every test passes now.' }])])
  assert.deepEqual(gateNext(w).kinds, ['closing'], 'one reviewer, in place of three')
  const early = w.loop('ready')
  assert.equal(early.status, 1, 'not ready before it')
  const said = reviewBy(w, w.records, 'closing', 'c1')
  const text = briefText(w.records, 'closing')
  assert.deepEqual(given(text), [3], 'the fixes, the round read before them')
  assert.match(text, /^-    1$/m)
  assert.doesNotMatch(text, /^diff --git a\/tests\/tests\/a\.rs/m, 'nothing the round read')
  assert.match(text, /^- said: Every test passes now\.$/m, "the builder's trail")
  assert.match(text, /R1 \(high\) a crash[^\n]*fixed in/, 'each finding with its answer')
  assert.match(text, /rules 1 to 5/, "a fix of a decision record: the architecture's question is its own")
  settled(nextIn(said), 'nothing found')
  assert.deepEqual(ran(w).sort(), ['architecture', 'closing', 'docs', 'general'], 'each once')
})

test('AC150k: the closing read asks the architecture nothing where no fix touches what its reviewer guards', () => {
  const w = world('ac150k-no-architecture', { at: 'tested' })
  builtToGate(w, { ...code(1), [RECORD]: '# D-009: A choice\n' })
  reviewsBy(w, { general: [finding('low', 'a nit')], docs: [], architecture: [] })
  answered(w, w.commit(code(2), 'fix(new): the nit'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  assert.equal(w.loop('review', 'brief', 'closing').status, 0)
  assert.doesNotMatch(briefText(w.records, 'closing'), /rules 1 to 5/)
})

test('AC150k: a fix that touches what a reviewer the round had none of would read starts no second round: the closing read asks it', () => {
  // The fixes reach the commit gate (high risk), the docs and a decision record, none of which the round's change held.
  const w = world('ac150k-reached', { at: 'gated' })
  reviewsBy(w, { general: [finding('medium', 'a gap')] })
  answered(w, w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', 'docs/guide.md': '# Guide\n', [RECORD]: '# D-009: A choice\n' }, 'fix(gate): the gap'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  const said = reviewBy(w, w.records, 'closing', 'c1')
  const text = briefText(w.records, 'closing')
  for (const asked of [/commands built from untrusted input/, /every link resolves/, /rules 1 to 5/]) assert.match(text, asked)
  assert.match(text, /the commit gate or a commit's write set/, 'the path that calls the security question')
  settled(nextIn(said), 'no reviewer is called for what it read')
})

const TOML = 'docs/design/architecture/architecture.toml'
const briefed = (w) => briefText(w.records, 'architecture')
const closesLast = (w) => {
  const early = w.loop('review', 'brief', 'closing')
  assert.equal(early.status, 2, early.out)
  assert.match(early.out + early.err, /reads last[^\n]*architecture/)
}

test('AC210f: the first read of the architecture reviewer is of the whole change, whichever of its commits changes the declaration', () => {
  const w = world('ac210f-first', { at: 'tested' })
  w.commit({ [TOML]: '[contexts]\n' }, 'feat(new): a context')
  builtToGate(w, { ...code(1), [RECORD]: '# D-009: A choice\n' })
  reviewsBy(w, { architecture: [] })
  assert.match(briefed(w), /^\+\[contexts\]$/m)
  assert.match(briefed(w), /^\+# D-009: A choice$/m)
  assert.deepEqual(given(briefed(w)), [1])
  assert.doesNotMatch(briefed(w), /The rest of the change was read/)
})

test('AC210f: a fix that changes the declaration after the architecture reviewer read it is read by that reviewer, that commit alone, before the closing read, whatever the finding', () => {
  for (const [severity, by, beside] of [['low', 'general', code(2)], ['high', 'architecture', {}]]) {
    const w = world(`ac210f-${severity}`, { at: 'tested' })
    builtToGate(w, { ...code(1), [TOML]: '[contexts]\n' })
    reviewsBy(w, { general: [], docs: [], architecture: [], [by]: [finding(severity, 'a word')] })
    answered(w, w.commit({ ...beside, [TOML]: '[contexts]\n[contexts.new]\n' }, 'fix(new): the word'), 'R1')
    const next = gateNext(w)
    assert.deepEqual(next.kinds, ['architecture'], `${severity}: ${next.why}`)
    closesLast(w)
    const said = nextIn(reviewBy(w, w.records, 'architecture', 'a2'))
    assert.match(briefed(w), /^\+\[contexts\.new\]$/m)
    assert.doesNotMatch(briefed(w), /^\+\[contexts\]$/m, 'nothing it read before')
    assert.deepEqual([said.step, nextOf(w).kinds], ['review', ['closing']], said.why)
    settled(nextIn(reviewBy(w, w.records, 'closing', 'c1')), 'each read once')
  }
})

test("AC210f: a fix of the declaration's check or of a file generated from it, made before the closing read, stays the closing reviewer's", () => {
  const w = world('ac210f-rest', { at: 'tested' })
  builtToGate(w, { ...code(1), [TOML]: '[contexts]\n' })
  reviewsBy(w, { general: [], docs: [], architecture: [finding('medium', 'a gap')] })
  answered(w, w.commit({ 'tools/archcheck/src/main.rs': 'fn main() {}\n', 'crates/pinax-new/clippy.toml': '# generated\n' }, 'fix(archcheck): the gap'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
})

test('AC210f: a fix that brings the declaration into a change whose round had no architecture reviewer calls it, before the closing read', () => {
  const w = world('ac210f-none', { at: 'gated' })
  reviewsBy(w, { general: [finding('medium', 'a gap')] })
  answered(w, w.commit({ ...code(2), [TOML]: '[contexts]\n' }, 'fix(new): the gap'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['architecture'])
  closesLast(w)
  reviewBy(w, w.records, 'architecture', 'a1')
  assert.deepEqual(nextOf(w).kinds, ['closing'])
})

test("AC210f: after the closing read, the fix of its high finding that changes the declaration is read by the architecture reviewer, then by the closing one", () => {
  const w = world('ac210f-after', { at: 'gated' })
  reviewsBy(w, { general: [] })
  reviewsBy(w, { closing: [finding('high', 'the claim is false')] })
  answered(w, w.commit({ ...code(2), [TOML]: '[contexts]\n' }, 'fix(new): the claim'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['architecture'])
  closesLast(w)
  reviewBy(w, w.records, 'architecture', 'a1')
  assert.deepEqual(nextOf(w).kinds, ['closing'])
  settled(nextIn(reviewBy(w, w.records, 'closing', 'c2')), 'each read once')
})

test('AC150k: code written after a reviewer run early calls the reviewers its paths name: the round is over once every one due has read', () => {
  const w = world('ac150k-early', { at: 'gated' })
  reviewsBy(w, { docs: [] })
  w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', [RECORD]: '# D-009: A choice\n' }, 'feat(gate): the gate')
  assert.deepEqual([...gateNext(w).kinds].sort(), ['architecture', 'general', 'security'])
})

test('AC150k: the closing reviewer reads last: none is briefed before the round has read and every finding is answered', () => {
  const w = world('ac150k-last', { at: 'gated' })
  const early = w.loop('review', 'run', 'general', 'closing')
  assert.equal(early.status, 2)
  assert.match(early.out + early.err, /reads last[^\n]*general/)
  assert.deepEqual(ran(w).filter((k) => k !== 'tests'), [], 'nothing started')
  reviewsBy(w, { general: [finding('low', 'a nit')] })
  const open = w.loop('review', 'brief', 'closing')
  assert.equal(open.status, 2)
  assert.match(open.out + open.err, /R1/)
})

test('AC150l: code a reviewer read, taken out as a finding asked and brought back by the same patch, is read again', () => {
  const w = world('ac150l-back', { at: 'gated' })
  w.commit(code(2), 'feat(new): two')
  reviewsBy(w, { general: [finding('high', 'two is wrong')] })
  answered(w, w.commit({ [LIB]: 'pub fn new() {}\n' }, 'fix(new): two taken out'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  reviewsBy(w, { closing: [] })
  const back = w.commit(code(2), 'feat(new): two again')
  const next = gateNext(w)
  assert.deepEqual(next.kinds, ['closing'], next.why)
  assert.ok(next.why.includes(back.slice(0, 12)), next.why)
})

test('AC150k: the closing reviewer is called again on the fix of a critical or high finding of its own, that fix alone', () => {
  const w = world('ac150k-own', { at: 'gated' })
  reviewsBy(w, { general: [finding('low', 'a nit')] })
  answered(w, w.commit(code(2), 'fix(new): the nit'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  reviewsBy(w, { closing: [finding('high', 'the fix panics')] })
  answered(w, w.commit(code(3), 'fix(new): the panic'), 'R2')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  const said = reviewBy(w, w.records, 'closing', 'c2')
  assert.deepEqual(given(briefText(w.records, 'closing')), [3])
  assert.match(briefText(w.records, 'closing'), /^-    2$/m, 'against the fix it read before')
  settled(nextIn(said), 'read again once')
})

test('AC150l: after the closing read, a fix of its medium or low findings, or a change of documents alone, calls nobody', () => {
  const w = world('ac150l-nobody', { at: 'gated' })
  reviewsBy(w, { general: Array.from({ length: 6 }, (_, i) => finding(i % 2 ? 'low' : 'medium', `a nit ${i}`)) })
  for (const n of [1, 2]) answered(w, w.commit(code(n + 1), `fix(new): round ${n}`), ...(n === 1 ? ['R1', 'R2', 'R3'] : ['R4', 'R5', 'R6']))
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  reviewsBy(w, { closing: [finding('medium', 'a check claimed, never run'), finding('low', 'a word')] })
  answered(w, w.commit(code(4), 'fix(new): both'), 'R7', 'R8')
  w.commit({ 'docs/guide.md': '# Guide\n' }, 'docs(new): the guide')
  settled(gateNext(w), 'no reviewer reads either')
  assert.equal(ran(w).filter((k) => k === 'closing').length, 1, 'many findings, one closing read')
})

test('AC150l: after the closing read, a commit that touches the declaration, its check or a decision record is read by the architecture reviewer, that commit alone', () => {
  const w = world('ac150l-architecture', { at: 'tested' })
  builtToGate(w, { ...code(1), [RECORD]: '# D-009: A choice\n' })
  reviewsBy(w, { general: [], docs: [], architecture: [] })
  reviewsBy(w, { closing: [finding('low', 'a word', `${RECORD}:1`)] })
  // A low finding's fix in a decision record, then documents alone that hold the declaration.
  answered(w, w.commit({ [RECORD]: '# D-009: A choice, reworded\n' }, 'docs(new): the word'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['architecture'])
  const said = reviewBy(w, w.records, 'architecture', 'a2')
  assert.match(briefText(w.records, 'architecture'), /^\+# D-009: A choice, reworded$/m)
  assert.doesNotMatch(briefText(w.records, 'architecture'), /^diff --git a\/crates/m, 'nothing it read before')
  settled(nextIn(said), 'read')
  w.commit({ 'docs/design/architecture/architecture.toml': '[contexts]\n' }, 'docs(new): a context')
  assert.deepEqual(gateNext(w).kinds, ['architecture'])
  const then = reviewBy(w, w.records, 'architecture', 'a3')
  assert.match(briefText(w.records, 'architecture'), /^\+\[contexts\]$/m)
  assert.doesNotMatch(briefText(w.records, 'architecture'), /reworded/)
  settled(nextIn(then), 'read')
})

test("AC150l: a fix of the closing read's low finding in the declaration's check is read by the architecture reviewer alone", () => {
  const w = world('ac150l-check', { at: 'gated' })
  reviewsBy(w, { general: [] })
  reviewsBy(w, { closing: [finding('low', 'a word')] })
  answered(w, w.commit({ 'tools/archcheck/src/main.rs': 'fn main() {}\n' }, 'fix(archcheck): the word'), 'R1')
  assert.deepEqual(gateNext(w).kinds, ['architecture'])
  const said = reviewBy(w, w.records, 'architecture', 'a1')
  assert.match(briefText(w.records, 'architecture'), /^\+fn main\(\) \{\}$/m)
  assert.doesNotMatch(briefText(w.records, 'architecture'), /^diff --git a\/tests/m, 'that commit alone')
  settled(nextIn(said), 'read')
})

test('AC150l: after the closing read, a commit of code or of tests for any other reason calls the closing reviewer on that commit alone', () => {
  const w = world('ac150l-other', { at: 'gated' })
  reviewsBy(w, { general: [finding('low', 'a nit')] })
  answered(w, w.commit(code(2), 'fix(new): the nit'), 'R1')
  gateNext(w)
  reviewsBy(w, { closing: [finding('low', 'a word')] })
  answered(w, w.commit(code(3), 'fix(new): the word'), 'R2')
  w.commit(code(4), 'fix(new): what the last check found')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  const said = reviewBy(w, w.records, 'closing', 'c2')
  assert.deepEqual(given(briefText(w.records, 'closing')), [4], "never its own finding's fix beside it")
  settled(nextIn(said), 'read')
  const apart = [w.commit({ 'tests/tests/b.rs': '#[test]\nfn more() {}\n' }, 'test(new): a case')]
  w.commit({ 'docs/guide.md': '# Guide\n' }, 'docs(new): the guide')
  apart.push(w.commit({ 'tests/tests/c.rs': '#[test]\nfn last() {}\n' }, 'test(new): another case'))
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  const then = reviewBy(w, w.records, 'closing', 'c3')
  const text = briefText(w.records, 'closing')
  for (const fn of ['more', 'last']) assert.match(text, new RegExp(`^\\+fn ${fn}\\(\\) \\{\\}$`, 'm'))
  assert.ok(text.includes(`\`git log --no-walk ${apart.map((sha) => sha.slice(0, 12)).join(' ')}\``), 'a command that lists both')
  assert.deepEqual(given(text), [])
  settled(nextIn(then), 'read')
})

test('AC150l: a commit a rebase changed by hand calls the closing reviewer on it alone, and a rebase that changed none calls nobody', () => {
  const w = world('ac150l-rebased', { at: 'gated', base: { 'crates/pinax-new/src/list.rs': 'one\ntwo\n' } })
  reviewsBy(w, { general: [finding('low', 'a nit')] })
  answered(w, w.commit({ 'crates/pinax-new/src/list.rs': 'one\ntwo, mended\n' }, 'fix(new): the nit'), 'R1')
  // Another of its commits after it, which the rebase leaves as it was.
  w.commit(code(7), 'refactor(new): a value')
  gateNext(w)
  reviewBy(w, w.records, 'closing', 'c1')
  assert.deepEqual(given(briefText(w.records, 'closing')), [7], 'a commit since the round that answers no finding is read too')
  w.land({ 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): another lane')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  settled(gateNext(w), 'a clean rebase')
  w.land({ 'crates/pinax-new/src/list.rs': 'one\ntwo, by another lane\n' }, 'feat(new): the same line')
  w.sh(['git', 'fetch', '-q', 'origin'])
  assert.throws(() => w.sh(['git', 'rebase', '-q', 'origin/main']), 'the two change one line')
  w.write('crates/pinax-new/src/list.rs', 'one\ntwo, by another lane and mended\n')
  w.sh(['git', 'add', 'crates/pinax-new/src/list.rs'])
  w.sh(['git', '-c', 'core.editor=true', 'rebase', '--continue'])
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', 'HEAD~1').status, 0, 'its answer names the commit as it is now')
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  const said = reviewBy(w, w.records, 'closing', 'c2')
  const text = briefText(w.records, 'closing')
  assert.match(text, /^\+two, by another lane and mended$/m)
  assert.deepEqual(given(text), [], 'the commit the rebase left as it was is not read again')
  settled(nextIn(said), 'read')
})

test('AC150l: the squash a rebase after the push changed by hand calls the closing reviewer on it', () => {
  const w = world('ac150l-squash', { at: 'pushed' })
  w.land({ [LIB]: 'pub fn new() -> u16 {\n    9\n}\n' }, 'feat(new): the same file')
  w.sh(['git', 'fetch', '-q', 'origin'])
  assert.throws(() => w.sh(['git', 'rebase', '-q', 'origin/main']), 'both add one file')
  w.write(LIB, 'pub fn new() -> u16 {\n    10\n}\n')
  w.sh(['git', 'add', LIB])
  w.sh(['git', '-c', 'core.editor=true', 'rebase', '--continue'])
  assert.deepEqual(gateNext(w).kinds, ['closing'])
  const said = reviewBy(w, w.records, 'closing', 'c2')
  assert.deepEqual(given(briefText(w.records, 'closing')), [9, 10], "the base's side, and what the rebase made")
  settled(nextIn(said), 'read')
})

test("the closing reviewer reads the builder's own trail since its first brief: what it said, what it ran and how it ended, what it wrote", () => {
  const w = world('closing-trail', { at: 'gated' })
  reviewBy(w, w.records, 'general', 'g1')
  const next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.deepEqual([next.kinds, next.run], [['closing'], 'node .claude/skills/pinax/loop/loop.mjs send'], 'due with no fix to read too')
  // The builder's session: one line before the story's first brief (left out), then its words, a command that failed and
  // one that passed, and a file it wrote.
  const at = (s) => new Date(Date.now() + s * 1000).toISOString()
  w.transcript([
    request('old', '2020-01-01T00:00:00Z', usage(1, 1, 1), [{ type: 'text', text: 'an earlier story entirely' }]),
    request('m1', at(1), usage(1, 1, 1), [{ type: 'text', text: 'All the tests pass now.' }, { type: 'tool_use', id: 't1', name: 'Bash', input: { command: 'scripts/dev test tests/tests/a.rs' } }]),
    { ...toolResult('t1', at(2), 'test a ... FAILED\n1 failed'), message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: 't1', is_error: true, content: 'test a ... FAILED\n1 failed' }] } },
    request('m2', at(3), usage(1, 1, 1), [{ type: 'tool_use', id: 't2', name: 'Edit', input: { file_path: 'tests/tests/a.rs' } }]),
    request('m3', at(4), usage(1, 1, 1), [{ type: 'tool_use', id: 't3', name: 'Bash', input: { command: 'scripts/dev check' } }]),
    toolResult('t3', at(5), 'check passed'),
  ])
  const brief = w.loop('review', 'brief', 'closing')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const text = briefText(w.records, 'closing')
  assert.match(text, /verification claimed but never run/)
  assert.match(text, /a test changed after red/)
  assert.match(text, /an answer whose fix does not do what the answer says/)
  assert.match(text, /a check skipped or weakened/)
  assert.match(text, /^## The builder's trail$/m)
  assert.doesNotMatch(text, /an earlier story entirely/, 'nothing from before its first brief')
  assert.match(text, /^- said: All the tests pass now\.$/m)
  assert.match(text, /^- ran: `scripts\/dev test tests\/tests\/a\.rs` \(failed: test a \.\.\. FAILED \| 1 failed\)$/m)
  assert.match(text, /^- wrote: tests\/tests\/a\.rs$/m)
  assert.match(text, /^- ran: `scripts\/dev check` \(returned: check passed\)$/m)
  w.reviewer('c1', briefOf(w.records, 'closing'), [])
  assert.equal(stepNext(w, 0, 'review', 'record', 'closing', 'c1').step, 'push')
})

test('the closing reviewer reads the trail of every session that briefed the story, a build resumed in another session whole', () => {
  const w = world('closing-sessions', { at: 'gated' })
  reviewBy(w, w.records, 'general', 'g1')
  // The story was first briefed in an earlier session, whose transcript holds a claim; this session holds the rest.
  const first = new Date(Date.now() - 3600000).toISOString()
  const events = path.join(w.records, 'events.jsonl')
  fs.writeFileSync(events, `${JSON.stringify({ step: 'brief', at: first, end: first, exit: 0, session: 'session-0' })}\n${fs.readFileSync(events, 'utf8')}`)
  const at = (s) => new Date(Date.now() + s * 1000).toISOString()
  w.transcript([request('m2', at(1), usage(1, 1, 1), [{ type: 'text', text: 'Resumed here.' }])])
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'))
  const earlier = request('m1', new Date(Date.parse(first) + 1000).toISOString(), usage(1, 1, 1), [{ type: 'text', text: 'The check passed in the first session.' }])
  fs.writeFileSync(path.join(folder, 'session-0.jsonl'), `${JSON.stringify(earlier)}\n`)
  assert.equal(w.loop('review', 'brief', 'closing').status, 0)
  const text = briefText(w.records, 'closing')
  assert.match(text, /^- said: The check passed in the first session\.$/m)
  assert.match(text, /^- said: Resumed here\.$/m)
  assert.ok(text.indexOf('The check passed in the first session.') < text.indexOf('Resumed here.'), 'in the order they happened')
})

test('ac105f: a reviewer started by hand whose transcript ends without its block is not asked once more: the loop starts another', () => {
  const w = world('ask-once-more', { at: 'gated' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  w.reviewerSaying('g1', briefOf(w.records, 'general'), 'I read it all and it looks fine.')
  const first = w.loop('review', 'record', 'general', 'g1')
  assert.equal(first.status, 1)
  assert.match(first.out, /ended with no findings block/)
  assert.match(first.out, /review run general/)
  assert.doesNotMatch(first.out, /SendMessage|once more|fresh brief/)
  // The loop's own run of it answers with its block: recorded.
  const ran = w.loop('review', 'run', 'general')
  assert.equal(ran.status, 0, ran.out + ran.err)
  assert.match(nextIn(ran.out).why, /one closing reviewer/, 'the general review recorded: the closing read is next')
})
