// The build loop's offline tests of the tests of the browser a sent story adds or changes, each run many times beside its
// reviewers, so that one that fails now and then is met before it lands: `scripts/dev test
// .claude/skills/pinax/test/repeat.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { junit, nextOf, world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { FIXED, begun, reportOf, started } from './harness-ci.mjs'

const DAY = 'tests/tests/web_day.rs'
const PAGE = 'tests/tests/browser.rs'
const SITE = 'tests/tests/site.rs'
const round = { config: (c) => Object.assign(c.ci, { timeout: 60, poll: 1 }), at: 'gated' }
const fn = (name, body = 'let day = 1;') => `#[test]\nfn ${name}() {\n    ${body}\n}\n`
const file = (...fns) => fns.join('\n')
const base = { [DAY]: file(fn('ac2_kept'), fn('ac3_changed'), fn('ac8_gone')), [PAGE]: file(fn('ac4_opens'), fn('ac7_shuts')) }
const code = { ...FIXED, [DAY]: file(fn('ac2_kept'), fn('ac3_changed', 'let day = 2;'), fn('ac5_added')), 'tests/tests/b.rs': fn('ac9_other') }
const [CHANGED, ADDED] = [`${DAY}::ac3_changed`, `${DAY}::ac5_added`]
const merged = (w) => fs.existsSync(path.join(w.fake, 'pr-merged'))
const repeats = (w) => fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').split('\n').filter((c) => c.startsWith('test ') && c.includes('--repeat'))
const namedIn = (call) => call.split(' ').filter((p) => p.startsWith('tests/')).sort()
// A run of each test twenty times, those named failing in as many of them as given.
const twenty = (tests, failing = {}) =>
  junit(tests.flatMap((t) => Array.from({ length: 20 }, (_, i) => [t.replace(/^tests\/tests\/(\w+)\.rs/, '$1'), i < (failing[t] || 0) ? 'left: 1' : null])))
const sent = (w, status) => {
  const done = w.loop('send')
  assert.equal(done.status, status, done.out + done.err)
  return done.out
}

test('AC201a: once a story is sent, each test of the browser it adds or changes, and no other, is run 20 times beside its reviewers, and the report says how long that took', async () => {
  const more = { [PAGE]: file(fn('ac4_opens', 'let page = 2;'), fn('ac7_shuts')), [SITE]: fn('ac6_site') }
  const all = [`${PAGE}::ac4_opens`, `${SITE}::ac6_site`, CHANGED, ADDED]
  const w = world('ac201a-runs', { ...round, base, code: { ...code, ...more } })
  assert.deepEqual(repeats(w), [], 'none before it is sent')
  w.answers({ 'repeat.xml': twenty(all), 'hold-general': '', 'hold-repeat': '' })
  const going = begun(w, 'send')
  await going.until(() => started(w).includes('general') && fs.existsSync(path.join(w.fake, 'repeat-began')), 'the tests run while the reviewer reads')
  fs.rmSync(path.join(w.fake, 'hold-general'))
  await going.until(() => /general reviewer found nothing/.test(going.said()), 'the reviewer')
  assert.ok(!merged(w), 'the tests still run')
  fs.rmSync(path.join(w.fake, 'hold-repeat'))
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  assert.ok(merged(w))
  assert.deepEqual(repeats(w).map((c) => [/--repeat (\d+)/.exec(c)[1], namedIn(c)]), [['20', all]], 'once, in one run, and none the story deletes')
  const done = w.loop('report', '--status', 'landed')
  assert.equal(done.status, 0, done.err)
  const { repeated } = reportOf(w)
  assert.deepEqual([repeated.times, [...repeated.tests].sort()], [20, all])
  assert.ok(repeated.seconds > 0, JSON.stringify(repeated))
  assert.match(done.out, /4 tests of the browser run 20 times each, in [\d.]+ s/)
})

test('AC201a: one that fails once stops the landing, named with how often it failed, and only it is run again once it is mended', () => {
  const w = world('ac201a-fails', { ...round, base, code })
  w.answers({ 'repeat.xml': twenty([CHANGED, ADDED], { [ADDED]: 1 }), 'repeat.exit': '100' })
  const out = sent(w, 1)
  assert.match(out.slice(out.indexOf('to answer')), new RegExp(`${ADDED}[^\\n]*failed 1 of 20`))
  assert.ok(!out.includes(`${CHANGED} failed`), out)
  assert.ok(!merged(w))
  const next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, /ac5_added[^;]*1 of 20/)
  assert.notEqual(w.loop('land').status, 0)
  assert.equal(repeats(w).length, 1, 'nothing runs it again by itself')
  w.commit({ [DAY]: file(fn('ac2_kept'), fn('ac3_changed', 'let day = 2;'), fn('ac5_added', 'let waited = 1;')) }, 'test(new): it waits')
  gateNext(w)
  w.answers({ 'repeat.xml': twenty([ADDED]), 'repeat.exit': '0' })
  sent(w, 0)
  assert.ok(merged(w))
  assert.deepEqual(repeats(w).map(namedIn), [[CHANGED, ADDED], [ADDED]], 'one that passed all its runs and is as it was is not run again')
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.deepEqual(reportOf(w).repeated.failed, [{ test: ADDED, failed: 1, of: 20 }])
})

