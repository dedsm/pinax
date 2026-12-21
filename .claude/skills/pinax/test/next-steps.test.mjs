// The build loop's offline tests of what each step prints (EP16's AC103a and AC103b): each ends with the step `next`
// names after it, and a passing gate comes with the briefs of the reviewers then due.
// `scripts/dev test .claude/skills/pinax/test/next-steps.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, RED, world, briefOf, briefText, pushStory } from './harness.mjs'

const next = (w) => w.loop('next').out
const fast = { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) }

// A step's output ends with what `next` prints now, in its words: the story, the step, why, and the command.
const endsWithNext = (w, name, ran) => {
  const next = w.loop('next').out.trimEnd()
  assert.match(next, /^ST01: \w[\w-]*: /, `next names a step: ${next}`)
  assert.ok(`${ran.out}${ran.err}`.length > 0, `${name} printed nothing`)
  assert.ok(ran.out.trimEnd().endsWith(next), `${name} ends with next's words.\n--- ${name} printed:\n${ran.out}\n--- next prints:\n${next}`)
}

const finding = { severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'it is one' }

test('ac103a_every_step_of_a_build_ends_with_the_step_next_names_after_it', () => {
  const w = world('steps-end-with-next', fast)
  const step = (name, ...args) => {
    const ran = w.loop(...args)
    assert.ok([0, 1].includes(ran.status), `${name}: ${ran.out}${ran.err}`)
    endsWithNext(w, name, ran)
    return ran
  }
  assert.equal(step('brief', 'brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(step('red', 'red').status, 0)
  w.answers({ 'test.exit': '0' })
  step('review brief tests', 'review', 'brief', 'tests')
  w.reviewer('t1', briefOf(w.records, 'tests'), [])
  assert.equal(step('review record tests', 'review', 'record', 'tests', 't1').status, 0)
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(step('gate', 'gate').status, 0)
  step('review brief general', 'review', 'brief', 'general')
  w.reviewer('a1', briefOf(w.records, 'general'), [finding])
  assert.equal(step('review record general', 'review', 'record', 'general', 'a1').status, 0)
  assert.equal(step('review answer', 'review', 'answer', 'R1', '--reject', 'a nit the story does not touch').status, 0)
  step('review brief audit', 'review', 'brief', 'audit')
  w.reviewer('au1', briefOf(w.records, 'audit'), [])
  assert.equal(step('review record audit', 'review', 'record', 'audit', 'au1').status, 0)
  assert.equal(step('ready', 'ready').status, 0)
  assert.equal(step('push', 'push').status, 0)
  assert.equal(step('ci', 'ci').status, 0)
  assert.equal(step('land', 'land').status, 0)
  assert.equal(step('report', 'report', '--status', 'landed').status, 0)
})

test('ac103a_a_step_that_refuses_the_change_ends_with_next_too', () => {
  const w = world('steps-verdict-against', fast)
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  // Red on tests that pass: a verdict against the change.
  w.answers({ 'junit.xml': RED.replace(/<failure[\s\S]*?<\/failure>/, ''), 'test.exit': '0' })
  const red = w.loop('red')
  assert.equal(red.status, 1, red.out + red.err)
  endsWithNext(w, 'red', red)
  // A gate whose full check fails.
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(w.loop('review', 'brief', 'tests').status, 0)
  w.reviewer('t1', briefOf(w.records, 'tests'), [])
  assert.equal(w.loop('review', 'record', 'tests', 't1').status, 0)
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  w.answers({ 'check.exit': '1' })
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  endsWithNext(w, 'gate', gate)
  assert.match(w.loop('next').out, /^ST01: build: the gate failed at HEAD/)
})

// A story built to its gate, the code given (docs beside it make the docs reviewer due), the gate's own output returned.
const toGate = (w, code) => {
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(w.loop('review', 'brief', 'tests').status, 0)
  w.reviewer('t1', briefOf(w.records, 'tests'), [])
  assert.equal(w.loop('review', 'record', 'tests', 't1').status, 0)
  w.commit({ ...code, 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  return w.loop('gate')
}
const briefsIn = (dir) => fs.readdirSync(dir).filter((n) => /^review-brief-/.test(n)).sort()
// Each brief file's bytes and its time of writing, to show a later step wrote none of them again.
const stamped = (dir) => Object.fromEntries(briefsIn(dir).map((n) => [n, [fs.readFileSync(path.join(dir, n), 'utf8'), fs.statSync(path.join(dir, n)).mtimeMs]]))
const CODE = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/guide.md': '# Guide\n\nThe thing.\n' }

test('ac103b_a_passing_gate_writes_the_briefs_of_the_reviewers_then_due_and_prints_the_line_that_starts_each', () => {
  const w = world('gate-briefs', fast)
  const gate = toGate(w, CODE)
  assert.equal(gate.status, 0, gate.out + gate.err)
  // The general and the docs reviewer are due, nothing else yet (the audit waits for their reviews).
  const written = briefsIn(w.records).filter((n) => !/-tests-/.test(n)).map((n) => n.replace(/^review-brief-(\w+)-.*$/, '$1'))
  assert.deepEqual([...new Set(written)].sort(), ['docs', 'general'], `the briefs the gate wrote: ${briefsIn(w.records)}`)
  assert.match(next(w), /^ST01: review: no review yet by general, docs/)
  for (const kind of ['general', 'docs']) {
    const line = w.loop('review', 'brief', kind).out.trim().split('\n')[0]
    assert.match(line, new RegExp(`^the ${kind} reviewer's brief: \\S+, for pinax-reader on \\w+[^;]*; review run starts it`))
    assert.ok(gate.out.split('\n').includes(line), `the gate prints the ${kind} reviewer's brief line, as review brief does:\n${line}\n--- gate:\n${gate.out}`)
  }
})


test('ac103b_review_brief_after_the_gate_writes_nothing_new', () => {
  const w = world('gate-briefs-kept', fast)
  const gate = toGate(w, CODE)
  assert.equal(gate.status, 0, gate.out + gate.err)
  const before = stamped(w.records)
  const names = Object.keys(before).filter((n) => /-(general|docs)-[0-9a-f]{12}\.md$/.test(n))
  assert.equal(names.length, 2, `a brief of each kind: ${Object.keys(before)}`)
  const json = fs.readdirSync(w.records).filter((n) => /^review-brief-(general|docs)-[0-9a-f]{12}\.json$/.test(n))
  const jsonBefore = Object.fromEntries(json.map((n) => [n, [fs.readFileSync(path.join(w.records, n), 'utf8'), fs.statSync(path.join(w.records, n)).mtimeMs]]))
  const listing = fs.readdirSync(w.records).sort()
  for (const kind of ['general', 'docs']) {
    const again = w.loop('review', 'brief', kind)
    assert.equal(again.status, 0, again.out + again.err)
    assert.ok(gate.out.includes(again.out.trim().split('\n')[0]), 'the same line the gate printed')
  }
  assert.deepEqual(stamped(w.records), before, 'no brief rewritten: the same bytes, the same time')
  for (const n of json) assert.deepEqual([fs.readFileSync(path.join(w.records, n), 'utf8'), fs.statSync(path.join(w.records, n)).mtimeMs], jsonBefore[n], `${n} untouched`)
  assert.deepEqual(fs.readdirSync(w.records).sort().filter((n) => !/^(events|asked)/.test(n)), listing.filter((n) => !/^(events|asked)/.test(n)), 'no file added')
  // The brief a reviewer reads is the one the gate wrote.
  assert.match(briefText(w.records, 'general'), /Gate at HEAD [0-9a-f]{12}: passed/)
})

test('ac103b_a_failing_gate_writes_no_brief', () => {
  const w = world('gate-briefs-failed', fast)
  const before = (() => {
    assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
    w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
    w.answers({ 'junit.xml': RED, 'test.exit': '100' })
    assert.equal(w.loop('red').status, 0)
    w.answers({ 'test.exit': '0' })
    assert.equal(w.loop('review', 'brief', 'tests').status, 0)
    w.reviewer('t1', briefOf(w.records, 'tests'), [])
    assert.equal(w.loop('review', 'record', 'tests', 't1').status, 0)
    w.commit({ ...CODE, 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
    return briefsIn(w.records)
  })()
  w.answers({ 'check.exit': '1' })
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  assert.deepEqual(briefsIn(w.records), before, 'a gate that failed briefs no reviewer')
  assert.doesNotMatch(gate.out, /Start a fresh reviewer/)
})

const LONE = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }

test('ac103b_the_gate_briefs_only_the_reviewers_then_due', () => {
  const w = world('gate-briefs-due-only', fast)
  const gate = toGate(w, LONE)
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.deepEqual([...new Set(briefsIn(w.records).filter((n) => !/-tests-/.test(n)).map((n) => n.replace(/^review-brief-(\w+)-.*$/, '$1')))], ['general'], 'no docs touched, no docs brief')
  assert.equal(gate.out.split('\n').filter((l) => / reviewer's brief: /.test(l)).length, 1)
})

test('ac103b_a_second_gate_after_a_fixed_finding_briefs_the_reviewer_of_the_fixes', () => {
  const w = world('gate-briefs-fix', fast)
  assert.equal(toGate(w, LONE).status, 0)
  w.reviewer('a1', briefOf(w.records, 'general'), [finding])
  assert.equal(w.loop('review', 'record', 'general', 'a1').status, 0)
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\npub fn more() {}\n' }, 'fix(new): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.ok(briefsIn(w.records).some((n) => /^review-brief-fix-[0-9a-f]{12}\.md$/.test(n)), `the fix reviewer's brief: ${briefsIn(w.records)}`)
  const line = w.loop('review', 'brief', 'fix').out.trim().split('\n')[0]
  assert.ok(gate.out.split('\n').includes(line), `the gate prints the line that starts the fix reviewer:\n${line}\n--- gate:\n${gate.out}`)
  endsWithNext(w, 'gate', gate)
})

test('ac103a_the_steps_that_stop_short_of_done_end_with_next_too', () => {
  const w = world('steps-stop-short', fast)
  assert.equal(toGate(w, LONE).status, 0)
  // Not ready: no review yet.
  const ready = w.loop('ready')
  assert.equal(ready.status, 1, ready.out + ready.err)
  endsWithNext(w, 'ready', ready)
  // A reviewer that ended with no findings block: the loop starts another.
  w.reviewerSaying('g1', briefOf(w.records, 'general'), 'Looks fine to me.')
  const missed = w.loop('review', 'record', 'general', 'g1')
  assert.equal(missed.status, 1, missed.out + missed.err)
  endsWithNext(w, 'review record', missed)
})

test('ac103a_ci_ends_with_next_while_it_runs_and_when_it_failed', () => {
  const w = world('steps-ci-open', { ...fast, at: 'pushed' })
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'in_progress', conclusion: '', url: 'https://ci/9' }] })
  const open = w.loop('ci')
  assert.equal(open.status, 0, open.out + open.err)
  endsWithNext(w, 'ci (running)', open)
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/9' }] })
  const failed = w.loop('ci')
  assert.equal(failed.status, 1, failed.out + failed.err)
  endsWithNext(w, 'ci (failed)', failed)
})

test('ac103b_once_the_briefs_are_written_next_says_to_run_the_reviewers_with_one_command', () => {
  const w = world('gate-briefs-run', fast)
  const gate = toGate(w, CODE)
  assert.equal(gate.status, 0, gate.out + gate.err)
  const last = gate.out.trimEnd().split('\n').slice(-3).join('\n')
  assert.doesNotMatch(last, /review brief/, `the gate's last lines send the builder to a brief it has:\n${last}`)
  assert.match(last, /run: [^\n]*review run/)
  assert.match(JSON.parse(w.loop('next', '--json').out).run, /review run$/)
})
