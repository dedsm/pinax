// The build loop's offline tests of review: `scripts/dev test .claude/skills/pinax/test/review.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, EPIC, world, RED, TABLE, briefOf, specDir, builtToGate, briefText } from './harness.mjs'

test("the spec reviewer judges slicing by the epic format's Slicing", () => {
  const w = world('spec-slicing')
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  const made = w.loop('review', 'brief', 'spec')
  assert.equal(made.status, 0, made.err)
  const dir = fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-'))
  const file = fs.readdirSync(path.join(w.work, 'tmp', 'loop', dir)).find((n) => /^review-brief-spec-[0-9a-f]{12}\.md$/.test(n))
  const said = fs.readFileSync(path.join(w.work, 'tmp', 'loop', dir, file), 'utf8')
  assert.match(said, /"Slicing"/)
  assert.match(said, /vertical slice/)
  assert.match(said, /names no crate's internals/)
})

test('review record refuses a finding with no title or an unknown severity, records nothing and asks again', () => {
  const w = world('review-malformed', { at: 'proven' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  const before = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)).map((n) => fs.readFileSync(path.join(w.records, n), 'utf8'))
  const tryWith = (id, findings) => {
    w.reviewer(id, path.join(w.records, file), findings)
    return w.loop('review', 'record', 'general', id)
  }
  for (const [id, finding, said] of [
    ['b1', { severity: 'blocker', title: 'a thing', where: 'x:1', why: 'y' }, /blocker/],
    ['b2', { title: 'a thing', where: 'x:1', why: 'y' }, /severity/],
    ['b3', { severity: 'high', title: '  ', where: 'x:1', why: 'y' }, /title/],
  ]) {
    const recorded = tryWith(id, [{ severity: 'low', title: 'fine', where: 'x:2', why: 'z' }, finding])
    assert.equal(recorded.status, 1, recorded.out + recorded.err)
    assert.match(recorded.out + recorded.err, said)
    assert.match(recorded.out + recorded.err, /again/)
    const after = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)).map((n) => fs.readFileSync(path.join(w.records, n), 'utf8'))
    assert.deepEqual(after, before, 'nothing of it is recorded')
  }
  const fine = tryWith('b4', [{ severity: 'High', title: 'a thing', where: 'x:1', why: 'y' }])
  assert.equal(fine.status, 0, fine.out + fine.err)
  assert.match(fine.out, /\(high\) a thing/)
})

test("the spec reviewer judges each story's size and risk and their reasons against the epics index", () => {
  const w = world('spec-calls')
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'spec').status, 0)
  const said = fs.readFileSync(briefOf(specDir(w), 'spec'), 'utf8')
  assert.match(said, /size and (?:its|their) risk/)
  assert.match(said, /reason/)
  assert.match(said, /docs\/design\/epics\/index\.md/)
})

test('review record tells a block that does not parse, with the parser\'s message, from a missing one', () => {
  const w = world('review-unparsed', { at: 'gated' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = briefOf(w.records, 'general')
  const before = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
  // The nested re-rating closed in the wrong place, as ST11's general reviewer wrote it.
  const broken = '{"findings": [], "rerating": {"size": "S", "size_reason": "x"}, "risk": "low", "risk_reason": "y"}}'
  let message = ''
  try {
    JSON.parse(broken)
  } catch (e) {
    message = e.message
  }
  assert.ok(message, 'the block does not parse')
  w.reviewerSaying('g1', file, `Checked.\n\`\`\`json\n${broken}\n\`\`\``)
  const bad = w.loop('review', 'record', 'general', 'g1')
  assert.equal(bad.status, 1, bad.out + bad.err)
  assert.match(bad.out + bad.err, /does not parse/)
  assert.ok((bad.out + bad.err).includes(message), `the parser's message: ${bad.out + bad.err}`)
  assert.doesNotMatch(bad.out + bad.err, /no findings block/)
  w.reviewerSaying('g2', file, 'Checked, and nothing to say.')
  const missing = w.loop('review', 'record', 'general', 'g2')
  assert.equal(missing.status, 1, missing.out + missing.err)
  assert.match(missing.out + missing.err, /no findings block/)
  assert.doesNotMatch(missing.out + missing.err, /does not parse/)
  assert.deepEqual(fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)), before, 'nothing recorded')
})

test("the general reviewer's brief lists each changed file of a context with published parts that no part of it names", () => {
  const w = world('unnamed-published', { at: 'tested', declaration: TABLE })
  builtToGate(w, {
    'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n',
    'crates/pinax-new/src/wire.rs': 'pub struct Wire;\n',
    'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() -> u8 { 1 }\n',
  })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = briefText(w.records, 'general')
  const line = said.split('\n').find((l) => /no part of it names/.test(l))
  assert.ok(line, 'a line names the files no published part names')
  assert.match(line, /`crates\/pinax-new\/src\/lib\.rs` \(New things\)/)
  assert.doesNotMatch(line, /wire\.rs/, 'a file a part names is not listed')
  assert.doesNotMatch(line, /pinax-kernel/, 'a context with no published parts is not listed')
  assert.match(line, /rule 7/)
})