test('AC201a: one mended in the code it checks, its own words as they were, is run again, and what it does then decides', () => {
  const w = world('ac201a-code', { ...round, base, code })
  w.answers({ 'repeat.xml': twenty([CHANGED, ADDED], { [ADDED]: 1 }), 'repeat.exit': '100' })
  sent(w, 1)
  const mends = (lib) => {
    w.commit({ 'crates/pinax-new/src/lib.rs': lib }, 'fix(new): it waits')
    gateNext(w)
  }
  mends('pub fn waits() {}\n')
  w.answers({ 'repeat.xml': twenty([ADDED], { [ADDED]: 2 }) })
  assert.match(sent(w, 1), new RegExp(`${ADDED}[^\\n]*failed 2 of 20`))
  assert.ok(!merged(w), 'a new commit alone clears nothing')
  mends('pub fn waits() {}\npub fn longer() {}\n')
  w.answers({ 'repeat.xml': twenty([ADDED]), 'repeat.exit': '0' })
  sent(w, 0)
  assert.ok(merged(w))
  assert.deepEqual(repeats(w).map(namedIn), [[CHANGED, ADDED], [ADDED], [ADDED]])
})

test('AC201a: a run that says nothing of its tests, or not of each, lands nothing, however it ends', () => {
  for (const [name, answers, says] of [
    ['unbuilt', { 'repeat.exit': '101', 'repeat.out': 'error: could not compile `pinax-spec`\n' }, /could not compile/],
    ['none', { 'repeat.exit': '0' }, new RegExp(ADDED)],
    ['some', { 'repeat.exit': '0', 'repeat.xml': twenty([CHANGED]) }, new RegExp(ADDED)],
  ]) {
    const w = world(`ac201a-${name}`, { ...round, base, code })
    w.answers(answers)
    const out = sent(w, 1)
    assert.match(out.slice(out.indexOf('to answer')), says, name)
    assert.ok(!merged(w), name)
  }
})

test('AC201a: a story that adds or changes none runs nothing, and its report says so', () => {
  const w = world('ac201a-none', { ...round, base, code: { ...FIXED, 'tests/tests/b.rs': fn('ac9_other'), [DAY]: file(fn('ac3_changed'), 'const DAY: u8 = 1;\n\nfn helper() {}\n', fn('ac2_kept')) } })
  // Moved, one deleted, and what is no test put between two: none added, none changed.
  sent(w, 0)
  assert.ok(merged(w))
  assert.deepEqual(repeats(w), [])
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.deepEqual(reportOf(w).repeated, { times: 20, tests: [], failed: [], seconds: 0 })
})

test('AC201a: what the tests said of a checkout that changed while they ran is no answer of the head that was sent', async () => {
  const w = world('ac201a-moved', { ...round, base, code, at: 'pushed' })
  w.answers({ 'repeat.xml': twenty([CHANGED, ADDED]), 'hold-repeat': '' })
  const going = begun(w, 'repeat')
  await going.until(() => fs.existsSync(path.join(w.fake, 'repeat-began')), 'the tests run')
  w.write(DAY, file(fn('ac3_changed', 'let day = 9;')))
  fs.rmSync(path.join(w.fake, 'hold-repeat'))
  const { status, out } = await going.ended
  assert.equal(status, 1, out)
  assert.match(out, /nothing recorded/)
  assert.ok(!fs.existsSync(path.join(w.records, 'repeats.json')))
})

test('AC201a: a test in a module of its file, and one whose text holds a brace that ends no function, are told changed too', () => {
  const inside = (body) => `mod more {\n    #[test]\n    fn ac7_inside() {\n        ${body}\n    }\n}\n`
  const braced = (last) => `#[test]\nfn ac6_braced() {\n    let css = r"\na {\n}\n";\n    ${last}\n}\n`
  const at = (n) => ({ [DAY]: file(fn('ac2_kept'), braced(`let day = ${n};`), inside(`let day = ${n};`)) })
  const w = world('ac201a-shapes', { ...round, base: at(1), code: { ...FIXED, ...at(2) } })
  sent(w, 1)
  assert.deepEqual(repeats(w).map(namedIn), [[`${DAY}::ac6_braced`, `${DAY}::more::ac7_inside`]])
})
