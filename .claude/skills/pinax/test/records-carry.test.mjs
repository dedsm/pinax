// The build loop's offline tests of the command that carries a clone's earlier records onto the shared branch (EP16's
// AC115e), and replaces those already on it that hold what cleaning takes out (AC116b), over planted records alone. `scripts/dev test .claude/skills/pinax/test/records-carry.test.mjs`, and every
// file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { publishedOf } from '../loop/records.mjs'
import { reportOf, world } from './harness.mjs'
import { BRANCH, HARDWARE_FIELDS, HARDWARE_WORDS, HOST, cloneOf, eventsOf, holdsName, machineOf, onBranch, person, publish, recordsIn, reportsOn, retrosOn, sharedOf } from './harness-records.mjs'

// The records a clone holds from before they were shared, as the loop then wrote them: three landed builds (two kept in
// the clone's shared folder, one in the checkout's records alone, its own minutes told from its events), a run with an
// email address in it, and a retro.
const plant = (w) => {
  const at = (h, m) => `2026-12-01T${h}:${m}:00.000Z`
  const suite = (cpu) => [{ commit: 'b'.repeat(40), wall_seconds: 60, checkout: w.work, warm: true, rust: true, phases: [{ name: 'tests', seconds: 10, cpu }], noisy: false, machine: { id: HOST, cpu: 'A CPU', cores: 8, kind: 'linux x64, 8 cores', load: 1, speed: { factor: 1 } }, suites: { loop: { count: 3, cpu, cpu_norm: cpu, critical: { name: 'a.test.mjs', cpu_norm: cpu }, tests: [{ name: 'a.test.mjs', seconds: 1, cpu, cpu_norm: cpu, share: 1 }] } } }]
  const run = (story, h, dollars, extra = {}) => ({ ...reportOf(story, { dollars, start: at(h, '00'), end: at(h, '30'), at: at(h, '31') }), suite: suite(dollars), ...extra })
  const reason = (text) => ({ risk: { predicted: { level: 'low', declared: 'low', reason: text } } })
  const reports = path.join(sharedOf(w), 'reports')
  fs.mkdirSync(reports, { recursive: true })
  const keep = (r) => fs.writeFileSync(path.join(reports, `${r.story}--${r.session}.json`), JSON.stringify(r, null, 2))
  keep(run('ST01', '10', 4, { forecast: reason('Byron asked for it, in /home/ada/notes.md, as abyron7') }))
  keep(run('ST02', '11', 6, { forecast: reason(`it ran on ${HOST}`) }))
  // Its report is in the checkout's records alone, from before the wait on CI was recorded: its events tell it.
  w.report('ST03', run('ST03', '12', 9))
  fs.writeFileSync(path.join(w.work, 'tmp', 'loop', 'ST03', 'events.jsonl'), [
    { step: 'push', at: at('12', '10'), end: at('12', '11'), exit: 0 },
    { step: 'ci', at: at('12', '11'), end: at('12', '14'), exit: 0, ok: true },
  ].map((e) => `${JSON.stringify(e)}\n`).join(''))
  keep(run('ST04', '13', 5, { status: 'stopped', forecast: reason('ask someone@example.org') }))
  fs.writeFileSync(path.join(sharedOf(w), 'retros.jsonl'), `${JSON.stringify({ at: at('11', '45'), landed: 2, crossed: [], proposals: ['P1'], test_speed: { none: 'Byron saw none' }, agent: 'a1' })}\n`)
}
const tallyOf = (c) => {
  const done = c.loop('tally', '--json')
  assert.equal(done.status, 0, done.err)
  return JSON.parse(done.out)
}
// What a tally says of the builds: which, their dollars and minutes, the retro's rhythm, and the speed of the suites
// against the machine's own before.
const countOf = (t) => ({ landed: t.landed, runs: t.runs, health: t.health, ci: t.ci.builds.map((b) => b.story), since: t.retro.landed_since, dollars: t.roles.map((r) => [r.role, r.dollars]), speed: t.speed.line.replace(/ on \S+:/, ':') })

