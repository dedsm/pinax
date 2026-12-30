// The build loop's offline tests of send, the one command that takes a gated change to main: its draft pull request, its
// reviewers and CI beside each other, each result as it comes, the fixes sent the same way, and the merge: `scripts/dev
// test .claude/skills/pinax/test/send.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each
// test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { answering, claudeCalls } from './harness-claude.mjs'
import { EPIC, RERATING, junit, nextOf, specDir, world } from './harness.mjs'
import { gateNext, stepNext } from './harness-next.mjs'
import { CHECK, FIXED, LANE, artifact, ghCalls, jobOf, begun, remoteRev, runOf, running, started } from './harness-ci.mjs'

const DAY = 'web/src/screens/day.tsx'
// A round with room to end on a loaded machine: a test that asks for the bound sets its own.
const round = { config: (c) => Object.assign(c.ci, { timeout: 120, poll: 1 }) }
const SEND = 'node .claude/skills/pinax/loop/loop.mjs send'
const finds = (w, kind, ...findings) => answering(w.fake, kind, [{ output: { findings, ...(kind === 'general' ? RERATING : {}) } }])
const finding = (severity, title) => ({ severity, title, where: 'crates/pinax-new/src/lib.rs:1', why: 'y' })
const kindsRun = (w) => claudeCalls(w.fake).map((c) => c.kind).filter((k) => k !== 'tests').sort()
const startedOf = (w) => started(w).filter((k) => k !== 'tests').sort()
const hold = (w, kind) => {
  const file = path.join(w.fake, `hold-${kind}`)
  fs.writeFileSync(file, '')
  return () => fs.rmSync(file)
}
const followed = (w, head) => ghCalls(w).some((c) => c.startsWith(`run list --commit ${head || ''}`))
const branch = (w) => remoteRev(w, 'refs/heads/story/ST01')
const macPaths = (w) => (fs.existsSync(path.join(w.fake, 'mac-paths-at')) ? fs.readFileSync(path.join(w.fake, 'mac-paths-at'), 'utf8').split('\n').filter(Boolean) : [])
const devCalls = (w) => fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').split('\n').filter(Boolean)
const merged = (w) => fs.existsSync(path.join(w.fake, 'pr-merged'))
const isDraft = (w) => fs.existsSync(path.join(w.fake, 'pr-draft'))
const sent = (w, status) => {
  const done = w.loop('send')
  assert.equal(done.status, status, done.out + done.err)
  return done.out
}
const inOrder = (text, ...words) => {
  let at = -1
  for (const said of words) {
    const next = text.indexOf(said, at + 1)
    assert.ok(next > at, `${said}, in its order: ${text}`)
    at = next
  }
}
const failing = (w, run, job = CHECK) => {
  w.answers({ [`jobs-${run}.json`]: { jobs: [jobOf(job, 'failure'), jobOf('package (nix)')] } })
  artifact(w, run, job, { 'cargo.xml': junit([['b::ac9_other', 'left: 1'], ['a::ac1_works', null]]) })
}
const OTHER = { 'tests/tests/b.rs': '#[test]\nfn ac9_other() {}\n' }

test('AC159a: one command sends a gated change to its pull request as a draft and starts every reviewer it calls beside CI', () => {
  const w = world('ac159a-send', { ...round, at: 'gated', code: { ...FIXED, 'docs/guide.md': '# Guide\n' } })
  const next = nextOf(w)
  assert.equal(next.run, SEND, next.why)
  fs.writeFileSync(path.join(w.fake, 'barrier'), 'general\ndocs\n')
  finds(w, 'general', finding('low', 'a nit'))
  const out = sent(w, 1)
  assert.match(ghCalls(w).find((c) => c.startsWith('pr create')), / --draft\b/)
  assert.deepEqual(kindsRun(w), ['docs', 'general'], 'every reviewer the change calls, and no closing read before their findings are answered')
  assert.deepEqual(fs.readdirSync(w.fake).filter((n) => n.startsWith('alone-')), [], 'side by side')
  assert.ok(ghCalls(w).some((c) => c.startsWith('run list')), 'CI is followed by the same command')
  assert.ok(isDraft(w) && !merged(w))
  assert.match(out, /R1 \(low\) a nit/)
})

