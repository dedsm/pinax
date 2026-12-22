// The build loop's offline tests of the command that carries a clone's earlier records onto the shared branch (EP16's
// AC115e), over planted records alone. `scripts/dev test .claude/skills/pinax/test/records-carry.test.mjs`, and every
// file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { reportOf, world } from './harness.mjs'
import { HOST, cloneOf, eventsOf, holdsName, onBranch, person, recordsIn, reportsOn, retrosOn, sharedOf } from './harness-records.mjs'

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

test('ac115e: the command refuses what it does not know', () => {
  const w = world('carry-usage')
  for (const args of [[], ['push'], ['carry', '--all']]) {
    const done = w.loop('records', ...args)
    assert.equal(done.status, 2, `records ${args.join(' ')}: ${done.out}${done.err}`)
    assert.match(done.err, /records carry \[--push\]/)
  }
})
