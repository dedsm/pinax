// The build loop's offline tests of review: `scripts/dev test .claude/skills/pinax/test/review.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, EPIC, RERATING, world, RED, TABLE, briefOf, reviewBy, nextOf, specDir, declaring, builtToGate, briefText } from './harness.mjs'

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
  const w = world('review-malformed')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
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

test('the general reviewer is given the declared calls and the facts, and review record refuses its review without a re-rating', () => {
  const w = world('rerate-brief', { declaration: TABLE })
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'scripts/check.d/more': '#!/bin/sh\n' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = fs.readFileSync(briefOf(w.records, 'general'), 'utf8')
  assert.match(said, /one small behaviour in one crate/, "the size's reason")
  assert.match(said, /it adds one function and publishes nothing/, "the risk's reason")
  assert.match(said, /the sandbox, the dev commands or CI \(medium\)/, "the risk the diff's paths trigger")
  assert.match(said, /\d+ lines, code and tests together/, 'the lines measured')
  assert.match(said, /contexts the diff reaches: [^\n]*New things/, 'the contexts the diff reaches')
  assert.match(said, /"risk_reason"/, 'its answer holds the re-rating')
  const before = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
  w.reviewer('g0', briefOf(w.records, 'general'), [], null)
  const bare = w.loop('review', 'record', 'general', 'g0')
  assert.equal(bare.status, 1, bare.out + bare.err)
  assert.match(bare.out + bare.err, /re-rating/)
  assert.deepEqual(fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)), before, 'nothing recorded')
  w.reviewer('g1', briefOf(w.records, 'general'), [], { ...RERATING, risk_reason: ' ' })
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 1, 'a re-rating needs each reason')
  w.reviewer('g2', briefOf(w.records, 'general'), [])
  const recorded = w.loop('review', 'record', 'general', 'g2')
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
  assert.match(recorded.out, /re-rated: size S/)
  assert.match(recorded.out, /risk now: medium/, 'the re-rating held at its floor, the diff')
  assert.equal(nextOf(w).step, 'push', 'no security reviewer at medium')
})