test('AC159a, AC159c: CI follows the draft while the reviewers read, and follows a fix while the closing reviewer reads it', async () => {
  const w = world('ac159a-beside', { ...round, at: 'gated' })
  w.answers({ 'runs.json': running(8) })
  let release = hold(w, 'general')
  finds(w, 'general', finding('low', 'a nit'))
  let going = begun(w, 'send')
  await going.until(() => started(w).includes('general') && isDraft(w) && followed(w), 'the draft, its CI run and the reviewer, none ended')
  release()
  await going.until(() => going.said().includes('R1'), 'the finding')
  w.answers({ 'runs.json': runOf(8, 'success') })
  assert.equal((await going.ended).status, 1)
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', w.commit(FIXED, 'fix(new): the nit')).status, 0)
  gateNext(w)
  const first = branch(w)
  w.answers({ 'runs.json': running(9) })
  release = hold(w, 'closing')
  going = begun(w, 'send')
  await going.until(() => started(w).includes('closing') && branch(w) !== first && followed(w, branch(w)), 'the fix sent, its CI run and the closing reviewer, none ended')
  release()
  w.answers({ 'runs.json': runOf(9, 'success') })
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  assert.ok(merged(w))
})

for (const order of [['CI', 'docs', 'general'], ['general', 'CI', 'docs'], ['docs', 'general', 'CI']]) {
  test(`ac233d: what each reviewer found is said and holds the change from main, in the order ${order.join(', ')}`, async () => {
    const w = world(`ac233d-${order[0]}`, { ...round, at: 'gated', code: { ...FIXED, 'docs/guide.md': '# Guide\n' } })
    // Another reviewer's note, half written: what a stand-in that failed on it was started again for, its answer spent.
    fs.writeFileSync(path.join(w.records, 'reviewing-1.json'), '{ "pid": ')
    w.answers({ 'runs.json': running(8) })
    const said = { general: '(low) a nit', docs: '(low) a word', CI: 'CI passed at' }
    finds(w, 'general', finding('low', 'a nit'))
    finds(w, 'docs', finding('low', 'a word'))
    const ends = { general: hold(w, 'general'), docs: hold(w, 'docs'), CI: () => w.answers({ 'runs.json': runOf(8, 'success') }) }
    const going = begun(w, 'send')
    await going.until(() => started(w).includes('general') && started(w).includes('docs') && followed(w), 'both reviewers and CI, none ended')
    for (const one of order.slice(0, 2)) {
      ends[one]()
      // The last of the reviewers ends the round, whatever CI does.
      if (one !== 'general' || order[2] !== 'CI') await going.until(() => going.said().includes(said[one]), one)
    }
    if (order[2] !== 'CI') ends[order[2]]()
    const { status, out } = await going.ended
    assert.equal(status, 1, out)
    const list = out.slice(out.lastIndexOf('to answer'))
    for (const found of [said.general, said.docs]) assert.ok(list.includes(found), out)
    assert.doesNotMatch(out, /(general|docs) reviewer found nothing/)
    assert.deepEqual(kindsRun(w), ['docs', 'general'], 'each asked once')
    assert.ok(isDraft(w) && !merged(w))
  })
}

test('AC159a, AC159c: a commit no gate passed is sent nowhere', () => {
  const w = world('ac159a-ungated', { ...round, at: 'pushed' })
  const before = branch(w)
  w.commit(FIXED, 'fix(new): one more')
  assert.notEqual(w.loop('send').status, 0, 'never gated')
  w.answers({ 'check.exit': '1' })
  assert.equal(w.loop('gate').status, 1)
  assert.notEqual(w.loop('send').status, 0, 'its gate failed')
  assert.equal(branch(w), before)
  assert.ok(!merged(w))
})

test('AC159a: the design reviewer alone waits for the screens, and a screen that cannot be drawn stops no other reviewer', () => {
  const drawn = (name, code = {}) => world(name, { ...round, at: 'gated', base: { [DAY]: 'before\n' }, code: { [DAY]: 'after\n', ...code } })
  const w = drawn('ac159a-drawn')
  fs.writeFileSync(path.join(w.fake, 'draw-after'), 'general')
  finds(w, 'design', { ...finding('low', 'a gap'), picture: 'day-busy-light-wide.png' })
  assert.match(sent(w, 1), /R1 \(low\) a gap/)
  assert.ok(!fs.existsSync(path.join(w.fake, 'draw-first')), 'the general reviewer started while the screens were drawn')

  const b = drawn('ac159a-broken', { 'web/broken': 'yes\n' })
  finds(b, 'general', finding('low', 'a nit'))
  const out = sent(b, 1)
  assert.match(out, /R1 \(low\) a nit/)
  assert.match(out, /harbour declares no state/)
  assert.deepEqual(kindsRun(b), ['general'])
  assert.ok(!merged(b))
})

