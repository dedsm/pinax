// The build loop's offline tests of what is built, as the driver reads it from the specs: `drive/next` and the end of
// `drive/pulse`, `drive/build`, which writes the day a person said to build a story, `drive/checked`, which writes what came of
// a criterion looked at by hand, and what `drive/start` starts: `scripts/dev test
// .claude/skills/pinax/test/drive-list.test.mjs`, and every file of the folder in scripts/check.d/loop. The machine each
// test builds is harness-worktrees.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { test } from 'node:test'
import { compiled, machine, started, until } from './harness-worktrees.mjs'

const EPICS = 'docs/design/epics'
const live = (state) => JSON.stringify({ state: 'live', status: { state } })
// Epics as a commit of the specs holds them, with what the epic reader says of each (tests/tests/story.rs shows that it does).
// A story is its fields beyond `id`; `person` are the labels of those of its criteria a person checks.
const specs = (epics) => {
  const files = {}
  const said = Object.entries(epics).map(([epic, stories]) => {
    const rel = `${EPICS}/${epic.toLowerCase()}-planted.md`
    const lines = [`# ${epic}: An epic`, '', '## Stories']
    const criteria = []
    const read = stories.map(({ id, status = 'open', build = null, waits = [], owed = [], person = [] }) => {
      lines.push('')
      const start = lines.push(`### ${id}: The thing of ${id}`)
      lines.push('', ...person.map((label) => `- **${label}** \`person\`: seen by hand.`), `- **Status**: ${status}`, ...(build ? [`- **Build**: ${build}`] : []))
      criteria.push(...person.map((label) => ({ label, tag: 'person', text: `(${id}) seen by hand.` })), { label: `AC${id.slice(2)}z`, tag: 'test', text: `(${id}) shown.` })
      return { id, title: `The thing of ${id}`, status, build, waits, by_hand: person, owed: owed.map((label) => ({ label, text: 'seen by hand.' })), section: { start, end: lines.length } }
    })
    files[rel] = `${lines.join('\n')}\n`
    return { path: rel, epic, stories: read, criteria }
  })
  return { files, said: JSON.stringify({ epics: said }) }
}
const DAY = '2026-12-30'
const LIST = {
  EP1: [
    { id: 'ST01', build: DAY },
    { id: 'ST02', build: DAY, waits: ['depends on ST01, which is not done', 'waits on open decisions: its name'] },
    { id: 'ST03' },
    { id: 'ST04', build: DAY },
  ],
  EP2: [
    { id: 'ST05', build: '2026-12-29' },
    { id: 'ST06', status: 'done', build: DAY, person: ['AC6a', 'AC6b'], owed: ['AC6b'] },
    { id: 'ST07', build: DAY },
    { id: 'ST08', status: 'done', person: ['AC8a'] },
  ],
}
const holding = (name, epics = LIST) => {
  const { files, said } = specs(epics)
  const m = machine(name, files)
  m.answer('stories', said)
  return m
}
// The part of what `drive/next` prints under a heading: the lines indented under the one that says it.
const under = (out, heading) => {
  const all = out.split('\n')
  const from = all.findIndex((l) => heading.test(l) && !/^\s/.test(l))
  assert.ok(from >= 0, `${heading} in ${out}`)
  const rest = all.slice(from + 1)
  const end = rest.findIndex((l) => !/^\s+\S/.test(l))
  return rest.slice(0, end < 0 ? rest.length : end).join('\n')
}
const ids = (text) => [...new Set(text.match(/\bST\d+\b/g) || [])]
const HEADINGS = { building: /^building\b/, ready: /^to build, ready\b/, waiting: /^to build, waiting\b/, unsaid: /^open, .*no person said to build/, owed: /^owed\b/ }

