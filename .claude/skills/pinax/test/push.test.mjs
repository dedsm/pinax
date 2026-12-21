// The build loop's offline tests of push: `scripts/dev test .claude/skills/pinax/test/push.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, RED, reviewBy, nextOf, specDir, declaring } from './harness.mjs'

test('a story goes from its brief to main: tests, red, code, gate, review, ready, push as one commit in a pull request, CI, land', () => {
  const w = world('whole')
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.criteria.map((c) => c.label), ['AC1'], 'the criteria are those whose text names the story')
  assert.deepEqual(said.done_commands, ['scripts/dev test tests/tests/a.rs', 'scripts/dev check'], 'a code span joined by && gives each command')
  assert.equal(said.gaps.length, 0, `no gaps: ${said.gaps}`)
  assert.equal(said.next.step, 'tests')

  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
  assert.match(red.out, /red at [0-9a-f]{12}: red: 1 failed on an assertion/)

  w.answers({ 'test.exit': '0' })
  // Every story with a red has its tests read before the build (D-028).
  assert.equal(nextOf(w).step, 'review-tests')
  reviewBy(w, w.records, 'tests', 't1')
  assert.match(w.loop('next').out, /build/)
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  const calls = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8')
  assert.match(calls, /^check(?: --junit \S+)?$/m, 'the full check ran')
  assert.match(calls, /^test tests\/tests\/a\.rs$/m, "the done check's own command ran")
  assert.equal(calls.match(/^check(?: --junit \S+)?$/gm).length, 1, 'the full check ran once, the done check reusing it')

  const next = w.loop('next', '--json')
  assert.equal(JSON.parse(next.out).step, 'review')
  const made = w.loop('review', 'brief', 'general', '--json')
  assert.equal(made.status, 0, made.err)
  const briefFile = path.join(w.work, JSON.parse(made.out).brief || '')
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  assert.ok(file, `a brief written: ${briefFile}`)
  w.reviewer('a1', path.join(w.records, file), [{ severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'because' }])
  const recorded = w.loop('review', 'record', 'general', 'a1')
  assert.equal(recorded.status, 0, recorded.err)
  assert.match(recorded.out, /R1 \(low\) a nit/)
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'fix', 'a low finding waits for its answer too')
  assert.equal(w.loop('review', 'answer', 'R1', '--reject', 'it reads well as it is').status, 0)
  // Before ready, the audit reads the builder's trail against the records (D-030).
  assert.equal(nextOf(w).step, 'review', 'the audit is due before ready')
  assert.match(nextOf(w).why, /no audit yet/)
  reviewBy(w, w.records, 'audit', 'au1')

  assert.equal(w.loop('push').status, 1, 'no push before the ready record')
  const base = w.sh(['git', 'rev-parse', 'origin/main'])
  const ready = w.loop('ready')
  assert.equal(ready.status, 0, ready.out + ready.err)
  const tip = w.sh(['git', 'rev-parse', 'HEAD'])
  const [tests, code] = w.sh(['git', 'log', '--reverse', '--format=%H', `${base}..HEAD`]).split('\n')
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.err)
  assert.match(pushed.out, /to story\/ST01: pull request #5 /)
  assert.equal(w.sh(['git', 'rev-parse', 'main'], w.remote), base, 'main takes no push')
  const squash = w.sh(['git', 'rev-parse', 'refs/heads/story/ST01'], w.remote)
  assert.equal(w.sh(['git', 'rev-parse', `${squash}^{tree}`], w.remote), w.sh(['git', 'rev-parse', 'HEAD^{tree}']), "the squashed commit holds HEAD's tree")
  assert.equal(w.sh(['git', 'rev-parse', `${squash}^@`], w.remote), base, "one commit, on the base's tip")
  // An ordinary squash (D-030): HEAD is the commit pushed, and the story's own commits stay kept under its ref.
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD']), squash, 'HEAD is what was pushed')
  assert.equal(w.sh(['git', 'rev-parse', 'refs/pinax/landed/ST01']), tip, "the story's own commits kept in the clone")
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'ci', 'the squash keeps the records its tree was gated and reviewed by')
  const gh = () => fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8')
  // The title is the story's own as a Conventional Commit, never its first commit's subject (D-028).
  assert.match(gh(), /^pr create --base main --head story\/ST01 --title feat\(new\): A thing --body-file -$/m, 'the pull request opened into main')
  const body = fs.readFileSync(path.join(w.fake, 'pr-body'), 'utf8')
  // The body says what was done, in its order: the outcome and the criteria, what changed by area, the reviews, size
  // and risk, the commits last.
  const facts = [/^ST01: A thing \(EP1\)$/m, /^What the thing does\.$/m, /^- AC1 \(test\): \(ST01\) the thing works$/m, /^What changed, by area:$/m, /^- kernel: the thing works \(tests\)$/m, /^- new: the thing$/m, /R1 \(general, low\) a nit: rejected: it reads well as it is/, /Size: S/, /Risk: low/, new RegExp(`${tests.slice(0, 12)} test\\(kernel\\)`), new RegExp(`${code.slice(0, 12)} feat\\(new\\)`)]
  let last = -1
  for (const fact of facts) {
    const at = body.search(fact)
    assert.ok(at > last, `the pull request says ${fact}, in its order: ${body}`)
    last = at
  }
  assert.equal(w.sh(['git', 'log', '-1', '--format=%B', squash], w.remote), `feat(new): A thing\n\n${body.trimEnd()}\n\nStory: ST01`, 'the squashed commit says the same, then its trailers')
  assert.doesNotMatch(w.sh(['git', 'cat-file', 'commit', squash], w.remote), /^gpgsig /m, 'unsigned where commit.gpgsign is off')

  const toCi = w.loop('next', '--json')
  assert.equal(JSON.parse(toCi.out).step, 'ci', toCi.out)
  w.answers({ 'runs.json': [{ databaseId: 7, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/7' }] })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(gh(), new RegExp(`^run list --commit ${squash} `, 'm'), "ci reads the runs of the pull request's head")
  assert.match(ci.out, /pull request #5 at /)
  const toLand = JSON.parse(w.loop('next', '--json').out)
  assert.equal(toLand.step, 'land', toLand.why)
  assert.equal(w.loop('report', '--status', 'landed').status, 2, 'not landed before the merge')
  const landed = w.loop('land')
  assert.equal(landed.status, 0, landed.out + landed.err)
  assert.match(gh(), new RegExp(`^pr merge 5 --merge --match-head-commit ${squash} `, 'm'), 'only the head CI passed is merged')
  const merge = w.sh(['git', 'rev-parse', 'main'], w.remote)
  assert.deepEqual(w.sh(['git', 'rev-parse', `${merge}^@`], w.remote).split('\n'), [base, squash], 'a merge commit of the squashed commit')
  // The merge commit, which git log --first-parent shows, says what the story did: its title, a short description (the
  // outcome and what changed), its trailers; the reviews and the commits stay in the pull request.
  const merged = w.sh(['git', 'log', '-1', '--format=%B', merge], w.remote)
  assert.match(merged, /^feat\(new\): A thing \(#5\)\n\nST01: A thing \(EP1\)\n\nWhat the thing does\.\n\nWhat changed, by area:\n\n- kernel: the thing works \(tests\)\n- new: the thing\n\nStory: ST01$/, merged)
  assert.doesNotMatch(merged, /Commits, squashed|R1 /)
  assert.match(gh(), /^pr merge 5 --merge --match-head-commit \S+ --subject feat\(new\): A thing \(#5\) --body ST01: A thing/m, 'land passes the subject and the body')
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD']), merge, "the checkout's branch is reset to the base")
  assert.equal(w.sh(['git', 'rev-parse', 'refs/pinax/landed/ST01']), tip, "the story's own commits kept in the clone")
  assert.equal(w.sh(['git', 'status', '--porcelain']), '')
  const after = JSON.parse(w.loop('next', '--json').out)
  assert.equal(after.step, 'report', after.why)
  assert.match(after.why, /pull request #5, merged as/)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /feat ST01 landed/)
  const written = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(written.head, merge)
  assert.deepEqual(
    { ...written.pull_request, url: null },
    { number: 5, url: null, branch: 'story/ST01', head: tip, squash, merge, merged_by: 'the loop', commits: [{ sha: tests, subject: 'test(kernel): the thing works' }, { sha: code, subject: 'feat(new): the thing' }] },
    'the report names the pull request, its commits, the squashed commit and the merge',
  )
  assert.equal(written.forecast.risk.actual.level, 'low', "the risk counted from the story's own commits")
  assert.equal(JSON.parse(w.loop('next', '--story', 'ST01', '--json').out).step, 'done')
})

test('the steps run as origin/main has the loop, never as the branch edits it', () => {
  const w = world('main-copy', { copy: true })
  w.write('.claude/skills/pinax/loop/brief.mjs', 'throw new Error("the branch copy ran")\n')
  const brief = w.loop('brief', 'EP1', 'ST01')
  assert.equal(brief.status, 0, brief.err)
})

test('a rebase that leaves the change as it was keeps its red proof and its reviews, and the gate runs again', () => {
  // Declared high, so a reviewer reads the tests commit and another the fixes after any review's head.
  const w = world('rebase', { story: { ...declaring('high: it changes the gate'), contexts: ['Gate'] } })
  const brief = JSON.parse(w.loop('brief', 'EP1', 'ST01', '--json').out)
  assert.equal(brief.risk.level, 'high')
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(nextOf(w).step, 'review-tests')
  reviewBy(w, w.records, 'tests', 't1')
  w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Risk**: low: it adds one function and publishes nothing', '**Risk**: high: it changes the gate').replace('**Status**: open', '**Status**: done') }, 'feat(gate): the thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'security', 's1')
  reviewBy(w, w.records, 'audit', 'au1')
  assert.equal(nextOf(w).step, 'push', 'gated and reviewed')

  // Another change lands; the build is rebased onto it, its own diff byte for byte the same.
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  let next = nextOf(w)
  assert.equal(next.step, 'gate', `the new head is gated again, nothing else: ${next.why}`)
  assert.equal(w.loop('gate').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', `neither red nor a review again: ${next.why}`)
  const ready = w.loop('ready')
  assert.equal(ready.status, 0, ready.out + ready.err)
})

test('the gate, the reviews and ready stand by the tree they read: a reworded commit and the code squashed into one keep them all (D-030)', () => {
  const w = world('by-tree')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(new): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  reviewBy(w, w.records, 'tests', 't1')
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'feat(new): the thing')
  w.commit({ 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'docs(new): the story is done')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'audit', 'au1')
  const ready = w.loop('ready')
  assert.equal(ready.status, 0, ready.out + ready.err)
  const files = () => fs.readdirSync(w.records).filter((n) => /^(gate|review|ready)-/.test(n)).sort()
  const before = files()
  const tree = w.sh(['git', 'rev-parse', 'HEAD^{tree}'])
  assert.ok(before.includes(`gate-${tree}.json`) && before.includes(`ready-${tree}.json`), `keyed by the tree: ${before}`)
  // Reworded: a new commit, the same tree; nothing runs again.
  w.sh(['git', 'commit', '-q', '--amend', '-m', 'docs(new): the story is done, said better', '-m', 'Story: ST01'])
  let next = nextOf(w)
  assert.equal(next.step, 'push', `a reword keeps the gate and the reviews: ${next.why}`)
  // The two code commits squashed into one: the same tree again.
  w.sh(['git', 'reset', '-q', '--soft', 'HEAD~2'])
  w.sh(['git', 'commit', '-q', '-m', 'feat(new): the thing, with its story done', '-m', 'Story: ST01'])
  next = nextOf(w)
  assert.equal(next.step, 'push', `a squash keeps them: ${next.why}`)
  assert.deepEqual(files(), before, 'no record written again')
})

test('a change to the specs alone keeps its records through a rebase that leaves it as it was', () => {
  const w = world('spec-rebase')
  w.write('docs/design/epics/ep01-a.md', `${EPIC}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  const before = nextOf(w)
  assert.equal(before.step, 'push', before.why)

  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  let next = nextOf(w)
  assert.equal(next.story, before.story, 'the same change, under the same records')
  assert.equal(next.step, 'gate', next.why)
  assert.equal(w.loop('gate').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', `its review stands: ${next.why}`)
})
