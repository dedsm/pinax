// The build loop's offline tests of the audit and of a reviewer asked once more (D-030): `scripts/dev test
// .claude/skills/pinax/test/audit.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world, builtToGate, briefOf, briefText, reviewBy, nextOf, request, toolResult, usage } from './harness.mjs'

test("before ready the audit reads the builder's own trail since its first brief: what it said, what it ran and how it ended, what it wrote", () => {
  const w = world('audit-trail')
  builtToGate(w)
  reviewBy(w, w.records, 'general', 'g1')
  const next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /no audit yet/)
  assert.match(JSON.stringify(next), /review brief audit/)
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
  const brief = w.loop('review', 'brief', 'audit')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const text = briefText(w.records, 'audit')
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
  // Its findings are recorded and answered as any review's; with none, the build goes on to push.
  w.reviewer('au1', briefOf(w.records, 'audit'), [])
  assert.equal(w.loop('review', 'record', 'audit', 'au1').status, 0)
  assert.equal(nextOf(w).step, 'push')
})

test('a reviewer whose transcript ends without its block is asked once more, and on a second miss another is started', () => {
  const w = world('ask-once-more')
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  w.reviewerSaying('g1', briefOf(w.records, 'general'), 'I read it all and it looks fine.')
  const first = w.loop('review', 'record', 'general', 'g1')
  assert.equal(first.status, 1)
  assert.match(first.out, /ended with no findings block/)
  assert.match(first.out, /ask it once more, with SendMessage to g1 and the message "End with the one fenced JSON block your brief asks for, and nothing after it\.", then run review record general g1 again/)
  const second = w.loop('review', 'record', 'general', 'g1')
  assert.equal(second.status, 1)
  assert.match(second.out, /again after it was asked once more: start another on a fresh brief \(review brief general\)/)
  // Asked once more, it answers with its block: recorded.
  const w2 = world('ask-once-more-answered')
  builtToGate(w2)
  assert.equal(w2.loop('review', 'brief', 'general').status, 0)
  w2.reviewerSaying('g1', briefOf(w2.records, 'general'), 'No block here.')
  assert.equal(w2.loop('review', 'record', 'general', 'g1').status, 1)
  w2.reviewer('g1', briefOf(w2.records, 'general'), [])
  const answered = w2.loop('review', 'record', 'general', 'g1')
  assert.equal(answered.status, 0, answered.out + answered.err)
})

test("an audit stands for the trail up to its head: a commit after it calls another, a fix of its own findings does not", () => {
  // Audited early, then a finding of the general reviewer fixed: the fix came after the audit, so it is audited again.
  const w = world('audit-early')
  builtToGate(w)
  reviewBy(w, w.records, 'audit', 'au1')
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'low', title: 'a nit', where: 'x:1', why: 'y' }])
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() { }\n' }, 'fix(new): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'fix', 'f1')
  const next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /the audit read the trail up to [0-9a-f]{12}, and 1 commit came after it/)
  reviewBy(w, w.records, 'audit', 'au2')
  assert.equal(nextOf(w).step, 'push')

  // The audit's own finding fixed: the reviewer of the fixes reads it, and no other audit is called.
  const v = world('audit-own-fix')
  builtToGate(v)
  reviewBy(v, v.records, 'general', 'g1')
  reviewBy(v, v.records, 'audit', 'au1', [{ severity: 'medium', title: 'a check claimed, never run', where: 'trail', why: 'y' }])
  const own = v.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() { }\n' }, 'test(new): run what was claimed')
  assert.equal(v.loop('review', 'answer', 'R1', '--fixed', own).status, 0)
  assert.equal(v.loop('gate').status, 0)
  assert.equal(nextOf(v).step, 'review-fix')
  reviewBy(v, v.records, 'fix', 'f1')
  const after = nextOf(v)
  assert.equal(after.step, 'push', after.why)
})

test('the audit reads the trail of every session that briefed the story, a build resumed in another session whole', () => {
  const w = world('audit-sessions')
  builtToGate(w)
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
  assert.equal(w.loop('review', 'brief', 'audit').status, 0)
  const text = briefText(w.records, 'audit')
  assert.match(text, /^- said: The check passed in the first session\.$/m)
  assert.match(text, /^- said: Resumed here\.$/m)
  assert.ok(text.indexOf('The check passed in the first session.') < text.indexOf('Resumed here.'), 'in the order they happened')
})