test('AC235l: drive/next prints what builds, what is ready in order, what waits and for what, what no person said to build, what is owed and the load', () => {
  const m = holding('ac235l')
  compiled(m)
  started(m)
  m.answer('session-st01', live('working'))
  m.put(path.join(m.d, 'bin/claude'), '#!/bin/sh\necho "$*" >> "$D/claude"\n', 0o755)
  const before = m.asked('hc').length
  const load = os.loadavg()[0]
  const done = m.run('next')
  assert.equal(done.status, 0, done.out)
  assert.deepEqual(ids(under(done.out, HEADINGS.building)), ['ST01'])
  assert.match(under(done.out, HEADINGS.building), /working/)
  assert.deepEqual(ids(under(done.out, HEADINGS.ready)), ['ST05', 'ST04', 'ST07'], 'the day it was said first, then as the specs hold them')
  assert.match(under(done.out, HEADINGS.ready), /drive\/start EP2 ST05/)
  const waiting = under(done.out, HEADINGS.waiting)
  assert.match(waiting, /ST02.*depends on ST01, which is not done; waits on open decisions: its name/)
  assert.doesNotMatch(waiting, /ST0[13-8]\b(?!, which)/)
  assert.deepEqual(ids(under(done.out, HEADINGS.unsaid)), ['ST03'])
  assert.match(under(done.out, HEADINGS.owed), /AC6b.*ST06/)
  assert.doesNotMatch(done.out, /AC6a|AC8a|ST08/)
  const told = new RegExp(`^load: (\\d+\\.\\d)\\b.*\\b${os.availableParallelism()} cores`, 'm').exec(done.out)
  assert.ok(told, done.out)
  const [low, high] = [load, os.loadavg()[0]].sort((a, b) => a - b)
  assert.ok(Number(told[1]) >= low - 1 && Number(told[1]) <= high + 1, `${told[0]}, between ${low} and ${high}`)
  assert.ok(m.asked('dev').some((l) => l.endsWith('epic stories --at origin/main')), "the specs as origin's main holds them")
  assert.deepEqual(m.asked('hc').slice(before).filter((l) => !l.startsWith('get ')), [], 'herdr is asked, and starts and tells nothing')
  assert.deepEqual([...m.asked('claude'), ...m.asked('loop').filter((l) => /^(review|retro)/.test(l))], [], 'no agent')
})

test('AC235l: the list is of what origin holds now, and a part with nothing in it says so', () => {
  const m = machine('ac235l-none')
  const tip = m.land({ 'src/c.txt': 'c\n' })
  const done = m.run('next')
  assert.equal(done.status, 0, done.out)
  assert.equal(m.sh(['git', 'rev-parse', 'origin/main'], m.at('main')), tip)
  for (const heading of Object.values(HEADINGS)) assert.match(under(done.out, heading), /^\s+none$/)
})

test('AC235l: a story whose build is paused, or whose worktree stayed, is never offered as ready, and says how it goes on', () => {
  const m = holding('ac235l-paused')
  compiled(m)
  started(m)
  fs.rmSync(path.join(m.d, 'session'))
  m.put(m.at('st01', 'tmp/loop/ST01/paused.md'), 'what it knows\n')
  const paused = m.run('next')
  assert.doesNotMatch(under(paused.out, HEADINGS.ready), /ST01/)
  assert.match(under(paused.out, HEADINGS.waiting), /ST01.*paused.*drive\/start EP1 ST01/)
  fs.rmSync(m.at('st01', 'tmp/loop/ST01/paused.md'))
  const stayed = m.run('next')
  assert.doesNotMatch(under(stayed.out, HEADINGS.ready), /ST01/)
  assert.match(under(stayed.out, HEADINGS.waiting), /ST01.*worktree stayed/)
  // One herdr says nothing of may build still.
  m.answer('hc-fails')
  const unknown = m.run('next')
  assert.match(under(unknown.out, HEADINGS.building), /ST01.*herdr does not say/)
  assert.doesNotMatch(under(unknown.out, HEADINGS.ready), /ST01/)
})

test('AC235l: a story that builds, or is paused, with no day to be built is told where it stands, and not as one nobody asked for', () => {
  const m = holding('ac235l-no-day', { EP1: [{ id: 'ST01' }, { id: 'ST02' }] })
  compiled(m)
  started(m)
  const builds = m.run('next')
  assert.deepEqual(ids(under(builds.out, HEADINGS.building)), ['ST01'])
  assert.deepEqual(ids(under(builds.out, HEADINGS.unsaid)), ['ST02'])
  fs.rmSync(path.join(m.d, 'session'))
  m.put(m.at('st01', 'tmp/loop/ST01/paused.md'), 'what it knows\n')
  const paused = m.run('next')
  assert.match(under(paused.out, HEADINGS.waiting), /ST01.*paused/)
  assert.deepEqual(ids(under(paused.out, HEADINGS.unsaid)), ['ST02'])
})

