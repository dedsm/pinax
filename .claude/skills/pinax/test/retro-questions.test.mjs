// The build loop's offline tests of the questions every retro answers beside the test suites' speed: what costs most for
// what it buys, in dollars and in minutes, and what in the product costs more to keep than to replace or drop.
// `scripts/dev test .claude/skills/pinax/test/retro-questions.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { test } from 'node:test'
import { ANSWERS, assessed, atBase, proposalsOf, proposer, series, world } from './harness.mjs'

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
