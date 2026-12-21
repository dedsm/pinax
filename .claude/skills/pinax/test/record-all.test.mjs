// The build loop's offline tests of `review record` with no agent id (EP16's AC103c): it records every finished
// reviewer of the session whose brief the script wrote and whose review is not recorded, each as recording it alone would.
// `scripts/dev test .claude/skills/pinax/test/record-all.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, RED, RERATING, world, briefOf } from './harness.mjs'


const fast = { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) }
const CODE = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/guide.md': '# Guide\n\nThe thing.\n' }
const nit = { severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'it is one' }
const other = { severity: 'medium', title: 'a gap', where: 'docs/guide.md:1', why: 'it is missing' }

// The agent's own transcript folder, and one agent written there: its lines, its type.
const planted = (w, id, lines) => {
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
  fs.mkdirSync(folder, { recursive: true })
  fs.writeFileSync(path.join(folder, `agent-${id}.jsonl`), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
  fs.writeFileSync(path.join(folder, `agent-${id}.meta.json`), JSON.stringify({ agentType: 'pinax-reader' }))
}
const told = (n, briefFile) => ({ type: 'user', timestamp: `2026-12-01T10:00:0${n}.000Z`, message: { role: 'user', content: `Read ${briefFile} and do what it says.` } })
const call = (id, n, name, input) => ({ type: 'assistant', timestamp: `2026-12-01T10:00:0${n}.500Z`, message: { id: `m-${id}-${n}`, model: 'claude-opus-5-5', content: [{ type: 'tool_use', id: `t-${id}-${n}`, name, input }], usage: { input_tokens: 100, output_tokens: 20 } } })
const answered = (id, n) => ({ type: 'user', timestamp: `2026-12-01T10:00:0${n}.700Z`, message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: `t-${id}-${n}`, content: [{ type: 'text', text: 'ok' }] }] } })
// A reviewer still at work: its last record the result of a tool call, no message of its own yet.
const working = (w, id, n, briefFile) => planted(w, id, [told(n, briefFile), call(id, n, 'Bash', { command: 'git log' }), answered(id, n)])
// A reviewer that finished as Claude Code records it: its report handed back through a tool call, the result after it.
const handedBack = (w, id, n, briefFile, findings) =>
  planted(w, id, [told(n, briefFile), call(id, n, 'SubagentHandback', { message: `Checked.\n\`\`\`json\n${JSON.stringify({ findings, ...(/review-brief-general-/.test(briefFile) ? RERATING : {}) })}\n\`\`\`` }), answered(id, n)])