test('AC159a: the gate runs the quick check and the tests of the story, and leaves each whole suite of the done check to CI', () => {
  const suites = '.claude/skills/pinax/test'
  const done = [`scripts/dev test tests/tests/a.rs ${suites}`, 'scripts/dev check --nix']
  const w = world('ac159a-gate', { ...round, at: 'gated', story: { done_when: done.map((c) => `\`${c}\``).join(', '), done_commands: done }, base: { [`${suites}/one.test.mjs`]: '// one\n' } })
  const ran = () => devCalls(w).filter((c) => /^(check|test|mac-paths)\b/.test(c))
  const atGate = ran()
  assert.deepEqual(atGate.filter((c) => c.startsWith('check')).map((c) => c.includes('--no-browser') && !c.includes('--nix')), [true], `one quick check: ${atGate}`)
  assert.ok(atGate.some((c) => /^test .*tests\/tests\/a\.rs$/.test(c)), `the story's own test: ${atGate}`)
  assert.ok(!atGate.some((c) => c.endsWith(suites)), `no whole suite: ${atGate}`)
  assert.ok(!atGate.includes('mac-paths'))
  const out = sent(w, 0)
  assert.deepEqual(ran().slice(atGate.length), ['mac-paths'], 'of --nix, what CI does not run, once, beside the reviewers')
  assert.match(out, /mac-paths[^\n]*passed/)
  assert.ok(merged(w))
})

test('AC159d: what of --nix runs here failing keeps the change from main, and its fix is sent the same way', () => {
  const w = world('ac159d-nix', { ...round, at: 'gated', story: { done_when: '`scripts/dev check --nix`', done_commands: ['scripts/dev check --nix'] } })
  w.answers({ 'mac-paths.exit': '1' })
  assert.match(sent(w, 1), /mac-paths[^\n]*failed/)
  assert.ok(isDraft(w) && !merged(w))
  const next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.match(next.why, /mac-paths/)
  w.answers({ 'mac-paths.exit': '0' })
  w.commit(FIXED, 'fix(new): the package')
  gateNext(w)
  sent(w, 0)
  assert.ok(merged(w))
  const landed = w.sh(['git', 'rev-parse', `${remoteRev(w, 'main')}^2^{tree}`], w.remote)
  assert.equal(macPaths(w).length, 2)
  assert.equal(macPaths(w).at(-1), landed, 'run again, on the head that lands')
})

test("AC159d: what of --nix runs here is run again on the head GitHub's rebase made", () => {
  const w = world('ac159d-nix-rebased', { ...round, at: 'pushed', story: { done_when: '`scripts/dev check --nix`', done_commands: ['scripts/dev check --nix'] } })
  w.land(LANE, 'feat(kernel): another lane')
  sent(w, 0)
  assert.ok(merged(w))
  assert.equal(macPaths(w).at(-1), w.sh(['git', 'rev-parse', `${remoteRev(w, 'main')}^2^{tree}`], w.remote))
})

test('AC159b: each result is said as it comes, a failed job with its failed tests before its run ends, and what came back is one list', async () => {
  const w = world('ac159b-results', { ...round, at: 'gated', base: OTHER })
  failing(w, 8)
  w.answers({ 'runs.json': running(8) })
  finds(w, 'general', finding('medium', 'a gap'))
  const release = hold(w, 'general')
  const going = begun(w, 'send')
  await going.until(() => going.said().includes('tests/tests/b.rs::ac9_other'), 'the failed job, its run and a reviewer going on')
  assert.ok(going.said().includes(CHECK) && !going.said().includes('R1'), going.said())
  w.answers({ 'runs.json': runOf(8, 'failure') })
  await going.until(() => /CI failed at/.test(going.said()), "the run's end, a reviewer going on")
  assert.doesNotMatch(going.said(), /to answer/, 'the round is over only when every reviewer has answered')
  release()
  const { status, out } = await going.ended
  assert.equal(status, 1, out)
  assert.doesNotMatch(out, /CI still runs/)
  const at = out.lastIndexOf('to answer')
  assert.match(out.slice(at), /R1[^\n]*a gap/)
  assert.match(out.slice(at), /ac9_other/)
  assert.equal(out.slice(0, at).match(/ac9_other/g).length, 1, 'a result is said once')
  const next = nextOf(w)
  assert.equal(next.step, 'fix')
  assert.match(next.why, /R1/)
  assert.match(next.why, /CI failed/)
})

