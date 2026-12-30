// The build loop's offline tests of a build paused (`drive/pause`) and taken up again (`drive/start`): `scripts/dev test
// .claude/skills/pinax/test/drive-pause.test.mjs`, and every file of the folder in scripts/check.d/loop. The machine each
// test builds is harness-worktrees.mjs's.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { compiled, machine, started } from './harness-worktrees.mjs'

const live = (state) => JSON.stringify({ state: 'live', status: { state } })
const NOTES = 'tmp/loop/ST01/paused.md'
// A build started and briefed on a model of its own, its session at work.
const building = (name) => {
  const m = machine(name)
  compiled(m)
  started(m)
  m.put(m.at('st01', 'tmp/loop/ST01/brief.json'), JSON.stringify({ epic: 'EP1', models: { builder: { model: 'claude-sonnet-5-6', effort: 'high' } } }))
  return m
}
// What the session does once it is asked: its notes written, its turn ended.
const obeys = (m) => m.answer('on-send', `echo 'I was about to gate' > '${m.at('st01', NOTES)}'\necho '${live('idle')}' > "$D/session"\n`)
const killed = (m) => m.asked('hc').some((l) => /^(kill|rm) /.test(l))
const paused = (name) => {
  const m = building(name)
  obeys(m)
  const done = m.run('pause', 'ST01')
  assert.equal(done.status, 0, done.out)
  return { m, done }
}

test('ac167d: drive/pause asks the session to let a review end, commit its tests, write its notes and stop, then closes it and keeps the worktree', () => {
  const { m, done } = paused('ac167d')
  const asked = m.asked('hc').filter((l) => l.startsWith('send st01 ')).pop()
  for (const said of [/review[^.]*let it end/, /commit the tests you have finished/i, /tmp\/loop\/ST01\/paused\.md/, /about to do/, /then stop/]) assert.match(asked, said)
  assert.ok(m.asked('hc').some((l) => l.startsWith('kill st01')), 'the session is closed')
  assert.ok(m.trees().includes('st01'))
  assert.equal(fs.readFileSync(m.at('st01', NOTES), 'utf8'), 'I was about to gate\n')
  assert.match(done.out, /drive\/start EP1 ST01/)
})

test('ac167d: what the session left not committed is named by drive/pause, and stays', () => {
  const m = building('ac167d-left')
  obeys(m)
  m.put(m.at('st01', 'tests/tests/half.rs'), 'half\n')
  const done = m.run('pause', 'ST01')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /not committed[^]*tests\/tests\/half\.rs/)
  assert.equal(fs.readFileSync(m.at('st01', 'tests/tests/half.rs'), 'utf8'), 'half\n')
})

// A review as the loop notes one while it runs: by the process that runs it, this one or one that is gone.
const reviewing = (m, pid) => {
  obeys(m)
  // What a gate writes of the reviewers due is no review that runs.
  m.put(m.at('st01', 'tmp/loop/ST01/review-brief-general-abc.md'), 'read it\n')
  if (pid) m.put(m.at('st01', 'tmp/loop/ST01/reviewing.json'), JSON.stringify({ pid, kinds: ['general'] }))
}
const GONE = spawnSync('true').pid
test('ac167d: a review that still runs keeps the session open, its notes written and its turn ended all the same', () => {
  const m = building('ac167d-review')
  reviewing(m, process.pid)
  const done = m.run('pause', 'ST01', '0')
  assert.equal(done.status, 1, done.out)
  assert.match(done.out, /review/)
  assert.ok(!killed(m), done.out)
  for (const [why, pid] of [['only briefed', null], ['cut short', GONE]]) {
    const over = building(`ac167d-review-${why.replace(' ', '-')}`)
    reviewing(over, pid)
    assert.equal(over.run('pause', 'ST01', '0').status, 0, why)
    assert.ok(killed(over), why)
  }
})