// A reviewer's transcript started at a time of its own, so the order they were started in is the transcripts' to say.
const startedAt = (w, id, n) => {
  const file = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents', `agent-${id}.jsonl`)
  fs.writeFileSync(file, fs.readFileSync(file, 'utf8').replace(/"timestamp":"[^"]*"/g, `"timestamp":"2026-12-01T10:00:0${n}.000Z"`))
}

// A story built to its gate with the general and the docs reviewer due.
const toGate = (w) => {
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(w.loop('review', 'brief', 'tests').status, 0)
  w.reviewer('t1', briefOf(w.records, 'tests'), [])
  assert.equal(w.loop('review', 'record', 'tests', 't1').status, 0)
  w.commit({ ...CODE, 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  for (const kind of ['general', 'docs']) assert.equal(w.loop('review', 'brief', kind).status, 0)
}
// The reviews recorded, as the review record holds them: kind, agent and findings with their ids, never their time.
const recorded = (w) =>
  fs
    .readdirSync(w.records)
    .filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
    .flatMap((n) => JSON.parse(fs.readFileSync(path.join(w.records, n), 'utf8')).reviews)
    .filter((v) => v.kind !== 'tests')
    .map((v) => ({ kind: v.kind, agent: v.agent, findings: v.findings.map((f) => ({ id: f.id, severity: f.severity, title: f.title })), rerating: v.rerating || null }))
    .sort((a, b) => a.kind.localeCompare(b.kind))

test('ac103c_review_record_with_no_agent_id_records_every_finished_reviewer_as_recording_it_alone_would', () => {
  const w = world('record-all', fast)
  toGate(w)
  w.reviewer('g2', briefOf(w.records, 'docs'), [other])
  w.reviewer('g1', briefOf(w.records, 'general'), [nit])
  startedAt(w, 'g1', 1)
  startedAt(w, 'g2', 2)
  const all = w.loop('review', 'record')
  assert.equal(all.status, 0, all.out + all.err)
  assert.match(all.out, /R1 \(low\) a nit/)
  assert.match(all.out, /R2 \(medium\) a gap/)
  assert.deepEqual(recorded(w).map((r) => [r.kind, r.agent]), [['docs', 'g2'], ['general', 'g1']])

  // The same reviewers, recorded one at a time, in the order they were started.
  const alone = world('record-alone', fast)
  toGate(alone)
  alone.reviewer('g1', briefOf(alone.records, 'general'), [nit])
  alone.reviewer('g2', briefOf(alone.records, 'docs'), [other])
  startedAt(alone, 'g1', 1)
  startedAt(alone, 'g2', 2)
  assert.equal(alone.loop('review', 'record', 'general', 'g1').status, 0)
  assert.equal(alone.loop('review', 'record', 'docs', 'g2').status, 0)
  assert.deepEqual(recorded(w), recorded(alone), 'each recorded as recording it alone would, ids and re-rating included')
  assert.equal(w.loop('next').out.split('\n')[0], alone.loop('next').out.split('\n')[0])
})

test('ac103c_a_reviewer_recorded_is_not_recorded_again_and_none_waiting_is_refused', () => {
  const w = world('record-all-none', fast)
  toGate(w)
  w.reviewer('g1', briefOf(w.records, 'general'), [nit])
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 0)
  const before = recorded(w)
  const again = w.loop('review', 'record')
  assert.equal(again.status, 2, again.out + again.err)
  assert.match(again.err, /no finished reviewer/)
  assert.deepEqual(recorded(w), before, 'nothing recorded twice, no finding renumbered')
})

test('ac103c_a_reviewer_still_working_is_left_for_a_later_call_and_one_handed_back_is_finished', () => {
  const w = world('record-all-working', fast)
  toGate(w)
  handedBack(w, 'g1', 1, briefOf(w.records, 'general'), [nit])
  working(w, 'g2', 2, briefOf(w.records, 'docs'))
  const first = w.loop('review', 'record')
  assert.equal(first.status, 0, first.out + first.err)
  assert.deepEqual(recorded(w).map((r) => [r.kind, r.agent]), [['general', 'g1']], 'the docs reviewer has not finished; the one that handed its report back has')
  assert.match(first.out, /g2[^\n]*still working/)
  // A reviewer whose last record is a tool call not yet answered is no more finished.
  planted(w, 'g2', [told(2, briefOf(w.records, 'docs')), call('g2', 2, 'Bash', { command: 'git log' })])
  assert.equal(w.loop('review', 'record').status, 2, 'still none finished')
  // It finishes: the next call records it alone.
  handedBack(w, 'g2', 2, briefOf(w.records, 'docs'), [other])
  const second = w.loop('review', 'record')
  assert.equal(second.status, 0, second.out + second.err)
  assert.deepEqual(recorded(w).map((r) => [r.kind, r.agent, r.findings.map((f) => f.id)]), [['docs', 'g2', ['R2']], ['general', 'g1', ['R1']]])
})

test('ac103c_a_reviewer_that_ended_without_its_findings_is_asked_once_more_as_recording_it_alone_would', () => {
  const w = world('record-all-missed', fast)
  toGate(w)
  w.reviewerSaying('g1', briefOf(w.records, 'general'), 'I read it and it looks fine.')
  w.reviewer('g2', briefOf(w.records, 'docs'), [other])
  const first = w.loop('review', 'record')
  assert.equal(first.status, 1, first.out + first.err)
  assert.match(first.out, /the reviewer g1 ended with no findings block[^\n]*ask it once more, with SendMessage to g1/)
  assert.deepEqual(recorded(w).map((r) => [r.kind, r.agent]), [['docs', 'g2']], 'the docs reviewer was recorded all the same')
  // Nothing new from it since: there is nothing to record again.
  assert.equal(w.loop('review', 'record').status, 2, 'a reviewer that said nothing new is not tried again')
  // Asked, and it answered, but missed again: another on a fresh brief, as `review record general g1` says.
  w.reviewerSaying('g1', briefOf(w.records, 'general'), 'Still nothing more to add.')
  const second = w.loop('review', 'record')
  assert.equal(second.status, 1, second.out + second.err)
  assert.match(second.out, /g1[^\n]*again after it was asked once more: start another on a fresh brief \(review brief general\)/)
  // Given up on: its replacement is recorded, and the call neither names g1 nor exits 1 for it.
  w.reviewer('g3', briefOf(w.records, 'general'), [nit])
  const third = w.loop('review', 'record')
  assert.equal(third.status, 0, third.out + third.err)
  assert.doesNotMatch(third.out, /g1/)
  assert.deepEqual(recorded(w).map((r) => [r.kind, r.agent]), [['docs', 'g2'], ['general', 'g3']])
})

test('ac103c_a_reviewer_that_was_sent_a_message_after_handing_back_is_working_again', () => {
  const w = world('record-all-resumed', fast)
  toGate(w)
  handedBack(w, 'g1', 1, briefOf(w.records, 'general'), [nit])
  const file = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents', 'agent-g1.jsonl')
  fs.appendFileSync(file, `${JSON.stringify({ type: 'user', timestamp: '2026-12-01T10:00:09.000Z', message: { role: 'user', content: 'End with the one fenced JSON block your brief asks for, and nothing after it.' } })}\n`)
  const ran = w.loop('review', 'record')
  assert.equal(ran.status, 2, ran.out + ran.err)
  assert.match(ran.err, /g1[^\n]*still working/)
  assert.deepEqual(recorded(w), [])
})

test('ac103c_a_general_review_with_no_re_rating_and_a_finding_with_no_title_are_refused_as_recording_them_alone_would', () => {
  const w = world('record-all-refused', fast)
  toGate(w)
  w.reviewer('g1', briefOf(w.records, 'general'), [nit], null)
  w.reviewer('g2', briefOf(w.records, 'docs'), [{ severity: 'low', title: '', where: 'x', why: 'y' }])
  startedAt(w, 'g1', 1)
  startedAt(w, 'g2', 2)
  const ran = w.loop('review', 'record')
  assert.equal(ran.status, 1, ran.out + ran.err)
  assert.match(ran.out, /no re-rating of the size and the risk/)
  assert.match(ran.out, /finding 1 has no title/)
  assert.deepEqual(recorded(w), [], 'neither is recorded')
  assert.equal(w.loop('review', 'record').status, 2, 'neither is tried again until it has said more')
})

test('ac103c_an_agent_not_told_a_brief_the_script_wrote_is_left_alone_beside_a_reviewer_that_was', () => {
  const w = world('record-all-stranger', fast)
  toGate(w)
  w.reviewerSaying('x1', 'a-file-the-builder-wrote.md', `Done.\n\`\`\`json\n${JSON.stringify({ findings: [nit] })}\n\`\`\``)
  // Alone, a stranger is nothing to record: refused, as with no reviewer at all.
  assert.equal(w.loop('review', 'record').status, 2, 'a stranger alone is nothing to record')
  w.reviewer('g1', briefOf(w.records, 'general'), [nit])
  const ran = w.loop('review', 'record')
  assert.equal(ran.status, 0, ran.out + ran.err)
  assert.deepEqual(recorded(w).map((r) => [r.kind, r.agent]), [['general', 'g1']])
})