test('AC235l: drive/pulse prints the same list, shortened, and says when the specs cannot be read', () => {
  const m = holding('ac235l-pulse')
  compiled(m)
  started(m)
  m.answer('session-st01', live('working'))
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  const lineOf = (start) => {
    const found = done.out.split('\n').filter((l) => start.test(l))
    assert.equal(found.length, 1, `${start} in ${done.out}`)
    return found[0]
  }
  assert.deepEqual(ids(lineOf(HEADINGS.building)), ['ST01'])
  assert.deepEqual(ids(lineOf(HEADINGS.ready)), ['ST05', 'ST04', 'ST07'])
  assert.match(lineOf(HEADINGS.waiting), /ST02 \(depends on ST01, which is not done; waits on open decisions: its name\)/)
  assert.deepEqual(ids(lineOf(HEADINGS.unsaid)), ['ST03'])
  assert.match(lineOf(HEADINGS.owed), /AC6b.*ST06/)
  assert.match(lineOf(/^load: /), /cores/)
  assert.doesNotMatch(done.out, /The thing of/, 'no title')
  m.answer('stories', 'error: it does not compile')
  const unread = m.run('pulse')
  assert.equal(unread.status, 0, unread.out)
  assert.match(unread.out, /what is to be built is not known/)
  assert.match(unread.out, /^main\b/m, 'the rest is told all the same')
  assert.notEqual(m.run('next').status, 0)
})

