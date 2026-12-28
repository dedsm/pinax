// The build loop's offline tests of what the gate asks of the epics in a change to the specs alone (ST124): no problem
// the epic reader did not have with the base, in any epic. The reader's own answers are tested in tests/tests/story.rs.
// `scripts/dev test .claude/skills/pinax/test/spec-gate.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, reviewBy, specDir } from './harness.mjs'
import { claudeCalls } from './harness-claude.mjs'
import { LANE, fast, remoteRev } from './harness-ci.mjs'

// Each problem its epic, its words and its key, which stays the same when the words go on to list what changes elsewhere.
const problems = (...list) => ({ problems: list.map(([epic, problem, key = problem]) => ({ path: `docs/design/epics/${epic.toLowerCase()}-x.md`, epic, key, problem })) })
const HOW_TO = ['EP7', 'story ST70 says how to build it: its section holds `crates/`']
const HELD = [['EP7', 'story ST71 is also held by EP8'], ['EP8', 'story ST71 is also held by EP7']]
const OLD = ['EP3', 'story ST30 names a context not held: it holds A; B', 'story ST30 names a context not held']
const OLD_BEFORE = [OLD[0], 'story ST30 names a context not held: it holds A', OLD[2]]
const NEW = ['EP3', 'story ST31 has no Done when']
const specWorld = (name, answers, options) => {
  const w = world(name, options)
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  w.answers(answers)
  return w
}
// Why the gate refused, as next says it after the gate's own lines.
const whyOf = (gate) => /^spec-[0-9a-f]+: fix: (.*)$/m.exec(gate.out)?.[1] || ''
const said = (out, [epic, problem]) => out.split('\n').find((l) => l.includes(epic) && l.includes(problem))

test('ac124f: the gate refuses a change to the specs alone that gives any epic a problem the base has not, naming both, before any review', () => {
  // The base's epics have none; the change gives an epic it does not touch a how-to, and two epics one story id.
  const w = specWorld('ac124f-refused', { 'epic-problems.json': problems(HOW_TO, ...HELD), 'epic-problems-at.json': problems() })
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  for (const p of [HOW_TO, ...HELD]) assert.ok(said(gate.out, p), `${p.join(': ')} named: ${gate.out}`)
  // Its last lines, what next says after it: the change goes back to its author.
  assert.match(gate.out, /^spec-[0-9a-f]+: fix: .*the change gives an epic a problem the base has not/m)
  assert.equal(w.loop('review', 'run').status, 2, 'no reviewer is due')
  assert.deepEqual(claudeCalls(w.fake), [], 'none was started')
  assert.equal(w.loop('ready').status, 1)
  // The base the change left is what the reader is asked of beside HEAD.
  const calls = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').split('\n')
  assert.ok(calls.includes(`epic problems --at ${w.sh(['git', 'merge-base', 'HEAD', 'origin/main'])}`), calls.join('; '))
})

test('AC210e: a change to the specs alone whose decision record takes a number the base holds is refused before anything long runs', () => {
  const w = world('ac210e-spec')
  const [mine, theirs] = ['d-013-the-other-lane', 'd-013-one-lane'].map((n) => `docs/design/decisions/${n}.md`)
  w.land({ [theirs]: '# D-013: One lane\n' }, 'docs(decisions): D-013')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'reset', '-q', '--hard', 'origin/main'])
  w.write(mine, '# D-013: The other lane\n')
  w.sh(['git', 'add', mine])
  w.sh(['git', 'commit', '-q', '-m', 'docs(decisions): the other lane', '-m', 'Why.'])
  fs.rmSync(path.join(w.fake, 'calls'), { force: true })
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  assert.ok(gate.out.split('\n').some((l) => l.includes(mine) && l.includes(theirs)), gate.out)
  assert.ok(!fs.existsSync(path.join(w.fake, 'calls')), 'the launcher was asked nothing')
})

test('ac124f: a problem already on the base, in other words or not, is named and refuses nothing: the change goes out, and one it adds beside it is refused alone', () => {
  const w = specWorld('ac124f-standing', { 'epic-problems.json': problems(OLD), 'epic-problems-at.json': problems(OLD_BEFORE) }, fast)
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.ok(said(gate.out, OLD), `the standing problem is named: ${gate.out}`)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  // Another change lands before it, with a story of an id this one adds: GitHub rebases this one, its CI passes, and it is
  // still not merged, the rebased head's epics asked of the base it now sits on, whether ci or land met that head first.
  assert.equal(w.loop('ci').status, 0)
  const id = path.basename(specDir(w))
  const refusedOn = (rebase) => {
    rebase()
    const [main, head] = [remoteRev(w, 'main'), remoteRev(w, `refs/heads/story/${id}`)]
    w.answers({ [`epic-problems-${main}.json`]: problems(OLD), [`epic-problems-${head}.json`]: problems(OLD, ...HELD) })
    assert.equal(w.loop('ci').status, 0)
    const land = w.loop('land')
    assert.equal(land.status, 1, land.out + land.err)
    for (const p of HELD) assert.ok(said(land.out, p), `${p.join(': ')} named: ${land.out}`)
    assert.match(land.out, /git rebase origin\/main/)
    assert.equal(remoteRev(w, 'main'), main, 'nothing merged')
  }
  refusedOn(() => {
    w.land(LANE, 'docs(epics): a story of the same id')
    w.sh(['gh', 'pr', 'update-branch', '5', '--rebase'])
  })
  refusedOn(() => {
    w.land({ 'crates/pinax-kernel/src/more.rs': 'pub fn more() {}\n' }, 'feat(kernel): a third lane')
    assert.match(w.loop('land').out, /GitHub rebased it/)
  })

  const more = specWorld('ac124f-beside', { 'epic-problems.json': problems(OLD, HOW_TO), 'epic-problems-at.json': problems(OLD) })
  const refused = more.loop('gate')
  assert.equal(refused.status, 1)
  const why = whyOf(refused)
  assert.ok(why.includes(HOW_TO[1]), why)
  assert.ok(!why.includes(OLD[1]), `the base's own refuses nothing: ${why}`)
})

test('ac124f: a new problem in an epic the base already breaks is refused, beside the old one or in its place', () => {
  for (const [name, now] of [['beside', [OLD, NEW]], ['in-place', [NEW]]]) {
    const w = specWorld(`ac124f-same-epic-${name}`, { 'epic-problems.json': problems(...now), 'epic-problems-at.json': problems(OLD) })
    const gate = w.loop('gate')
    assert.equal(gate.status, 1, name)
    const why = whyOf(gate)
    assert.ok(why.includes(NEW[0]) && why.includes(NEW[1]), `${name}: ${why}`)
    assert.ok(!why.includes(OLD[1]), `${name}: the base's own refuses nothing: ${why}`)
  }
})

test('ac124f: where the epic reader gives no list of problems the gate refuses, never taking silence for none', () => {
  // What a reader from before the list answers: no epic by that name.
  const w = specWorld('ac124f-no-list', { 'epic-problems.json': { not_ready: ['no epic problems in docs/design/epics'] }, 'epic-problems.exit': '1' })
  const gate = w.loop('gate')
  assert.equal(gate.status, 1, gate.out + gate.err)
  assert.match(gate.out, /epic reader/)
  assert.match(gate.out, /no epic problems in docs\/design\/epics/)
})