test("ac167d: what the paused session spent is reported, as a build that stopped is, and a report that fails is said", () => {
  const { m } = paused('ac167d-report')
  const id = /--session-id (\S+)/.exec(m.asked('hc').find((l) => l.startsWith('run ')))[1]
  const said = m.asked('loop').find((l) => l.startsWith('report '))
  for (const part of ['--status stopped', '--story ST01', `--session ${id}`]) assert.ok(said?.includes(part), `${part} in ${said}`)
  // The build is not over by it: in the worktree it is no report of the build's, which the loop would take it for.
  assert.ok(!fs.existsSync(m.at('st01', 'tmp/loop/ST01/report.json')))
  assert.ok(fs.existsSync(m.at('st01', 'tmp/loop/ST01/report-paused.json')))
  // One whose story merged before it stopped is the report of its landing, and stays.
  const merged = building('ac167d-report-landed')
  obeys(merged)
  merged.answer('merged')
  assert.equal(merged.run('pause', 'ST01').status, 0)
  assert.equal(JSON.parse(fs.readFileSync(merged.at('st01', 'tmp/loop/ST01/report.json'), 'utf8')).status, 'landed')
  // With no id of its session known, nothing is reported: the loop would take the session that asks for it.
  const unknown = building('ac167d-report-unknown')
  obeys(unknown)
  fs.rmSync(path.join(unknown.sh(['git', 'rev-parse', '--path-format=absolute', '--git-dir'], unknown.at('st01')), 'pinax-session'))
  const left = unknown.run('pause', 'ST01')
  assert.equal(left.status, 0, left.out)
  assert.match(left.out, /in no report/)
  assert.ok(!unknown.asked('loop').some((l) => l.startsWith('report ')))
  const failing = building('ac167d-report-fails')
  obeys(failing)
  failing.answer('report-fails')
  const done = failing.run('pause', 'ST01')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /report/)
})

test('ac167d: a story taken up again is watched to its own end, not to the report of the session that was paused', () => {
  const m = building('ac167d-watch')
  m.report({ status: 'stopped', shared: false })
  const file = `${m.repo}/pinax-loop/reports/ST01--s1.json`
  fs.utimesSync(file, 1.7e9, 1.7e9)
  m.answer('session', JSON.stringify({ state: 'exited' }))
  const done = m.run('watch', 'st01', 'ST01')
  assert.equal(done.status, 1, done.out)
  assert.match(done.out, /ST01 has no report/)
  // A build paused while it is watched is said to be.
  m.put(m.at('st01', NOTES), 'notes\n')
  const again = m.run('watch', 'st01', 'ST01')
  assert.equal(again.status, 1, again.out)
  assert.match(again.out, /ST01 is paused/)
})

// Each session drive/pause leaves as it is, and what it says.
for (const [why, plant, said] of [
  ['has written no notes', (m) => m.answer('session', live('idle')), /no notes/],
  ['wrote empty notes', (m) => m.answer('on-send', `: > '${m.at('st01', NOTES)}'\necho '${live('idle')}' > "$D/session"\n`), /no notes/],
  ['wrote its notes and is still at work', (m) => m.answer('on-send', `echo notes > '${m.at('st01', NOTES)}'\n`), /at work|working/],
  ['left notes of an earlier pause alone', (m) => (m.put(m.at('st01', NOTES), 'old notes\n'), m.answer('session', live('idle'))), /no notes/],
]) {
  test(`ac167d: a session that ${why} is not closed, and drive/pause says so once its time ran out`, () => {
    const m = building(`ac167d-${why.replace(/\W+/g, '-')}`)
    plant(m)
    const done = m.run('pause', 'ST01', '0')
    assert.equal(done.status, 1, done.out)
    assert.match(done.out, said)
    assert.ok(!killed(m), done.out)
    assert.ok(m.trees().includes('st01'))
  })
}

