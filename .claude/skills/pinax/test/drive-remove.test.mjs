// The build loop's offline tests of a build's worktree removed, by `drive/watch` once its story landed and by
// `drive/remove`: `scripts/dev test .claude/skills/pinax/test/drive-remove.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The machine each test builds is harness-worktrees.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { compiled, machine, started } from './harness-worktrees.mjs'

const IDLE = JSON.stringify({ state: 'live', status: { state: 'idle' } })
// A build started in a copy of main, with its session idle and a picture its last run drew.
const building = (name) => {
  const m = machine(name)
  compiled(m)
  started(m)
  m.answer('session', IDLE)
  m.put(m.at('st01', 'tmp/loop/ST01/pictures/abc/day.png'), 'PIXELS')
  m.put(m.at('st01', 'tmp/loop/ST01/events.jsonl'), '{}\n')
  return m
}
const kept = (m) => {
  const at = path.join(m.repo, 'pinax-loop/builds')
  const names = fs.existsSync(at) ? fs.readdirSync(at).filter((n) => n.startsWith('ST01')) : []
  assert.equal(names.length, 1, `the records of ST01 in ${at}: ${names}`)
  return path.join(at, names[0])
}
const gone = (m) => {
  assert.ok(!fs.existsSync(m.at('st01')) && !m.trees().includes('st01'), `the worktree is gone: ${m.trees()}`)
  assert.equal(fs.readFileSync(path.join(kept(m), 'pictures/abc/day.png'), 'utf8'), 'PIXELS')
  assert.ok(fs.existsSync(path.join(kept(m), 'events.jsonl')))
}
const stays = (m, done, why) => {
  assert.ok(fs.existsSync(m.at('st01', 'tmp/loop/ST01/events.jsonl')) && m.trees().includes('st01'), done.out)
  assert.match(done.out, why)
  assert.ok(done.out.includes(m.at('st01')), done.out)
}
// What keeps a worktree, each planted on a story that landed but for it, and how it is said.
const KEPT = {
  'its story did not land': [(m) => m.report({ status: 'stopped' }), /did not land/],
  'its report is not shared': [(m) => (m.landStory(), m.report({ shared: false })), /report is not (on|shared)/],
  'the report shared is of an earlier run that stopped': [(m) => (m.report({ status: 'stopped', id: 's0', at: '2026-12-25T10:00:00.000Z' }), m.landStory(), m.report({ shared: false })), /report is not (on|shared)/],
  'it holds a changed file': [(m) => (m.landStory(), m.report(), m.put(m.at('st01', 'src/a.txt'), 'changed\n')), /src\/a\.txt/],
  'it holds a new file': [(m) => (m.landStory(), m.report(), m.put(m.at('st01', 'src/new.txt'), 'new\n')), /src\/new\.txt/],
  'it holds a commit origin has not': [(m) => (m.landStory(), m.commitIn(m.at('st01'), { 'src/later.txt': 'l\n' }, 'fix: after it landed'), m.report()), /fix: after it landed/],
}

test('ac158c: once the story landed and its report is shared, drive/watch closes the session, keeps the records, removes the worktree and compiles main', () => {
  const m = building('ac158c')
  m.landStory()
  m.report()
  const done = m.run('watch', 'st01', 'ST01')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /its last screen/)
  assert.ok(m.asked('hc').some((l) => l.startsWith('kill st01')))
  gone(m)
  assert.ok(fs.existsSync(path.join(kept(m), 'report.json')))
  // AC158h: main is brought to where the story landed and compiled there.
  assert.equal(fs.readFileSync(m.at('main', 'target/debug/app'), 'utf8'), `main ${m.sh(['git', 'rev-parse', 'origin/main'], m.at('main'))}\n`)
  assert.ok(fs.existsSync(m.at('main', 'src/b.txt')))
})