test("ac115e: one command shows what a clone's earlier records would publish, pushes them cleaned only when told to, and adds nothing run again", () => {
  const w = world('carry', { config: (c) => (c.models.trials = []) })
  person(w, 'Ada Byron', 'abyron7', { config: true })
  plant(w)
  const before = tallyOf(w)
  assert.equal(before.landed, 3)
  assert.equal(before.health.S?.minutes, 5, "ST03's own minutes: its 8 less the 3 its events say it waited on CI")
  assert.equal(before.retro.landed_since, 1)

  // Recording a new run publishes none of the earlier ones.
  eventsOf(w, 'ST05')
  assert.equal(w.loop('report', '--story', 'ST05', '--status', 'stopped').status, 0)
  assert.deepEqual(reportsOn(w).map((r) => r.story), ['ST05'])
  const { tip } = onBranch(w)

  const shown = w.loop('records', 'carry')
  assert.equal(shown.status, 0, shown.out + shown.err)
  assert.equal(onBranch(w).tip, tip, 'shown, nothing is pushed')
  for (const name of ['ST01--session-1', 'ST02--session-1', 'ST03--session-1']) assert.ok(shown.out.includes(name), `it shows ${name}: ${shown.out}`)
  assert.match(shown.out, /1 retro/)
  // What it would publish, whole, to be read before it goes; a refused record is named where it is kept, as it is.
  const files = [...shown.out.matchAll(/(\/\S+)/g)].map((m) => m[1].replace(/[.,:;)]+$/, '')).filter((f) => fs.existsSync(f) && !f.startsWith(sharedOf(w)))
  assert.ok(files.length, `it says where what it would publish is: ${shown.out}`)
  const each = files.flatMap((f) => (fs.statSync(f).isDirectory() ? fs.readdirSync(f, { recursive: true }).map((n) => path.join(f, String(n))).filter((n) => fs.statSync(n).isFile()) : [f])).map((f) => fs.readFileSync(f, 'utf8'))
  const texts = each.join('\n')
  const shownRecords = recordsIn(each)
  // As it would go: cleaned, each record of it.
  const cleaned = (text, what) => {
    assert.deepEqual(holdsName(text, 'ada', 'byron', 'abyron7', HOST.replace(/[.]/g, '\\.')), [], what)
    assert.doesNotMatch(text, /\/home\/|\/Users\/|example\.org/, what)
  }
  cleaned(texts, 'what it shows')
  // The record it refuses is named with its field, never the value.
  assert.match(shown.out, /ST04--session-1.*forecast\.risk\.predicted\.reason/)
  assert.doesNotMatch(shown.out + texts, /someone@example/)

  const pushed = w.loop('records', 'carry', '--push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  assert.deepEqual(reportsOn(w).map((r) => r.story).sort(), ['ST01', 'ST02', 'ST03', 'ST05'])
  assert.equal(retrosOn(w).length, 1)
  const { text, tip: carried } = onBranch(w)
  cleaned(text, 'the branch')
  // What was shown is what was published, record for record.
  const published = [...reportsOn(w).filter((r) => r.story !== 'ST05'), ...retrosOn(w)]
  assert.deepEqual(published.map((r) => JSON.stringify(r)).sort(), shownRecords.map((r) => JSON.stringify(r)).sort())

  // Run again, it adds nothing.
  const again = w.loop('records', 'carry', '--push')
  assert.equal(again.status, 0, again.out + again.err)
  assert.equal(onBranch(w).tip, carried)

  // The tally over the branch alone, in a clone that ran none of them, and here, where each is still counted once.
  const away = cloneOf(w, 'away')
  const after = tallyOf(away)
  assert.deepEqual(countOf(after), countOf(before))
  assert.ok(Object.values(after.health).every((h) => Number.isFinite(h.dollars) && Number.isFinite(h.minutes)))
  assert.deepEqual(countOf(tallyOf(w)), countOf(before))
})