test('AC159b: at its bound the command ends naming what has not answered, and the same command takes the round up again, starting nobody twice', async () => {
  const w = world('ac159b-bound', { at: 'gated', config: (c) => Object.assign(c.ci, { timeout: 3, poll: 1 }) })
  w.answers({ 'runs.json': running(9) })
  const release = hold(w, 'general')
  const out = sent(w, 0)
  const left = out.split('\n').find((l) => /not answered/.test(l)) || ''
  assert.match(left, /general/, out)
  assert.match(left, /CI/, out)
  assert.equal(nextOf(w).run, SEND)
  assert.deepEqual([startedOf(w), kindsRun(w), merged(w)], [['general'], [], false], 'it reads on')
  const going = begun(w, 'send')
  release()
  w.answers({ 'runs.json': runOf(9, 'success') })
  await going.ended
  assert.deepEqual(startedOf(w).filter((k) => k === 'general'), ['general'], 'started once')
  assert.deepEqual(kindsRun(w).filter((k) => k === 'general'), ['general'], 'and its answer kept')
  assert.equal(ghCalls(w).filter((c) => c.startsWith('pr create')).length, 1)
})

test('AC159b: the bound is fifty minutes', () => {
  const cfg = JSON.parse(fs.readFileSync(new URL('../loop/config.json', import.meta.url), 'utf8'))
  assert.equal(cfg.ci.timeout, 3000)
})

test('AC159c: the gate of a fix runs the tests that failed in CI, and the same command sends the fix, CI and the closing reviewer on that commit', () => {
  const w = world('ac159c-fix', { ...round, at: 'gated', base: OTHER })
  failing(w, 8)
  w.answers({ 'runs.json': runOf(8, 'failure') })
  finds(w, 'general', finding('high', 'a crash'))
  sent(w, 1)
  const first = remoteRev(w, 'refs/heads/story/ST01')
  const fix = w.commit(FIXED, 'fix(new): the crash')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  const before = devCalls(w).length
  const next = gateNext(w)
  const gate = devCalls(w).slice(before)
  assert.ok(gate.some((c) => /^test .*tests\/tests\/b\.rs::ac9_other/.test(c)), `what CI saw fail: ${gate}`)
  assert.ok(gate.some((c) => /^check .*--no-browser/.test(c)), `the same quick checks: ${gate}`)
  assert.deepEqual([next.step, next.kinds], ['review', ['closing']], next.why)
  w.answers({ 'runs.json': runOf(9, 'success') })
  sent(w, 0)
  const second = w.sh(['git', 'rev-parse', `${remoteRev(w, 'main')}^2`], w.remote)
  assert.notEqual(second, first)
  assert.ok(ghCalls(w).some((c) => c.startsWith(`run list --commit ${second}`)), 'CI on the fix')
  assert.deepEqual(kindsRun(w), ['closing', 'general'])
})