for (const [why, [plant, said]] of Object.entries(KEPT)) {
  test(`ac158c: drive/watch leaves the worktree where ${why}, and says so`, () => {
    const m = building(`ac158c-${why.replace(/\W+/g, '-')}`)
    plant(m)
    const done = m.run('watch', 'st01', 'ST01')
    assert.equal(done.status, 0, done.out)
    stays(m, done, said)
    // Main is brought to a landing whether or not its worktree goes.
    const landed = !why.startsWith('its story')
    assert.equal(fs.existsSync(m.at('main', 'src/b.txt')), landed)
    if (landed) assert.equal(fs.readFileSync(m.at('main', 'target/debug/app'), 'utf8'), `main ${m.sh(['git', 'rev-parse', 'origin/main'], m.at('main'))}\n`)
  })
}

test('ac158h: a main that holds changes is left by drive/watch, which says so and ends as it would', () => {
  const m = building('ac158h-watch')
  m.landStory()
  m.report()
  m.put(m.at('main', 'src/a.txt'), 'changed\n')
  const done = m.run('watch', 'st01', 'ST01')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /main is left as it is/)
  assert.equal(fs.readFileSync(m.at('main', 'src/a.txt'), 'utf8'), 'changed\n')
  gone(m)
})

test('ac158d: drive/remove removes a worktree that is ready to go, its session closed and its records kept', () => {
  const m = building('ac158d')
  m.landStory()
  m.report()
  const done = m.run('remove', 'ST01')
  assert.equal(done.status, 0, done.out)
  gone(m)
  assert.ok(m.asked('hc').some((l) => l.startsWith('kill st01')))
})

test('ac158d: drive/remove leaves one that is not, saying why, and with --abandon removes it after printing what goes with it', () => {
  const m = building('ac158d-abandon')
  m.commitIn(m.at('st01'), { 'src/mine.txt': 'm\n' }, 'feat: half of it')
  m.put(m.at('st01', 'src/new.txt'), 'new\n')
  m.put(m.at('st01', 'src/a.txt'), 'changed\n')
  const refused = m.run('remove', 'ST01')
  assert.equal(refused.status, 1, refused.out)
  stays(m, refused, /did not land/)
  assert.match(refused.out, /--abandon/)
  assert.ok(!m.asked('hc').some((l) => l.startsWith('kill')), 'its session goes on')
  const done = m.run('remove', 'ST01', '--abandon')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /src\/new\.txt/)
  assert.match(done.out, /src\/a\.txt/)
  assert.match(done.out, /feat: half of it/)
  gone(m)
})

test('ac158d: a session still at work keeps its worktree, though its story landed', () => {
  const m = building('ac158d-working')
  m.landStory()
  m.report()
  m.answer('session', JSON.stringify({ state: 'live', status: { state: 'working' } }))
  const done = m.run('remove', 'ST01')
  assert.equal(done.status, 1, done.out)
  stays(m, done, /session/)
  assert.ok(!m.asked('hc').some((l) => l.startsWith('kill')), 'its session goes on')
})

test('ac158d: where herdr does not say whether the session runs, the worktree stays, with --abandon too', () => {
  const m = building('ac158d-no-answer')
  m.landStory()
  m.report()
  m.answer('hc-fails')
  for (const flag of [[], ['--abandon']]) {
    const done = m.run('remove', 'ST01', ...flag)
    assert.equal(done.status, 1, done.out)
    stays(m, done, /session/)
  }
  // One whose session is gone goes.
  m.unanswer('hc-fails')
  m.unanswer('session')
  assert.equal(m.run('remove', 'ST01').status, 0)
  gone(m)
})

test('ac158d: main, specs and a worktree drive/start did not make are never removed, with --abandon either', () => {
  const m = machine('ac158d-never')
  m.sh(['git', 'worktree', 'add', '-q', '--detach', m.at('st02'), 'main'], m.repo)
  fs.mkdirSync(m.at('st03'))
  for (const name of ['main', 'specs', 'ST02', 'ST03', '../work/st02', '']) {
    for (const flag of [[], ['--abandon']]) {
      const done = m.run('remove', name, ...flag)
      assert.notEqual(done.status, 0, `${name} ${flag}: ${done.out}`)
      if (/^\w+$/.test(name)) assert.match(done.out, /drive\/start did not make/, `${name} ${flag}`)
    }
  }
  for (const name of ['main', 'specs', 'st02', 'st03']) assert.ok(fs.existsSync(m.at(name)), name)
})
