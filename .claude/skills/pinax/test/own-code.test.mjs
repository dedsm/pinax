// The build loop's offline tests of what is built of our own where a tool does the job: what the spec and the general
// reviewers are asked of it, and what the general reviewer names, and how often a retro looks back:
// `scripts/dev test .claude/skills/pinax/test/own-code.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, RERATING, briefOf, briefText, build, lineOf, reportOf, specDir, world } from './harness.mjs'
import { answering, claudeCalls } from './harness-claude.mjs'
import { sharedOf } from './harness-records.mjs'

const flat = (text) => text.replace(/\s+/g, ' ')
// The two briefs that ask it, each as its reviewer reads it.
const bothBriefs = (name) => {
  const w = world(`${name}-general`, { at: 'gated' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const s = world(`${name}-spec`)
  s.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  s.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  s.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(s.loop('gate').status, 0)
  assert.equal(s.loop('review', 'brief', 'spec').status, 0)
  return { general: flat(briefText(w.records, 'general')), spec: flat(fs.readFileSync(briefOf(specDir(s), 'spec'), 'utf8')) }
}
// What the general reviewer names of our own, and the rest of an answer that is recorded with it.
const OURS = { what: 'a parser of dates by hand', tool: 'the jiff crate', why: 'its record says it takes no week dates' }
const THEIRS = { what: 'a retry loop', tool: "git's own lock", why: 'no reason is given' }
const answerOf = (own) => ({ findings: [], ...RERATING, own })
const reviewsIn = (w) =>
  fs
    .readdirSync(w.records)
    .filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
    .flatMap((n) => JSON.parse(fs.readFileSync(path.join(w.records, n), 'utf8')).reviews)
    .filter((v) => v.kind === 'general')

test("ac170a: both briefs pass a tool turned down for a rare case only with a person's dated answer that names the case, in the decision record, and call it high without", () => {
  for (const [kind, said] of Object.entries(bothBriefs('ac170a'))) {
    const rule = /A tool, a library or a feature of either turned down for a rare case passes only with a person's answer[^.]*\.[^.]*\.[^.]*\./.exec(said)?.[0]
    assert.ok(rule, `the ${kind} reviewer is told what lets such an exception pass`)
    assert.match(rule, /names the case/, kind)
    assert.match(rule, /dated/, kind)
    assert.match(rule, /in the decision record/, kind)
    assert.match(rule, /[Ww]ithout it, it is a high finding/, kind)
    assert.match(rule, /record written with the change is not that answer/, kind)
    for (const [excuse] of said.matchAll(/unless the decision record[^.]*/g)) assert.match(excuse, /a rare case is no such reason without a person's answer/, `the ${kind} reviewer's older exemption gives way to it`)
  }
})

test('ac170b: both briefs ask what is there only for a case the use does not meet, each such thing a finding', () => {
  for (const [kind, said] of Object.entries(bothBriefs('ac170b'))) {
    assert.match(said, /what (?:in it |here )?is there only for a case the use does not meet \(AGENTS\.md, "Who it is for"\)[^.]*each such thing is a finding/, kind)
  }
})

test('AC210c: the spec reviewer asks of each story which commands would have two ways to go and who asked for the second, and the general one of each guard who meets its case and what it costs the rest', () => {
  const { general, spec } = bothBriefs('ac210c')
  assert.match(spec, /[Oo]f each story[^.]*which commands would have two ways to go[^.]*who asked for the second/)
  assert.match(general, /[Oo]f each check, guard and fallback the change adds or touches[^.]*who meets its case[^.]*what it costs each command that does not/)
})

test('ac170c: the general reviewer is asked for each thing of our own a tool does, with the tool and the reason, whether a record says it or not, or for the word that there is none', () => {
  const w = world('ac170c-asked', { at: 'gated' })
  answering(w.fake, 'general', [{ output: answerOf([OURS]) }])
  const done = w.loop('review', 'run', 'general')
  assert.equal(done.status, 0, done.out + done.err)
  const said = flat(briefText(w.records, 'general'))
  assert.match(said, /each thing the change adds of our own for a job a tool, a library or a feature of one does, with that tool and the reason it was not taken/)
  assert.match(said, /whether a decision record says it or not/)
  assert.match(said, /an empty list is your word that there is none/)
  assert.match(said, /```json \{"findings": [^`]*"own": \[\{"what": "[^"]+", "tool": "[^"]+", "why": "[^"]+"\}\][^`]*```/, 'the shape of its answer holds it, which one started by hand has alone')
  const argv = claudeCalls(w.fake).find((c) => c.kind === 'general').argv
  const schema = JSON.parse(argv[argv.indexOf('--json-schema') + 1])
  assert.ok(schema.required.includes('own'), 'its answer is held to it')
  assert.deepEqual([...schema.properties.own.items.required].sort(), ['tool', 'what', 'why'])
  assert.deepEqual(reviewsIn(w)[0].own, [OURS], 'recorded with its review')
  lineOf(done.out, OURS.what, OURS.tool, OURS.why)
})

test('ac170c: an answer that names neither such a thing nor that there is none, or one with no tool or no reason, is not recorded', () => {
  const w = world('ac170c-refused', { at: 'gated' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = briefOf(w.records, 'general')
  const { own: _, ...without } = answerOf([])
  const answers = [without, answerOf('none that I saw'), answerOf(null), ...['what', 'tool', 'why'].flatMap((k) => [answerOf([OURS, { ...THEIRS, [k]: ' ' }]), answerOf([OURS, { ...THEIRS, [k]: undefined }])])]
  answers.forEach((answer, i) => {
    w.reviewerSaying(`g${i}`, file, `Checked.\n\`\`\`json\n${JSON.stringify(answer)}\n\`\`\``)
    const refused = w.loop('review', 'record', 'general', `g${i}`)
    assert.equal(refused.status, 1, `${JSON.stringify(answer)}: ${refused.out}${refused.err}`)
    assert.match(refused.out + refused.err, /of our own/, 'and it says what is missing')
  })
  answering(w.fake, 'general', [{ output: answerOf([{ ...OURS, tool: ' ' }]) }, { output: without }])
  const run = w.loop('review', 'run', 'general')
  assert.equal(run.status, 1, run.out + run.err)
  assert.match(run.out + run.err, /nothing recorded[^\n]*of our own/, 'the loop holds its own runs to it too')
  assert.deepEqual(reviewsIn(w), [], 'nothing recorded')
  w.reviewerSaying('last', file, `Checked.\n\`\`\`json\n${JSON.stringify(answerOf([]))}\n\`\`\``)
  const none = w.loop('review', 'record', 'general', 'last', '--json')
  assert.equal(none.status, 0, none.out + none.err)
  assert.deepEqual(JSON.parse(none.out).own, [], 'and told in its JSON')
  assert.deepEqual(reviewsIn(w).map((v) => v.own), [[]], 'the word that there is none is recorded')
})

test("ac170c: the report lists what the general reviewer named, or says it named nothing, and says neither of a build it did not read", () => {
  const w = world('ac170c-report', { at: 'gated' })
  const reported = () => {
    const done = w.loop('report', '--status', 'stopped')
    assert.equal(done.status, 0, done.out + done.err)
    return { out: done.out, own: JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).review.own }
  }
  answering(w.fake, 'general', [{ output: answerOf([]) }, { output: answerOf([OURS, THEIRS]) }])
  const read = () => {
    const done = w.loop('review', 'run', 'general')
    assert.equal(done.status, 0, done.out + done.err)
  }
  read()
  lineOf(reported().out, 'of our own', 'none')
  assert.deepEqual(reported().own, [])
  // Read again at a later commit, and one more made since: the latest reading's, wherever HEAD is.
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): one')
  read()
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    2\n}\n' }, 'fix(new): two')
  const listed = reported()
  for (const x of [OURS, THEIRS]) lineOf(listed.out, x.what, x.tool, x.why)
  assert.deepEqual(listed.own, [OURS, THEIRS])
  const unread = world('ac170c-unread', { at: 'tested' })
  const done = unread.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.out + done.err)
  assert.doesNotMatch(done.out, /of our own/, 'no general review yet')
  assert.equal(JSON.parse(fs.readFileSync(path.join(unread.records, 'report.json'), 'utf8')).review.own, null, 'and its record says neither')
})