test('AC159d: a change nothing came back on is merged by the command that waited, once CI passed on its exact head and its pull request is a draft no more', () => {
  const w = world('ac159d-lands', { ...round, at: 'gated' })
  const out = sent(w, 0)
  assert.match(out, /merged pull request #5 as [0-9a-f]{12}/)
  assert.deepEqual(kindsRun(w), ['closing', 'general'])
  const head = w.sh(['git', 'rev-parse', `${remoteRev(w, 'main')}^2`], w.remote)
  inOrder(ghCalls(w).join('\n'), 'pr create', `run list --commit ${head}`, 'pr ready 5', `pr merge 5 --merge --match-head-commit ${head}`)
  assert.equal(nextOf(w).step, 'done')
})

test('AC159d: a base that moved while CI ran is followed by the same command: the rebased head is merged only once its own CI passed', () => {
  const w = world('ac159d-behind', { ...round, at: 'pushed' })
  const before = remoteRev(w, 'refs/heads/story/ST01')
  w.land(LANE, 'feat(kernel): another lane')
  sent(w, 0)
  const head = w.sh(['git', 'rev-parse', `${remoteRev(w, 'main')}^2`], w.remote)
  assert.notEqual(head, before)
  inOrder(ghCalls(w).join('\n'), `run list --commit ${before}`, 'pr update-branch 5', `run list --commit ${head}`, `pr merge 5 --merge --match-head-commit ${head}`)
})

test('AC159d: nothing merges a change with a read owed, a finding open, or a head CI has not passed', () => {
  const w = world('ac159d-refused', { ...round, at: 'gated' })
  assert.equal(w.loop('push').status, 0)
  assert.ok(isDraft(w), 'pushed before any review, a draft')
  assert.equal(w.loop('ci').status, 0)
  const owed = w.loop('land')
  assert.notEqual(owed.status, 0)
  assert.match(owed.out + owed.err, /general/)
  finds(w, 'general', finding('low', 'a nit'))
  assert.equal(w.loop('review', 'run').status, 0)
  const open = w.loop('land')
  assert.notEqual(open.status, 0)
  assert.match(open.out + open.err, /R1/)
  assert.ok(isDraft(w) && !merged(w))

  const red = world('ac159d-red', { ...round, at: 'gated' })
  red.answers({ 'runs.json': runOf(8, 'failure') })
  sent(red, 1)
  assert.ok(isDraft(red) && !merged(red))
  assert.notEqual(red.loop('land').status, 0)
  assert.ok(isDraft(red) && !merged(red))
})

test('AC159d: a rejected critical or high finding is sent no further', () => {
  const w = world('ac159d-stop', { ...round, at: 'gated' })
  finds(w, 'general', finding('high', 'a crash'))
  sent(w, 1)
  const next = stepNext(w, 0, 'review', 'answer', 'R1', '--reject', 'it cannot')
  assert.equal(next.step, 'stop', next.why)
  assert.notEqual(w.loop('send').status, 0)
  assert.ok(isDraft(w) && !merged(w))
})

test("AC159e: a change of documents alone and one of the loop's own files alone go the same way, each with its own reviewers and the check that reads its class", () => {
  const LOOPS = '.claude/skills/pinax/test/one.test.mjs'
  for (const [name, code, kinds, own] of [
    ['documents', { 'docs/design/web-app/note.md': '# A note\n' }, ['closing', 'docs', 'general'], []],
    ['loop', { '.claude/skills/pinax/skills/feat/SKILL.md': 'Words.\n', [LOOPS]: '// one\n' }, ['closing', 'general'], [LOOPS]],
  ]) {
    const w = world(`ac159e-${name}`, { ...round, at: 'gated', code })
    const gate = devCalls(w).filter((c) => /^(check|test) /.test(c)).slice(-2)
    assert.ok(gate.some((c) => /^check .*--no-browser/.test(c)), `${name}: ${gate}`)
    for (const f of own) assert.ok(gate.some((c) => c.startsWith('test ') && c.includes(f)), `${name}: the loop test it changes: ${gate}`)
    sent(w, 0)
    assert.match(ghCalls(w).find((c) => c.startsWith('pr create')), / --draft\b/)
    assert.deepEqual(kindsRun(w), kinds, name)
    assert.ok(merged(w), name)
  }
})

test('AC159e: a change to the specs alone is sent as a draft beside its reviewer, its finding answered, and landed by the same command', () => {
  const w = world('ac159e-specs', round)
  const write = (line) => {
    w.write('docs/design/epics/ep01-a.md', `${EPIC}\n${line}\n`)
    w.sh(['git', 'add', 'docs/design/epics/ep01-a.md'])
    w.sh(['git', 'commit', '-q', '-m', 'docs(epics): a clearer line', '-m', 'Why.'])
    return w.sh(['git', 'rev-parse', 'HEAD'])
  }
  write('A clearer line.')
  assert.equal(stepNext(w, 0, 'gate').run, SEND)
  finds(w, 'spec', { ...finding('low', 'a word'), where: 'docs/design/epics/ep01-a.md:3' })
  assert.match(sent(w, 1), /R1 \(low\) a word/)
  assert.ok(isDraft(w))
  const fix = write('A clearer word.')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  sent(w, 0)
  assert.ok(merged(w))
  assert.equal(JSON.parse(fs.readFileSync(path.join(specDir(w), 'report.json'), 'utf8')).status, 'landed', 'and its report written')
})

test('AC159d: a merge GitHub refused leaves the pull request a draft again, and so does a push to one that is none', () => {
  const w = world('ac159d-draft-again', { ...round, at: 'pushed' })
  w.answers({ 'pr-merge.exit': '1' })
  assert.match(sent(w, 1), /was not merged/)
  assert.ok(isDraft(w) && !merged(w))
  fs.rmSync(path.join(w.fake, 'pr-draft'))
  assert.equal(w.loop('push').status, 0)
  assert.ok(isDraft(w))
})

test('AC159b: a run that failed again once run again gives the tests its last attempt saw fail', () => {
  const w = world('ac159b-attempts', { ...round, at: 'pushed', base: OTHER })
  const failed = (attempt, name) => {
    failing(w, 8)
    artifact(w, 8, CHECK, { 'cargo.xml': junit([[name, 'left: 1']]) })
    w.answers({ 'runs.json': runOf(8, 'failure').map((r) => ({ ...r, attempt })) })
    const done = w.loop('ci')
    assert.equal(done.status, 1, done.out + done.err)
    return JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8')).failed
  }
  assert.deepEqual(failed(1, 'b::ac9_other'), ['tests/tests/b.rs::ac9_other'])
  assert.deepEqual(failed(2, 'a::ac1_works'), ['tests/tests/a.rs::ac1_works'])
})