test('ac167d: where herdr does not say how the session is, or there is none, nothing is closed and drive/pause says so', () => {
  const m = building('ac167d-no-answer')
  m.answer('hc-fails')
  const unknown = m.run('pause', 'ST01', '0')
  assert.equal(unknown.status, 1, unknown.out)
  assert.match(unknown.out, /hc/)
  assert.ok(!killed(m), 'nothing closed')
  // Herdr gone once the notes are written.
  const later = building('ac167d-no-answer-later')
  later.answer('on-send', `echo notes > '${later.at('st01', NOTES)}'\ntouch "$D/hc-fails"\n`)
  const lost = later.run('pause', 'ST01', '0')
  assert.equal(lost.status, 1, lost.out)
  assert.ok(!killed(later), 'nothing closed')
  m.unanswer('hc-fails')
  fs.rmSync(`${m.d}/session`)
  const none = m.run('pause', 'ST01', '0')
  assert.equal(none.status, 1, none.out)
  assert.match(none.out, /no session/)
  assert.ok(!killed(m) && !m.asked('hc').some((l) => l.startsWith('send st01 ') && /paused\.md/.test(l)))
  assert.equal(m.run('pause', 'ST99', '0').status, 1, 'a story with no worktree')
})

test("ac167d: drive/start of a paused story starts a session in its worktree, on the brief's model, told to read the notes, rebase and go on from next", () => {
  const { m } = paused('ac167d-start')
  m.commitIn(m.at('st01'), { 'src/mine.txt': 'm\n' }, 'test: its tests')
  const at = m.sh(['git', 'rev-parse', 'HEAD'], m.at('st01'))
  fs.rmSync(`${m.d}/on-send`)
  const before = m.asked('hc').length
  const done = m.run('start', 'EP1', 'ST01')
  assert.equal(done.status, 0, done.out)
  const asked = m.asked('hc').slice(before)
  const ran = asked.find((l) => l.startsWith('run '))
  for (const said of [`--cwd ${m.at('st01')} `, '--name st01 ', '--model claude-sonnet-5-6 ', '--effort high ']) assert.ok(ran.includes(said), `${said} in ${ran}`)
  const sent = asked.find((l) => l.startsWith('send st01 '))
  assert.match(sent, /\/pinax:feat EP1 ST01/)
  assert.match(sent, /git rebase origin\/main.*loop\.mjs next/s)
  const notes = /tmp\/loop\/ST01\/[\w.-]+\.md/.exec(sent)
  assert.ok(notes, sent)
  assert.equal(fs.readFileSync(m.at('st01', notes[0]), 'utf8'), 'I was about to gate\n', 'the notes it is told to read are there')
  assert.equal(m.sh(['git', 'rev-parse', 'HEAD'], m.at('st01')), at, 'its work is as it left it')
  // It builds again: paused no more, and paused anew only once it wrote anew.
  assert.doesNotMatch(m.run('pulse').out, /paused/)
  assert.equal(m.run('start', 'EP1', 'ST01').status, 1, 'a second start is refused')
})

test('ac167d: a paused story whose session cannot start stays paused, its worktree and notes kept', () => {
  const { m } = paused('ac167d-fails')
  m.answer('hc-fails')
  const done = m.run('start', 'EP1', 'ST01')
  assert.notEqual(done.status, 0, done.out)
  assert.ok(m.trees().includes('st01'))
  assert.equal(fs.readFileSync(m.at('st01', NOTES), 'utf8'), 'I was about to gate\n')
})

// A paused build taken up again by a session that is silent until the start gave it up.
const silent = (name) => {
  const { m } = paused(name)
  // The paused session answered all it was asked: the answers looked for are the later one's.
  tells(m, answer())
  fs.rmSync(`${m.d}/on-send`)
  m.answer('deaf')
  const done = m.run('start', 'EP1', 'ST01')
  assert.equal(done.status, 1, done.out)
  m.answer('stories', JSON.stringify({ epics: [{ path: 'docs/design/epics/ep1-planted.md', epic: 'EP1', stories: [{ id: 'ST01', title: 'A thing', status: 'open', build: '2026-12-30', waits: [], by_hand: [], owed: [], section: { start: 1, end: 2 } }], criteria: [] }] }))
  return m
}
// What the transcript of the session last opened tells: the message taken up, and an answer to it.
const TAKEN = { type: 'user', message: { role: 'user', content: '/pinax:feat EP1 ST01' } }
const answer = () => ({ type: 'assistant', timestamp: new Date().toISOString(), message: { id: 'm1', model: 'claude-sonnet-5-6', usage: { input_tokens: 1, output_tokens: 1 } } })
const tells = (m, ...said) => fs.appendFileSync(m.asked('transcript')[0], said.map((l) => `${JSON.stringify(l)}\n`).join(''))
const answersLate = (m) => tells(m, TAKEN, answer())
const ends = (m) => fs.rmSync(`${m.d}/session`)
const waitingLine = (m) => m.run('next').out.split('\n').find((l) => /^ {2}ST01 /.test(l))