// A retro held at a time, with the crossings it saw.
const heldRetro = (w, at, crossed) => {
  fs.mkdirSync(sharedOf(w), { recursive: true })
  fs.appendFileSync(path.join(sharedOf(w), 'retros.jsonl'), `${JSON.stringify({ at, landed: 0, crossed, proposals: [], agent: `held-${at}` })}\n`)
}
const healthOf = (w) => {
  const done = w.loop('health', '--json')
  assert.equal(done.status, 0, done.err)
  return { ...JSON.parse(done.out).retro, text: done.err }
}

test('ac170d: a retro is due from the tenth build landed since the last one on, and at none before it', () => {
  const w = world('ac170d-ten')
  heldRetro(w, '2026-12-01T09:00:00.000Z', [])
  for (let i = 1; i <= 11; i++) {
    const at = `2026-12-01T${9 + i}:00:00Z`
    w.report(`ST${100 + i}`, reportOf(`ST${100 + i}`, { dollars: 1, start: at, end: at, at }))
    if (![5, 9, 10, 11].includes(i)) continue
    const { due, why, text } = healthOf(w)
    assert.equal(due, i >= 10, `${i} landed`)
    assert.equal(why, `${i} landed since the last retro, one every 10`)
    if (due) lineOf(text, 'retro due', why)
  }
})

test('ac170d: a measure that newly crosses its threshold makes one due at once, and one the last retro saw does not', () => {
  const w = world('ac170d-crossed')
  heldRetro(w, '2026-12-01T09:00:00.000Z', [])
  for (let i = 1; i <= 5; i++) build(w, `ST${100 + i}`, `2026-12-01T1${i}:00:00Z`, null, { risk: 'medium', dollars: 100, minutes: 10 })
  const crossed = healthOf(w)
  assert.equal(crossed.landed_since, 5)
  assert.equal(crossed.due, true, crossed.why)
  assert.match(crossed.why, /^crossed: M medium dollars/)
  heldRetro(w, '2026-12-01T15:30:00.000Z', crossed.why.replace(/^crossed: /, '').split(', '))
  assert.equal(healthOf(w).due, false, 'the last retro saw it')
})