test('ac115e: a carried check is of the machine and checkout a later one of the same clone is, so the two are still set against each other', () => {
  const w = world('carry-identity')
  plant(w)
  assert.equal(w.loop('records', 'carry', '--push').status, 0)
  eventsOf(w, 'ST06')
  assert.equal(w.loop('report', '--story', 'ST06', '--status', 'stopped').status, 0)
  const byStory = Object.fromEntries(reportsOn(w).map((r) => [r.story, r.suite?.[0]]))
  assert.ok(byStory.ST01 && byStory.ST06, `both are on the branch: ${Object.keys(byStory)}`)
  assert.equal(byStory.ST01.machine.id, byStory.ST06.machine.id)
  assert.equal(byStory.ST01.checkout, byStory.ST06.checkout)
})

// A landed run as another machine published it before its hardware was cleaned: its machine by an identity, whole.
const theirs = (story, h, more = {}) => {
  const at = (m) => `2026-12-01T${h}:${m}:00.000Z`
  const machine = machineOf('machine-0123456789abcdef')
  return {
    ...reportOf(story, { dollars: 7, start: at('00'), end: at('30'), at: at('31') }),
    session: `theirs-${story}`,
    suite: [{ commit: 'c'.repeat(40), wall_seconds: 60, checkout: 'checkout-0123456789abcdef', warm: true, rust: true, phases: [{ name: 'tests', seconds: 10, cpu: 7 }], noisy: false, machine, suites: { loop: { count: 3, cpu: 7, cpu_norm: 7, critical: { name: 'a.test.mjs', cpu_norm: 7 }, tests: [{ name: 'a.test.mjs', seconds: 1, cpu: 7, cpu_norm: 7, share: 1 }] } } }],
    cleaned: true,
    ...more,
  }
}
// Its name on the branch and its path there; and its path in the clone that ran it.
const nameOf = (r) => `${r.story}--${publishedOf(r).run}`
const at = (r) => `reports/${nameOf(r)}.json`
const keptAt = (r) => `reports/${r.story}--${r.session}.json`