const heldBy = (m, epic) => fs.readFileSync(m.at('specs', `${EPICS}/${epic}-planted.md`), 'utf8')
const sectionOf = (text, id) => text.split(/^(?=### )/m).find((s) => s.startsWith(`### ${id}:`))
const today = () => new Date().toLocaleDateString('sv')

test('AC235k: one command writes the day a person said to build a story, for several at once, in the specs checkout', () => {
  const m = holding('ac235k', { EP1: [{ id: 'ST01' }, { id: 'ST02' }, { id: 'ST03' }], EP2: [{ id: 'ST04' }, { id: 'ST05', build: '2026-12-29' }] })
  const before = heldBy(m, 'ep1')
  const day = today()
  const done = m.run('build', 'ST01', 'ST03', 'ST04', 'ST05')
  assert.equal(done.status, 0, done.out)
  for (const [epic, id] of [['ep1', 'ST01'], ['ep1', 'ST03'], ['ep2', 'ST04']]) {
    const said = /^- \*\*Build\*\*: (.*)$/m.exec(sectionOf(heldBy(m, epic), id))
    assert.ok(said && [day, today()].includes(said[1]), `${id}: ${sectionOf(heldBy(m, epic), id)}`)
  }
  assert.doesNotMatch(sectionOf(heldBy(m, 'ep1'), 'ST02'), /Build/)
  assert.equal(heldBy(m, 'ep1').replace(/^- \*\*Build\*\*: .*\n/gm, ''), before, 'nothing else changed')
  assert.deepEqual(sectionOf(heldBy(m, 'ep2'), 'ST05').match(/Build/g).length, 1, 'said already, and left as it was')
  assert.match(done.out, /ST05.*2026-12-29/)
  assert.match(done.out, /drive\/spec-land/)
  assert.equal(m.sh(['git', 'status', '--porcelain'], m.at('main')), '', "the driver's own checkout is left alone")
})

test('AC235k: a day given is the one written, and a story that is not there, is done, or a day that is none, writes nothing', () => {
  const epics = { EP1: [{ id: 'ST01' }, { id: 'ST02', status: 'done' }] }
  const m = holding('ac235k-day', epics)
  const before = heldBy(m, 'ep1')
  for (const [args, why] of [[['ST01', 'ST99'], /ST99/], [['ST01', 'ST02'], /ST02.*done/], [['--on', '2026-02-30', 'ST01'], /2026-02-30/], [[], /usage/]]) {
    const done = m.run('build', ...args)
    assert.notEqual(done.status, 0, done.out)
    assert.match(done.out, why)
    assert.equal(heldBy(m, 'ep1'), before, String(args))
  }
  assert.equal(m.run('build', '--on', '2026-12-28', 'ST01').status, 0)
  assert.match(sectionOf(heldBy(m, 'ep1'), 'ST01'), /^- \*\*Build\*\*: 2026-12-28$/m)
})

test('AC235k, AC235n: a line goes into its story as the specs checkout holds it, whatever origin holds', () => {
  const m = holding('ac235k-specs', { EP1: [{ id: 'ST01' }, { id: 'ST02', status: 'done', person: ['AC2a'] }] })
  // A story above them that has not landed.
  const { files, said } = specs({ EP1: [{ id: 'ST09', person: ['AC9a', 'AC9b'] }, { id: 'ST01' }, { id: 'ST02', status: 'done', person: ['AC2a'] }] })
  for (const [rel, text] of Object.entries(files)) m.put(m.at('specs', rel), text)
  m.answer('stories-specs', said)
  assert.equal(m.run('build', 'ST01').status, 0)
  assert.match(sectionOf(heldBy(m, 'ep1'), 'ST01'), /^- \*\*Build\*\*: /m)
  for (const [rel, text] of Object.entries(files)) m.put(m.at('specs', rel), text)
  assert.equal(m.run('checked', 'ST02', 'AC2a', 'seen').status, 0)
  assert.match(sectionOf(heldBy(m, 'ep1'), 'ST02'), /^- \*\*Checked\*\*: AC2a, /m)
  assert.equal(heldBy(m, 'ep1').match(/Checked|Build/g).length, 1)
})

test('AC235k: drive/start refuses an open story no person said to build, by what origin holds, and makes nothing', () => {
  const m = machine('ac235k-start')
  m.answer('story', JSON.stringify({ story: { id: 'ST01', status: 'open', build: null } }))
  const done = m.run('start', 'EP1', 'ST01')
  assert.equal(done.status, 1, done.out)
  assert.match(done.out, /no person said to build ST01/)
  assert.match(done.out, /drive\/build ST01/)
  assert.ok(!m.trees().includes('st01') && !fs.existsSync(m.at('st01')))
  assert.deepEqual(m.asked('hc'), [])
  assert.ok(m.asked('dev').includes('main epic EP1 --story ST01 --at origin/main'), m.asked('dev').join('\n'))
  m.unanswer('story')
  started(m)
})

test('AC235k: a paused story is taken up again with no such day', () => {
  const m = machine('ac235k-paused')
  compiled(m)
  started(m)
  fs.rmSync(path.join(m.d, 'session'))
  m.put(m.at('st01', 'tmp/loop/ST01/paused.md'), 'what it knows\n')
  m.answer('story', JSON.stringify({ story: { id: 'ST01', status: 'open', build: null } }))
  started(m)
})

test('AC235m: drive/start goes on as the watch of the build it started, to its end, and ends as the build did', async () => {
  for (const [name, ends, status] of [
    ['report', live('idle'), 0],
    ['no-report', JSON.stringify({ state: 'exited' }), 1],
  ]) {
    const m = machine(`ac235m-${name}`)
    compiled(m)
    m.answer('follow-watch')
    const start = m.beside('start', 'EP1', 'ST01')
    await until('the watch', () => m.asked('hc').some((l) => / --timeout 600 /.test(`${l} `)))
    assert.match(start.said(), /^started ST01 /m, 'the start is said while the build goes on')
    assert.equal(start.child.exitCode, null, 'and is not over')
    if (!status) m.put(path.join(m.repo, 'pinax-loop/reports/ST01--s1.json'), JSON.stringify({ story: 'ST01', status: 'stopped', line: 'feat ST01: stopped' }))
    m.answer('session', ends)
    const done = await start
    assert.equal(done.status, status, done.out)
    assert.match(done.out, /its last screen/)
    assert.match(done.out, status ? /ST01 has no report/ : /feat ST01: stopped/)
  }
})

test('AC235t: a session that takes up its first message after a while is started once it did', () => {
  const m = machine('ac235t-late')
  compiled(m)
  m.answer('late', '0.4')
  started(m)
})

test('AC235t: a session that does not take up its first message is not said to be started, and ends the start at 1', () => {
  const m = machine('ac235t')
  compiled(m)
  m.answer('deaf')
  const done = m.run('start', 'EP1', 'ST01')
  assert.equal(done.status, 1, done.out)
  assert.doesNotMatch(done.out, /^started/m)
  assert.match(done.out, /ST01.*(has not|did not) take[n]? up/)
  assert.match(done.out, /hc read st01/)
  assert.ok(m.trees().includes('st01'), 'what is there is left to be looked at')
  assert.ok(!m.asked('hc').some((l) => / --timeout 600 /.test(`${l} `)), 'no watch of it')
})

test('AC235t: a paused story whose session does not take up its first message stays paused, and is told how to go on with nothing lost', () => {
  const m = machine('ac235t-paused')
  compiled(m)
  started(m)
  fs.rmSync(path.join(m.d, 'session'))
  m.put(m.at('st01', 'tmp/loop/ST01/paused.md'), 'what it knows\n')
  m.put(m.at('st01', 'src/a.txt'), 'half done\n')
  m.answer('deaf')
  const done = m.run('start', 'EP1', 'ST01')
  assert.equal(done.status, 1, done.out)
  assert.match(done.out, /ST01.*(has not|did not) take[n]? up/)
  assert.doesNotMatch(done.out, /--abandon/)
  assert.match(done.out, /drive\/start EP1 ST01/)
  assert.equal(fs.readFileSync(m.at('st01', 'tmp/loop/ST01/paused.md'), 'utf8'), 'what it knows\n')
  // As it says: its session closed, the same start takes it up.
  fs.rmSync(path.join(m.d, 'session'))
  m.unanswer('deaf')
  started(m)
  assert.equal(fs.readFileSync(m.at('st01', 'src/a.txt'), 'utf8'), 'half done\n')
})

const BY_HAND = { EP1: [{ id: 'ST01', status: 'done', build: DAY, person: ['AC1a', 'AC1b'], owed: ['AC1a', 'AC1b'] }, { id: 'ST02', person: ['AC2a'] }, { id: 'ST03', status: 'done', person: ['AC3a', 'AC3b'] }] }

test('AC235n: one command records the day a criterion was looked at and what came of it, in the specs checkout', () => {
  const m = holding('ac235n', BY_HAND)
  const before = heldBy(m, 'ep1')
  const done = m.run('checked', 'ST01', 'AC1a', 'it opened,\n  with a warning')
  assert.equal(done.status, 0, done.out)
  const said = /^- \*\*Checked\*\*: AC1a, (\S+): (.*)$/m.exec(sectionOf(heldBy(m, 'ep1'), 'ST01'))
  assert.ok(said, heldBy(m, 'ep1'))
  assert.equal(said[1], today())
  assert.equal(said[2], 'it opened, with a warning')
  assert.equal(heldBy(m, 'ep1').replace(/^- \*\*Checked\*\*: .*\n/gm, ''), before)
  assert.match(done.out, /drive\/spec-land/)
  assert.equal(m.run('checked', '--on', '2026-12-29', 'ST03', 'AC3a', 'seen').status, 0, 'one of a story landed before')
  assert.match(heldBy(m, 'ep1'), /^- \*\*Checked\*\*: AC3a, 2026-12-29: seen$/m)
})

test('AC235n: criteria of a story landed before are owed once they are named to it', () => {
  const m = holding('ac235n-named', BY_HAND)
  const done = m.run('checked', '--owed', 'ST03', 'AC3a', 'AC3b')
  assert.equal(done.status, 0, done.out)
  assert.match(sectionOf(heldBy(m, 'ep1'), 'ST03'), /^- \*\*Owed\*\*: AC3a, AC3b$/m)
})

test('AC235n: a criterion no person checks, of a story not landed or not there, or with nothing that came of it, writes nothing', () => {
  const m = holding('ac235n-refused', BY_HAND)
  const before = heldBy(m, 'ep1')
  for (const [args, why] of [
    [['ST01', 'AC01z', 'seen'], /AC01z/],
    [['ST01', 'AC2a', 'seen'], /AC2a/],
    [['ST02', 'AC2a', 'seen'], /ST02.*(open|landed)/],
    [['ST99', 'AC1a', 'seen'], /ST99/],
    [['ST01', 'AC1a'], /usage/],
    [['ST01', 'AC1a', '  '], /usage/],
    [['--on', 'soon', 'ST01', 'AC1a', 'seen'], /soon/],
    [['--owed', 'ST03', 'AC9'], /AC9/],
  ]) {
    const done = m.run('checked', ...args)
    assert.notEqual(done.status, 0, `${args}: ${done.out}`)
    assert.match(done.out, why)
    assert.equal(heldBy(m, 'ep1'), before, String(args))
  }
})