for (const [how, status, said] of [['landed', 'landed', /its report says landed/], ['stopped', 'stopped', /its report says stopped/], ['with no report', null, /no report/]]) {
  test(`AC245c: a paused build whose session answered after the start gave it up, and ended ${how}, is told so and not as paused`, () => {
    const m = silent(`ac245c-${how.replaceAll(' ', '-')}`)
    answersLate(m)
    if (status) m.report({ status, shared: false })
    ends(m)
    const look = m.run('pulse')
    const line = look.out.split('\n').find((l) => l.startsWith('ST01: '))
    assert.match(line, said)
    assert.doesNotMatch(look.out, /paused/)
    const listed = waitingLine(m)
    assert.match(listed, said)
    assert.doesNotMatch(listed, /paused/)
    // Nor does a start go on from the notes of before.
    const before = m.asked('hc').length
    const again = m.run('start', 'EP1', 'ST01')
    assert.equal(again.status, 1, again.out)
    assert.ok(!m.asked('hc').slice(before).some((l) => /^(run|send) /.test(l)), again.out)
    const watch = m.run('watch', 'st01', 'ST01')
    assert.doesNotMatch(watch.out, /paused/)
    assert.equal(watch.status, status ? 0 : 1, watch.out)
  })
}

for (const [how, said] of [['never took its message up', []], ['took its message up and never answered', [TAKEN]]]) test(`AC245c: a paused build whose session ${how} stays paused, its notes kept, and is taken up again from them`, () => {
  const m = silent(`ac245c-never-${said.length}`)
  tells(m, ...said)
  ends(m)
  assert.match(m.run('pulse').out, /^ST01: paused/m)
  assert.match(waitingLine(m), /paused: drive\/start EP1 ST01/)
  assert.match(m.run('watch', 'st01', 'ST01').out, /ST01 is paused/)
  assert.equal(fs.readFileSync(m.at('st01', NOTES), 'utf8'), 'I was about to gate\n')
  fs.rmSync(`${m.d}/deaf`)
  started(m)
  assert.match(m.asked('hc').findLast((l) => l.startsWith('send st01 ')), /This build was paused/)
})

test('AC245c: a build whose session answered late and was paused anew is paused, by its new notes', () => {
  const m = silent('ac245c-anew')
  answersLate(m)
  m.answer('on-send', `echo 'a later word' > '${m.at('st01', NOTES)}'\necho '${live('idle')}' > "$D/session"\n`)
  const done = m.run('pause', 'ST01')
  assert.equal(done.status, 0, done.out)
  assert.match(m.run('pulse').out, /^ST01: paused/m)
  assert.equal(fs.readFileSync(m.at('st01', NOTES), 'utf8'), 'a later word\n')
})

test('AC245c: a paused build whose session never answered stays paused, its notes kept, when a pause asked of that session brings none', () => {
  const m = silent('ac245c-asked')
  const done = m.run('pause', 'ST01', '0')
  assert.equal(done.status, 1, done.out)
  assert.match(done.out, /no notes/)
  ends(m)
  assert.match(m.run('pulse').out, /^ST01: paused/m)
  assert.equal(fs.readFileSync(m.at('st01', NOTES), 'utf8'), 'I was about to gate\n')
})