test("ac116b: a published record that holds what cleaning takes out is shown with its fields, and replaced by its cleaned copy, whichever machine wrote it, only when told to", () => {
  const w = world('carry-replace', { config: (c) => (c.models.trials = []) })
  person(w, 'Ada Byron', 'abyron7')
  const measures = { lines: { speed: ['measured on machine-0123456789abcdef (AMD Ryzen AI 9 HX 999 w/ Radeon 999M, 12 cores)'] } }
  const [hardware, named, clean] = [theirs('ST01', '10', { measures }), theirs('ST02', '11', { notes: ['seen in /home/zoe/x', 'Byron asked', `on ${HOST}`] }), theirs('ST03', '12')]
  for (const r of [named, clean]) for (const k of ['cpu', 'power', 'clock_mhz']) delete r.suite[0].machine[k]
  const retro = { at: '2026-12-01T09:00:00.000Z', landed: 0, crossed: [], proposals: [], test_speed: { none: 'at 3210 MHz none grew' }, agent: 'b1', cleaned: true }
  const tip = publish(w, { [at(hardware)]: publishedOf(hardware), [at(named)]: publishedOf(named), [at(clean)]: publishedOf(clean), 'retros/one--b1.json': retro })
  // The clone holds the first of them too, as the machine that wrote it does.
  fs.mkdirSync(path.join(sharedOf(w), 'reports'), { recursive: true })
  fs.writeFileSync(path.join(sharedOf(w), keptAt(hardware)), JSON.stringify(hardware))
  // And one the branch lacks, which waits since before its hardware was cleaned (it says it was), and goes there clean.
  const mine = { ...theirs('ST04', '13'), session: 'session-1' }
  // And one from before records were shared, which says nothing of it.
  const older = { ...theirs('ST05', '14'), session: 'session-1', cleaned: undefined }
  for (const r of [mine, older]) fs.writeFileSync(path.join(sharedOf(w), keptAt(r)), JSON.stringify(r))
  const before = tallyOf(w)
  assert.equal(before.landed, 5)

  const shown = w.loop('records', 'carry')
  assert.equal(shown.status, 0, shown.out + shown.err)
  assert.equal(onBranch(w).tip, tip, 'shown, nothing is pushed')
  const lineFor = (name) => shown.out.split('\n').find((l) => l.trim().startsWith(name)) || ''
  for (const field of ['suite[0].machine.cpu', 'suite[0].machine.power', 'suite[0].machine.clock_mhz', 'measures.lines.speed[0]']) assert.ok(lineFor(nameOf(hardware)).includes(field), `${field} is named: ${shown.out}`)
  for (const field of ['notes[0]', 'notes[1]', 'notes[2]']) assert.ok(lineFor(nameOf(named)).includes(field), `${field} is named: ${shown.out}`)
  assert.ok(shown.out.includes('test_speed.none'), shown.out)
  assert.ok(!shown.out.includes(nameOf(clean)), 'a clean one is not named')
  assert.doesNotMatch(shown.out, HARDWARE_WORDS, 'never the value')
  // Its cleaned copy, whole, to be read before it goes.
  const copy = path.join(w.work, 'tmp/loop/carry', at(hardware))
  for (const file of [copy, ...[mine, older].map((r) => path.join(w.work, 'tmp/loop/carry', at(r)))]) {
    assert.doesNotMatch(fs.readFileSync(file, 'utf8'), HARDWARE_FIELDS, file)
    assert.doesNotMatch(fs.readFileSync(file, 'utf8'), HARDWARE_WORDS, file)
  }

  const done = w.loop('records', 'carry', '--push')
  assert.equal(done.status, 0, done.out + done.err)
  const now = onBranch(w)
  assert.equal(w.sh(['git', '-C', w.remote, 'rev-parse', `${now.tip}^`]), tip, "one new commit on the branch's tip")
  assert.deepEqual(Object.keys(now.files).sort(), [at(hardware), at(named), at(clean), at(mine), at(older), 'retros/one--b1.json'].sort())
  assert.doesNotMatch(now.text, HARDWARE_FIELDS)
  assert.doesNotMatch(now.text, HARDWARE_WORDS)
  assert.deepEqual(holdsName(now.text, 'byron', 'zoe', HOST.replace(/[.]/g, '\\.')), [])
  assert.deepEqual(now.files[at(hardware)], JSON.parse(fs.readFileSync(copy, 'utf8')), 'what was shown is what was published')
  assert.deepEqual(now.files[at(clean)], publishedOf(clean))
  assert.deepEqual([now.files[at(hardware)].suite[0].machine.id, now.files[at(hardware)].suite[0].machine.cores], ['machine-0123456789abcdef', 12])

  // Run again, it adds and replaces nothing.
  const again = w.loop('records', 'carry', '--push')
  assert.equal(again.status, 0, again.out + again.err)
  assert.equal(onBranch(w).tip, now.tip)
  // Each run is counted once, here and in a clone that holds the branch alone, at the same dollars and minutes.
  assert.deepEqual(countOf(tallyOf(w)), countOf(before))
  assert.deepEqual(countOf(tallyOf(cloneOf(w, 'away'))), countOf(before))
})

test('ac116b: a published record that holds an email address or a key is named with its field and left as it is, the command exiting 1', () => {
  const w = world('carry-left')
  const key = `ghp_${'a1B2'.repeat(9)}`
  const held = theirs('ST01', '10', { notes: ['ask someone@example.org', `with ${key}`] })
  const other = theirs('ST02', '11')
  const retro = { at: '2026-12-01T09:00:00.000Z', landed: 0, crossed: [], proposals: [], test_speed: { none: 'someone@example.org saw none grow at 3210 MHz' }, agent: 'b1', cleaned: true }
  const tip = publish(w, { [at(held)]: publishedOf(held), [at(other)]: publishedOf(other), 'retros/one--b1.json': retro })
  const named = (done) => {
    assert.equal(done.status, 1, done.out + done.err)
    const said = done.out + done.err
    for (const x of [nameOf(held), 'notes[0]', 'notes[1]', 'test_speed.none']) assert.ok(said.includes(x), `${x} is named: ${said}`)
    assert.ok(!said.includes('someone@example') && !said.includes(key), `never the value: ${said}`)
  }
  named(w.loop('records', 'carry'))
  assert.equal(onBranch(w).tip, tip)
  named(w.loop('records', 'carry', '--push'))
  const { files, tip: after } = onBranch(w)
  assert.deepEqual([files[at(held)], files['retros/one--b1.json']], [publishedOf(held), retro], 'left as they are, for a person')
  assert.equal(files[at(other)].suite[0].machine.cpu, undefined, 'the one beside it is replaced')
  named(w.loop('records', 'carry', '--push'))
  assert.equal(onBranch(w).tip, after)
})