test('after the code the risk is the highest re-rating, at its floors: the security reviewer and the reviewer of the fixes follow it', () => {
  // Re-rated higher: the security reviewer, then the reviewer of the fixes.
  const up = world('rerate-up')
  builtToGate(up)
  assert.equal(up.loop('review', 'brief', 'general').status, 0)
  up.reviewer('g1', briefOf(up.records, 'general'), [{ severity: 'low', title: 'a nit', where: 'x:1', why: 'y' }], { ...RERATING, risk: 'high', risk_reason: 'it reaches the commit path after all' })
  assert.equal(up.loop('review', 'record', 'general', 'g1').status, 0)
  let next = nextOf(up)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)
  reviewBy(up, up.records, 'security', 's1')
  const fix = up.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the nit')
  assert.equal(up.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(up.loop('gate').status, 0)
  next = nextOf(up)
  assert.equal(next.step, 'review-fix', next.why)

  // Several general reviews: the highest re-rating counts, a later lower one taking nothing away.
  const many = world('rerate-many')
  builtToGate(many)
  assert.equal(many.loop('review', 'brief', 'general').status, 0)
  many.reviewer('g1', briefOf(many.records, 'general'), [], { ...RERATING, risk: 'high', risk_reason: 'it reaches the commit path after all' })
  assert.equal(many.loop('review', 'record', 'general', 'g1').status, 0)
  many.reviewer('g2', briefOf(many.records, 'general'), [], { ...RERATING, risk: 'low' })
  const later = many.loop('review', 'record', 'general', 'g2')
  assert.equal(later.status, 0, later.out + later.err)
  assert.match(later.out, /risk now: high/)
  next = nextOf(many)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)

  // Re-rated low, a spec's own Risk: high. under it: the spec holds it there.
  const spec = world('rerate-spec', { story: { done_when: '`scripts/dev test tests/tests/a.rs && scripts/dev check`. Risk: high.', spec_risk: 'high' } })
  builtToGate(spec)
  reviewBy(spec, spec.records, 'general', 'g1')
  next = nextOf(spec)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)

  // Declared high above every path its diff triggers, and re-rated medium (ST76's case: declared high so the security
  // reviewer would read the harness's link): the declared risk is a floor, and the security reviewer is still due.
  const down = world('rerate-down', { story: declaring('high: the security reviewer should read the harness\'s link') })
  builtToGate(down)
  assert.equal(down.loop('review', 'brief', 'general').status, 0)
  down.reviewer('g1', briefOf(down.records, 'general'), [], { ...RERATING, risk: 'medium', risk_reason: 'it adds a link and nothing else' })
  const held = down.loop('review', 'record', 'general', 'g1')
  assert.equal(held.status, 0, held.out + held.err)
  assert.match(held.out, /risk now: high, the highest re-rating, medium, held at its floor \([^)]*the declared high\)/)
  next = nextOf(down)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)

  // Re-rated low, its floor high: the diff's paths hold it there.
  const floor = world('rerate-floor')
  builtToGate(floor, { 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n' })
  reviewBy(floor, floor.records, 'general', 'g1')
  next = nextOf(floor)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)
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

test('the general reviewer is asked for its re-rating flat beside its findings, and the flat and the nested forms both record', () => {
  const w = world('rerate-flat')
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = briefText(w.records, 'general')
  assert.match(said, /^\{"findings": \[.*\], "size": "XS\|S\|M\|past M", "size_reason": [^\n]*"risk": "low\|medium\|high", "risk_reason": [^\n]*\}$/m, 'the re-rating flat beside the findings')
  assert.doesNotMatch(said, /"rerating"/, 'not nested')
  const file = briefOf(w.records, 'general')
  w.reviewerSaying('g1', file, `Checked.\n\`\`\`json\n${JSON.stringify({ findings: [], ...RERATING, risk: 'medium' })}\n\`\`\``)
  const flat = w.loop('review', 'record', 'general', 'g1')
  assert.equal(flat.status, 0, flat.out + flat.err)
  assert.match(flat.out, /re-rated: size S \(one function in one crate, as predicted\); risk medium/)
  w.reviewer('g2', file, [], RERATING)
  const nested = w.loop('review', 'record', 'general', 'g2')
  assert.equal(nested.status, 0, nested.out + nested.err)
  assert.match(nested.out, /re-rated: size S/)
})

test('review record tells a block that does not parse, with the parser\'s message, from a missing one', () => {
  const w = world('review-unparsed')
  builtToGate(w)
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
  const w = world('unnamed-published', { declaration: TABLE })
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

test("the general and the spec reviewers each ask what a tool, the standard library or a maintained crate already does, a port of brain's internals where one does a finding", () => {
  const question = /what here does a tool, the standard library or a maintained crate already do\?/
  const w = world('tools-general')
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const general = briefText(w.records, 'general').replace(/\s+/g, ' ')
  assert.match(general, question)
  assert.match(general, /port of brain's internals[^.]*finding/, 'the general reviewer names such a port in the diff as a finding')

  const s = world('tools-spec')
  s.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  s.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  s.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(s.loop('gate').status, 0)
  assert.equal(s.loop('review', 'brief', 'spec').status, 0)
  const spec = fs.readFileSync(briefOf(specDir(s), 'spec'), 'utf8').replace(/\s+/g, ' ')
  assert.match(spec, question)
  assert.match(spec, /story that asks for a port of brain's internals[^.]*finding/, 'the spec reviewer names a story asking for such a port as a finding')
})

test('a review recorded again numbers its new findings from the highest id recorded: no id repeats, and an answer reaches its own finding', () => {
  const w = world('review-ids')
  builtToGate(w)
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