test('AGENTS.md rule 1 and D-005 say naming a file in a published part is rule 7\'s bookkeeping, and the map still takes a decision record', () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const rule = read('AGENTS.md').split(/^1\. \*\*Contexts own facts\.\*\*/m)[1].split(/^2\. /m)[0].replace(/\s+/g, ' ')
  assert.match(rule, /published part/)
  assert.match(rule, /rule 7's bookkeeping/)
  assert.match(rule, /the story whose finding asks for it/)
  assert.match(rule, /`owns`, `reads` and `uses`/)
  assert.match(rule, /decision record/)
  assert.match(rule, /second reviewer/)
  const d005 = read('docs/design/decisions/d-005-published-parts-in-the-declaration.md').replace(/\s+/g, ' ')
  // A decision record keeps the words it was written in (D-012).
  assert.match(d005, /## Amended \(E64\)/)
  assert.match(d005, /rule 7's bookkeeping/)
  const skill = read('.claude/skills/pinax/skills/feat/SKILL.md').replace(/\s+/g, ' ')
  assert.match(skill, /decision record/)
  assert.match(skill, /architecture reviewer again/)
  assert.match(read('.claude/skills/pinax/skills/review/SKILL.md').replace(/\s+/g, ' '), /architecture reviewer again/)
  assert.match(read('.claude/skills/pinax/README.md').replace(/\s+/g, ' '), /flat beside its findings/)
})

test("the general and the spec reviewers each ask what a tool, the standard library or a maintained crate already does, a hand-written one where one does a finding", () => {
  const question = /what here does a tool, the standard library or a maintained crate already do\?/
  const w = world('tools-general', { at: 'gated' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const general = briefText(w.records, 'general').replace(/\s+/g, ' ')
  assert.match(general, question)
  assert.match(general, /Code the diff adds that git, git-crypt, gpg, dstask, the standard library[^.]*already does[^.]*is a finding/, 'the general reviewer names such code in the diff as a finding')

  const s = world('tools-spec')
  s.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  s.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  s.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(s.loop('gate').status, 0)
  assert.equal(s.loop('review', 'brief', 'spec').status, 0)
  const spec = fs.readFileSync(briefOf(specDir(s), 'spec'), 'utf8').replace(/\s+/g, ' ')
  assert.match(spec, question)
  assert.doesNotMatch(spec, /brain/i, 'the spec reviewer is told of no brain (AC119d)')
  assert.match(spec, /story that asks for code of our own where git, git-crypt[^.]*does the job is a finding/, 'the spec reviewer names a story asking for such code as a finding')
})

test('a review recorded again numbers its new findings from the highest id recorded: no id repeats, and an answer reaches its own finding', () => {
  const w = world('review-ids', { at: 'gated' })
  const f = (title) => ({ severity: 'low', title, where: 'crates/pinax-new/src/lib.rs:1', why: 'why' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const general = briefOf(w.records, 'general')
  w.reviewer('g1', general, [f('first'), f('second')])
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 0)
  // The same reviewer recorded again, as ST22's builder did to get past a parse: its findings replace its own.
  const again = w.loop('review', 'record', 'general', 'g1')
  assert.equal(again.status, 0, again.out + again.err)
  w.reviewer('g2', general, [f('third')])
  assert.equal(w.loop('review', 'record', 'general', 'g2').status, 0)
  const records = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)).map((n) => JSON.parse(fs.readFileSync(path.join(w.records, n), 'utf8')))
  const ids = records.flatMap((r) => r.reviews.flatMap((v) => v.findings.map((x) => [x.id, x.title])))
  assert.equal(new Set(ids.map(([id]) => id)).size, ids.length, `no id repeats: ${JSON.stringify(ids)}`)
  const third = ids.find(([, title]) => title === 'third')[0]
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the third')
  assert.equal(w.loop('review', 'answer', third, '--fixed', fix).status, 0)
  const after = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)).flatMap((n) => JSON.parse(fs.readFileSync(path.join(w.records, n), 'utf8')).reviews.flatMap((v) => v.findings))
  assert.deepEqual(after.filter((x) => x.answer).map((x) => x.title), ['third'], 'the answer reached its own finding alone')
})

test('ac186g: the general reviewer is asked whether a page of the site now says something untrue, one the change leaves alone too', () => {
  const w = world('ac186g-site', { at: 'gated' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = briefText(w.records, 'general').replace(/\s+/g, ' ')
  assert.match(said, /pages under site\/src\/content\/docs\/ that name what the change alters for a person, the ones it leaves alone too, and ask whether a page now says something untrue/)
})