test("ac116b: a published record left for a person is not replaced by this clone's later report of its run", () => {
  const w = world('carry-left-later')
  const held = theirs('ST01', '10', { notes: ['ask someone@example.org'] })
  const other = theirs('ST02', '11')
  publish(w, { [at(held)]: publishedOf(held), [at(other)]: publishedOf(other) })
  const later = theirs('ST01', '10', { at: '2026-12-01T12:00:00.000Z' })
  for (const k of ['cpu', 'power', 'clock_mhz']) delete later.suite[0].machine[k]
  fs.mkdirSync(path.join(sharedOf(w), 'reports'), { recursive: true })
  fs.writeFileSync(path.join(sharedOf(w), keptAt(later)), JSON.stringify(later))
  const done = w.loop('records', 'carry', '--push')
  assert.equal(done.status, 1, done.out + done.err)
  const { files } = onBranch(w)
  assert.deepEqual(files[at(held)], publishedOf(held))
  assert.equal(files[at(other)].suite[0].machine.cpu, undefined)
})

test('ac116b: a published record another machine changes while the command runs is not said to be replaced, and the command exits 1', () => {
  const w = world('carry-raced')
  const git = w.sh(['bash', '-c', 'command -v git'])
  const [r, other, third] = [theirs('ST01', '10'), theirs('ST02', '11'), theirs('ST03', '12')]
  const tip = publish(w, { [at(r)]: publishedOf(r), [at(other)]: publishedOf(other), [at(third)]: publishedOf(third) })
  // One they left with hardware still, and one they cleaned themselves.
  const clean = theirs('ST03', '12', { at: '2026-12-01T12:00:00.000Z' })
  for (const k of ['cpu', 'power', 'clock_mhz']) delete clean.suite[0].machine[k]
  const theirsNow = publish(w, { [at(r)]: publishedOf({ ...r, at: '2026-12-01T12:00:00.000Z' }), [at(third)]: publishedOf(clean) })
  const ref = `refs/heads/${BRANCH}`
  w.sh(['git', '-C', w.remote, 'update-ref', ref, tip])
  // Their push lands between the command's own look at the branch and its push's.
  fs.writeFileSync(path.join(w.fake, 'bin', 'git'), `#!/usr/bin/env bash
if [[ $1 == fetch ]]; then
  echo x >>"$FAKE_DIR/fetches"
  [[ $(wc -l <"$FAKE_DIR/fetches") != 2 ]] || ${git} -C ${w.remote} update-ref ${ref} ${theirsNow}
fi
exec ${git} "$@"
`, { mode: 0o755 })
  const done = w.loop('records', 'carry', '--push')
  assert.equal(done.status, 1, done.out + done.err)
  assert.match(done.out, /replaced 1 report/)
  assert.match(done.out, new RegExp(`${nameOf(r)}[^\\n]*run it again`))
  assert.match(done.out, new RegExp(`not replaced[^\\n]*${nameOf(third)}`))
  const { files } = onBranch(w)
  assert.deepEqual(files[at(third)], publishedOf(clean))
  assert.equal(files[at(r)].at, '2026-12-01T12:00:00.000Z', 'theirs stands')
  assert.equal(files[at(other)].suite[0].machine.cpu, undefined)
})

test('ac115e: the command refuses what it does not know', () => {
  const w = world('carry-usage')
  for (const args of [[], ['push'], ['carry', '--all']]) {
    const done = w.loop('records', ...args)
    assert.equal(done.status, 2, `records ${args.join(' ')}: ${done.out}${done.err}`)
    assert.match(done.err, /records carry \[--push\]/)
  }
})
