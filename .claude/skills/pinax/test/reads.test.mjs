// The build loop's offline tests of what each reviewer's first read and its later ones cost and raised, of the full
// checks' share of a build's minutes, and of the open proposals health lists: `scripts/dev test
// .claude/skills/pinax/test/reads.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { assessed, build, lineOf, reviewsBy, tallied, world } from './harness.mjs'

test('AC150n: the report says what the closing read cost and raised, and keeps each read of each reviewer', () => {
  const w = world('ac150n-report', { at: 'gated' })
  reviewsBy(w, { general: [] })
  reviewsBy(w, { closing: [{ severity: 'high', title: 'a claim never run', where: 'x:1', why: 'y' }, { severity: 'low', title: 'a word', where: 'x:2', why: 'y' }] })
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    2\n}\n' }, 'fix(new): both')
  for (const id of ['R1', 'R2']) assert.equal(w.loop('review', 'answer', id, '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  reviewsBy(w, { closing: [] })
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.out + done.err)
  // Each run of the stand-in for Claude Code costs $0.25.
  assert.match(done.out, /closing read \$0\.50 \(2 reads\), 2 findings \(1 high, 1 low\)/)
  const said = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.deepEqual(said.review.reads, [
    { kind: 'tests', read: 1, dollars: 0.25, severities: {} },
    { kind: 'general', read: 1, dollars: 0.25, severities: {} },
    { kind: 'closing', read: 1, dollars: 0.25, severities: { high: 1, low: 1 } },
    { kind: 'closing', read: 2, dollars: 0.25, severities: {} },
  ])
  assert.equal(said.usage.full_checks, 1, 'a gate that ran a part is no full check')
  assert.equal(said.suite.length, 1, 'nor is its time one')
})

test("AC150o: the tally gives what each reviewer's first read and its later ones cost and raised, and the full checks' share of a build's minutes", () => {
  const w = world('ac150o-tally')
  const reads = {
    ST10: [
      { kind: 'general', read: 1, dollars: 2, severities: { high: 1, low: 2 } },
      { kind: 'closing', read: 1, dollars: 0.5, severities: { medium: 1 } },
      { kind: 'closing', read: 2, dollars: 0.25, severities: {} },
    ],
    ST11: [
      { kind: 'general', read: 1, dollars: 3, severities: { low: 1 } },
      { kind: 'closing', read: 1, dollars: 0.7, severities: {} },
      { kind: 'closing', read: 2, dollars: 0.25, severities: { high: 1 } },
      { kind: 'closing', read: 3, dollars: 0.5, severities: {} },
    ],
  }
  for (const [story, minutes] of [['ST10', 60], ['ST11', 40], ['ST12', 50]]) {
    build(w, story, `2026-12-0${story.slice(3)}T10:00:00Z`.replace('-00T', '-09T'), null, { minutes })
    const file = path.join(w.work, 'tmp/loop', story, 'report.json')
    const r = JSON.parse(fs.readFileSync(file, 'utf8'))
    if (reads[story]) r.review.reads = reads[story]
    r.usage.build_minutes = minutes
    r.suite = [{ commit: 'a'.repeat(40), wall_seconds: 300 }, { commit: 'b'.repeat(40), wall_seconds: 300 }]
    w.report(story, r)
  }
  const { out, text } = tallied(w)
  assert.ok(out.reads, 'the reads are measured')
  const of = (kind) => out.reads.reviewers.find((x) => x.kind === kind)
  assert.deepEqual(of('general'), { kind: 'general', first: { reads: 2, dollars: 5, severities: { high: 1, low: 3 } }, later: { reads: 0, dollars: 0, severities: {} } })
  assert.deepEqual(of('closing'), { kind: 'closing', first: { reads: 2, dollars: 1.2, severities: { medium: 1 } }, later: { reads: 3, dollars: 1, severities: { high: 1 } } })
  assert.deepEqual(out.reads.not_measured, ['ST12'], 'a report from before says none')
  // 30 minutes of full checks in 150.
  assert.deepEqual(out.reads.full_checks, { builds: 3, minutes: 30, of: 150, share: 0.2 })
  // What a check's run with late answers took is told apart from them.
  const file = path.join(w.work, 'tmp/loop/ST10/report.json')
  const r = JSON.parse(fs.readFileSync(file, 'utf8'))
  r.suite[0] = { ...r.suite[0], wall_seconds: 420, late: { seconds: 120, cpu: 170 } }
  w.report('ST10', r)
  const again = tallied(w)
  assert.deepEqual(again.out.reads.full_checks, { builds: 3, minutes: 30, of: 150, share: 0.2, late: 2 })
  lineOf(again.text, 'full checks', '30 of 150 build min', 'late answers', '2 min')
  lineOf(text, 'closing', 'first', '$1.20', '1 medium', 'later', '$1.00', '1 high')
  lineOf(text, 'full checks', '20%')
})

test('AC150o: health lists the open proposals by the saving each expects, the largest first', () => {
  const w = world('ac150o-health')
  const p = (id, state, change, measure = 'dollars') => ({ id, state, ...assessed(`proposal ${id}`, ['a.mjs']), expectations: [{ size: 'M', measure, change }, { size: 'S', measure, change: change / 2 }] })
  w.write('docs/design/proposals.json', JSON.stringify({ about: 'x', proposals: [p('P1', 'open', -0.5), p('P2', 'dropped', -9), p('P3', 'open', 1), p('P4', 'open', -2), p('P5', 'accepted', -8), p('P6', 'open', -7, 'minutes')] }))
  const done = w.loop('health', '--json')
  assert.equal(done.status, 0, done.err)
  assert.deepEqual((JSON.parse(done.out).open_proposals || []).map((x) => x.id), ['P4', 'P1', 'P6', 'P3'])
  const lines = done.err.split('\n').filter((l) => /\bP\d\b/.test(l))
  assert.deepEqual(lines.map((l) => /\bP\d\b/.exec(l)[0]), ['P4', 'P1', 'P6', 'P3'])
  assert.match(lines[0], /proposal P4/)
  assert.match(lines[0], /\$2/)
  assert.match(lines[2], /7 min/)
})
