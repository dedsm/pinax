// The build loop's offline tests of the retro that judges the driver too: what its session cost, what it left waiting,
// the builds that stopped or stood still, the rounds of review its changes of the specs took, what the proposer is told
// and asked of its skill, and what of all that is published.
// `scripts/dev test .claude/skills/pinax/test/driver-judged.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { ANSWERS, CHECKOUT, LOOP, assessed, atBase, landChange, lineOf, proposalsOf, reportOf, request, retroBrief, retroBy, tallied, toolResult, usage, world } from './harness.mjs'
import { onBranch, retrosOn, sharedOf } from './harness-records.mjs'

// What a tally holds of the driver.
const judged = (tally) => {
  assert.ok(tally.driver, `the tally holds the driver: ${Object.keys(tally)}`)
  return tally.driver
}
const DRIVE = '.claude/skills/pinax/drive'
const SKILL = '.claude/skills/pinax/skills/drive/SKILL.md'
const LAST = '2026-12-20T00:00:00.000Z'
const at = (time) => `2026-12-20T${time}:00.000Z`
// The last retro, held at LAST.
const retroHeld = (w) => {
  fs.mkdirSync(sharedOf(w), { recursive: true })
  fs.writeFileSync(path.join(sharedOf(w), 'retros.jsonl'), `${JSON.stringify({ at: LAST, landed: 0, crossed: [], proposals: [], agent: 'b1', cleaned: true })}\n`)
}
const since = (name, options) => {
  const w = world(name, options)
  retroHeld(w)
  return w
}
const said = (time, text) => ({ type: 'user', timestamp: at(time), message: { role: 'user', content: text } })
// A request of $1 at the config's prices, that runs a command when one is given, and that command's result.
const DOLLAR = { ...usage(0, 50000, 0), input_tokens: 0 }
const spends = (id, time, command) =>
  command
    ? [request(id, at(time), DOLLAR, [{ type: 'tool_use', id: `t-${id}`, name: 'Bash', input: { command } }]), toolResult(`t-${id}`, at(time), 'done')]
    : [request(id, at(time), DOLLAR)]
const projectOf = (w) => path.join(w.env.CLAUDE_CONFIG_DIR, 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'))
const transcriptAt = (w, rel, lines) => {
  const file = path.join(projectOf(w), rel)
  fs.mkdirSync(path.dirname(file), { recursive: true })
  fs.writeFileSync(file, `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
}
// A step of the loop as the driver runs it, in the checkout of the specs beside its own.
const inSpecs = (w, ...args) => {
  const specs = path.join(path.dirname(w.work), 'specs')
  if (!fs.existsSync(specs)) w.sh(['git', 'worktree', 'add', '-q', '-b', 'specs', specs, 'origin/main'])
  const done = spawnSync(process.execPath, [path.join(specs, '.claude/skills/pinax/loop/loop.mjs'), ...args, '--json'], { cwd: specs, env: w.env, encoding: 'utf8' })
  assert.equal(done.status, 0, done.err || done.stderr)
  return { out: JSON.parse(done.stdout), text: done.stderr }
}
// The driver's session of a morning: a build started and what came of it, a look, a change of the specs, a retro, and a talk.
const morning = [
  said('01:00', 'build it'),
  ...spends('m1', '01:00', `${DRIVE}/start EP1 ST01`),
  ...spends('m2', '01:01'),
  said('02:00', 'look'),
  ...spends('m3', '02:00', `cd /somewhere && ${DRIVE}/pulse`),
  said('03:00', 'write the story'),
  ...spends('m4', '03:00', 'cat docs/design/epics/index.md'),
  ...spends('m5', '03:01', `${DRIVE}/spec reset`),
  ...spends('m6', '03:02', `${DRIVE}/spec-land 30`),
  said('04:00', 'hold the retro'),
  ...spends('m7', '04:00', `${DRIVE}/spec retro run`),
  said('05:00', 'why is it so?'),
  ...spends('m8', '05:00', `grep -rn ${DRIVE}/start docs`),
]
const kindsOf = (cost) => Object.fromEntries(Object.entries(cost.by_kind).filter(([, k]) => k.requests).map(([name, k]) => [name, k.dollars]))

test("AC241a: the tally says what the driver's session cost since the last retro, by kind of work", () => {
  const w = since('ac241a-cost')
  const before = { ...spends('m0', '00:00', `${DRIVE}/pulse`)[0], timestamp: '2026-12-19T23:00:00.000Z' }
  transcriptAt(w, 'driver.jsonl', [before, ...morning, morning[1]])
  transcriptAt(w, 'driver/subagents/agent-a1.jsonl', [said('05:30', 'read it'), ...spends('a1', '05:30')])
  // The session that took over from it, and one in the same checkout that drove nothing.
  transcriptAt(w, 'next.jsonl', [said('07:00', 'drive on'), ...spends('n1', '07:00', `bash ${DRIVE}/pulse`)])
  transcriptAt(w, 'other.jsonl', [said('06:00', 'what is this?'), ...spends('o1', '06:00', 'git log')])
  // Where the skill has the tally run: a checkout beside the driver's.
  const { out, text } = inSpecs(w, 'tally')
  const { cost } = judged(out)
  assert.equal(cost.sessions, 2)
  assert.equal(cost.dollars, 10, 'each request once, from the last retro on, its agent with it')
  assert.deepEqual(kindsOf(cost), { builds: 2, looks: 2, specs: 3, retros: 1, other: 1, agents: 1 })
  const line = lineOf(text, 'driver', '$10.00')
  for (const part of ['builds $2.00', 'specs $3.00', 'retros $1.00']) assert.ok(line.includes(part), line)
  assert.ok(!out.undeclared.includes('driver') && out.measures.some((m) => m.key === 'driver'), 'declared with the decision it serves')
})

test("AC241a: each of the driver's scripts is of a kind of work the figures tell, however it is run", () => {
  const { work } = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')).retro.driver
  assert.deepEqual(Object.keys(work).toSorted(), fs.readdirSync(path.join(CHECKOUT, DRIVE)).filter((n) => !n.includes('.')).toSorted())
  const w = since('ac241a-kinds')
  transcriptAt(w, 'driver.jsonl', [
    ...[`timeout 60 ${DRIVE}/pulse`, `git fetch -q && A=1 ${DRIVE}/pulse | tail -3`, `sh ${DRIVE}/pulse`].flatMap((command, i) => [said(`01:0${i}`, 'look'), ...spends(`m${i}`, `01:0${i}`, command)]),
    said('02:00', 'read it'),
    ...spends('m9', '02:00', `cat ${DRIVE}/pulse`),
  ])
  assert.deepEqual(kindsOf(judged(tallied(w).out).cost), { looks: 3, other: 1 })
})

test('AC241a: a request of the driver at no known price is said to be, and the rest is told', () => {
  const w = since('ac241a-unpriced')
  const strange = spends('m9', '06:00')[0]
  transcriptAt(w, 'driver.jsonl', [...morning, { ...strange, message: { ...strange.message, model: 'claude-unheard-9' } }])
  const { out, text } = tallied(w)
  const { cost } = judged(out)
  assert.equal(cost.dollars, 8)
  assert.deepEqual(cost.unpriced, ['claude-unheard-9'])
  assert.match(lineOf(text, 'claude-unheard-9', 'driver'), /not known/)
})

const story = (id, { status = 'open', build = '2026-12-19', depends = 'nothing', decisions = 'none' } = {}) =>
  `### ${id}: A story\n\nIt does it.\n\n- **Status**: ${status}\n- **Depends on**: ${depends}\n- **Open decisions**: ${decisions}\n${build ? `- **Build**: ${build}\n` : ''}`
// The base's epic as a commit of that time leaves it.
const epicAt = (w, time, ...stories) => {
  w.env.GIT_COMMITTER_DATE = time
  atBase(w, { 'docs/design/epics/ep01-a.md': `# EP1: An epic\n\n${stories.join('\n')}` }, `docs(specs): the epic at ${time}`)
  delete w.env.GIT_COMMITTER_DATE
}
const begun = (w, id, start, more = {}) => w.report(id, { ...reportOf(id, { start, end: start, at: start, status: 'landed' }), ...more })

const eventsIn = (dir, id, steps) => {
  const file = path.join(dir, 'events.jsonl')
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(file, `${steps.map(([step, from, to, session = id]) => JSON.stringify({ step, at: at(from), end: at(to), exit: 0, session })).join('\n')}\n`)
}

test('AC241a: the tally says how long each ready story that was to be built waited for its start', () => {
  const w = since('ac241a-waits')
  epicAt(w, '2026-12-19T20:00:00Z', story('ST01'), story('ST02', { build: null }), story('ST03', { depends: 'ST01' }), story('ST04', { decisions: 'the colour' }), story('ST05'), story('ST06', { build: null }), story('ST07'), story('ST08'))
  epicAt(w, '2026-12-20T02:00:00Z', story('ST01', { status: 'done' }), story('ST02'), story('ST03', { depends: 'ST01' }), story('ST04', { decisions: 'the colour' }), story('ST05'), story('ST06', { build: null }), story('ST07', { status: 'done' }), story('ST08'))
  // ST01 was ready from before the last retro, ST02 once a person said so, ST03 once what it depends on landed; ST04 and
  // ST05 have not begun, ST04 not ready; no person said to build ST06; ST07 began before the last retro; ST08
  // builds still, with no report yet.
  begun(w, 'ST01', '2026-12-20T01:00:00Z')
  begun(w, 'ST02', '2026-12-20T02:30:00Z')
  begun(w, 'ST03', '2026-12-20T04:00:00Z')
  begun(w, 'ST06', '2026-12-20T05:00:00Z')
  begun(w, 'ST07', '2026-12-19T21:00:00Z')
  eventsIn(path.join(w.work, 'tmp/loop/ST08'), 'a', [['brief', '03:00', '03:01']])
  const { out, text } = tallied(w)
  const { waits } = judged(out)
  assert.deepEqual(waits.started, [{ story: 'ST01', minutes: 300 }, { story: 'ST02', minutes: 30 }, { story: 'ST03', minutes: 120 }, { story: 'ST08', minutes: 420 }])
  assert.deepEqual(waits.waiting.map((x) => x.story), ['ST05'], 'ready, and not begun yet')
  assert.deepEqual(waits.not_known, ['ST06'])
  const line = lineOf(text, 'driver', 'ST01 300 min')
  assert.ok(line.includes('median 210 min'), line)
  assert.match(lineOf(text, 'driver', 'ST05'), /still wait/)
  assert.match(lineOf(text, 'driver', 'ST06'), /not known/)
})

test('AC241a: a story whose build was given up waits again from then, until it is started again or still', () => {
  const w = since('ac241a-again')
  epicAt(w, '2026-12-19T10:00:00Z', story('ST01'), story('ST02'))
  const kept = (name, from, to) => {
    const dir = path.join(sharedOf(w), 'builds', name)
    fs.mkdirSync(dir, { recursive: true })
    fs.writeFileSync(path.join(dir, 'events.jsonl'), `${JSON.stringify({ step: 'brief', at: from, end: to, exit: 0, session: 'a' })}\n`)
  }
  // Both builds were given up before the last retro, two hours after they began; ST01 was started again.
  for (const id of ['ST01', 'ST02']) kept(`${id}--20261219T140000`, '2026-12-19T12:00:00.000Z', '2026-12-19T14:00:00.000Z')
  eventsIn(path.join(w.work, 'tmp/loop/ST01'), 'a', [['brief', '01:00', '01:01']])
  const { waits } = judged(tallied(w).out)
  assert.deepEqual(waits.started, [{ story: 'ST01', minutes: 660 }])
  assert.deepEqual(waits.waiting.map((x) => x.story), ['ST02'])
})

test('AC241a: a silence the last retro fell in is told whole, that of a build with no step since among them', () => {
  const w = since('ac241a-across')
  const early = (step) => ({ step, at: '2026-12-19T23:00:00.000Z', end: '2026-12-19T23:00:00.000Z', exit: 0, session: 'a' })
  const kept = (id, ...events) => {
    const dir = path.join(w.work, 'tmp/loop', id)
    fs.mkdirSync(dir, { recursive: true })
    fs.writeFileSync(path.join(dir, 'events.jsonl'), `${events.map((e) => JSON.stringify(e)).join('\n')}\n`)
  }
  kept('ST01', early('brief'), { ...early('red'), at: at('03:00'), end: at('03:01') }, { ...early('report'), at: at('03:02'), end: at('03:03') })
  kept('ST02', early('brief'))
  // One that ended before the last retro is none of this one's.
  kept('ST03', { ...early('brief'), at: '2026-12-19T20:00:00.000Z', end: '2026-12-19T20:00:00.000Z' }, early('report'))
  const { still, builds } = judged(tallied(w).out).builds
  const told = Object.fromEntries(still.map((x) => [x.story, x.minutes]))
  assert.equal(builds, 2)
  assert.equal(told.ST01, 240)
  assert.ok(told.ST02 > 240, JSON.stringify(told))
})

test('AC241a: the tally says which builds stopped or went an hour with no step, and the rounds of review each change of the specs took', () => {
  const w = since('ac241a-builds')
  const run = (id, more) => begun(w, id, at('01:00'), { at: at('09:00'), session: `s-${id}`, ...more })
  const here = (id) => path.join(w.work, 'tmp/loop', id)
  // ST11 stood still for 90 minutes; the check of ST12 took 90 and its
  // review 100, with a short step beside it, a step all along; ST13's
  // session ended unnoticed, and another took it up hours later; ST14 stopped, its records gone with its worktree; ST15's
  // are kept in the clone; ST16 builds still, silent since; ST17 stood still for just under an hour, ST18 for just over
  // one; ST19 was paused, which reported it stopped, and taken up again.
  eventsIn(here('ST11'), 'a', [['brief', '01:00', '01:01'], ['red', '02:31', '02:32'], ['gate', '02:40', '02:45']])
  eventsIn(here('ST13'), 'a', [['brief', '01:00', '01:01'], ['red', '05:00', '05:01', 'b']])
  eventsIn(path.join(sharedOf(w), 'builds', 'ST15--20261220T090000'), 'a', [['brief', '01:00', '01:10'], ['red', '03:10', '03:20']])
  eventsIn(here('ST16'), 'a', [['brief', '01:00', '01:01'], ['red', '01:20', '01:21']])
  eventsIn(here('ST17'), 'a', [['brief', '01:00', '01:01'], ['red', '02:00', '02:01']])
  eventsIn(here('ST18'), 'a', [['brief', '01:00', '01:01'], ['red', '02:02', '02:03']])
  eventsIn(here('ST19'), 'a', [['brief', '01:00', '01:01'], ['report', '01:30', '01:31'], ['red', '05:00', '05:01', 'b']])
  eventsIn(here('ST12'), 'a', [['brief', '01:00', '01:01'], ['gate', '01:30', '03:00'], ['review answer', '04:40', '04:41'], ['review run', '03:10', '04:50']])
  for (const id of ['ST11', 'ST12', 'ST13', 'ST15', 'ST17', 'ST18', 'ST19']) run(id)
  const stopped = { ...reportOf('ST19', { status: 'stopped', start: at('01:00'), end: at('01:31'), at: at('01:31') }), session: 'paused' }
  fs.mkdirSync(path.join(sharedOf(w), 'reports'), { recursive: true })
  fs.writeFileSync(path.join(sharedOf(w), 'reports', 'ST19--paused.json'), JSON.stringify(stopped))
  run('ST14', { status: 'stopped' })
  begun(w, 'ST10', '2026-12-19T01:00:00Z', { status: 'stopped' })
  const reads = (...kinds) => ({ findings: 0, reads: kinds.map((kind) => ({ kind, read: 1, dollars: 1, severities: {} })) })
  run('spec-aaaaaaaaaaaa', { review: reads('spec', 'spec', 'architecture', 'spec') })
  run('spec-bbbbbbbbbbbb', { review: reads('spec') })
  run('spec-cccccccccccc', { review: { findings: 0 } })
  const { out, text } = tallied(w)
  const { builds, spec_rounds } = judged(out)
  assert.deepEqual(builds.stopped.toSorted(), ['ST14', 'ST19'])
  const still = Object.fromEntries(builds.still.map((x) => [x.story, x.minutes]))
  const { ST16: silent, ...over } = still
  assert.deepEqual(over, { ST11: 90, ST13: 239, ST15: 120, ST18: 61 })
  assert.ok(silent > 60, `the silence of a build that goes on: ${JSON.stringify(still)}`)
  assert.deepEqual(builds.not_known, ['ST14'])
  assert.deepEqual(spec_rounds.read.map((c) => c.rounds).toSorted(), [1, 3])
  assert.deepEqual(spec_rounds.not_known, ['spec-cccccccccccc'])
  assert.match(lineOf(text, 'driver', 'stopped'), /ST14/)
  assert.match(lineOf(text, 'driver', 'an hour'), /ST15 120 min/)
  assert.match(lineOf(text, 'driver', 'rounds'), /spec-aaaaaaaaaaaa 3/)
})

test('AC245c: a build taken up again since its pause is told as one that goes on, and one paused since is not', () => {
  const w = since('ac245c-judged')
  const opened = path.join(w.work, w.sh(['git', 'rev-parse', '--git-dir']).trim(), 'pinax-session')
  fs.writeFileSync(opened, 'again\n')
  transcriptAt(w, 'again.jsonl', [said('02:00', '/pinax:feat EP1 ST01'), ...spends('m1', '02:00')])
  const began = fs.statSync(opened).mtimeMs / 1000
  for (const [id, written] of [['ST01', began - 60], ['ST02', began + 60]]) {
    const dir = path.join(w.work, 'tmp/loop', id)
    eventsIn(dir, 'a', [['brief', '01:00', '01:01']])
    fs.writeFileSync(path.join(dir, 'paused.md'), 'what it knows\n')
    fs.utimesSync(path.join(dir, 'paused.md'), written, written)
  }
  const { still } = judged(tallied(w).out).builds
  assert.deepEqual(still.map((x) => x.story), ['ST01'])
})

// The figures count what they say (ST246).
const keptIn = (w, name, from) => fs.cpSync(from, path.join(sharedOf(w), 'builds', name), { recursive: true })
test('AC246a: a story whose build was stopped or paused, its worktree still there, waits from the end of that build', () => {
  const w = since('ac246a')
  epicAt(w, '2026-12-19T10:00:00Z', ...['ST01', 'ST02', 'ST03', 'ST04', 'ST05', 'ST06'].map((id) => story(id)))
  const here = (id) => path.join(w.work, 'tmp/loop', id)
  // ST01 stopped, and so did ST02, whose build then went on; ST03 is paused and reported, ST04 paused with no report;
  // ST05, paused and reported as ST03 was, was taken up again and has run no step yet; ST06
  // reported while its change waited to land.
  const stopped = [['brief', '01:00', '01:01'], ['red', '01:20', '01:21'], ['report', '02:00', '02:01']]
  for (const id of ['ST01', 'ST03', 'ST05', 'ST06']) eventsIn(here(id), 'a', stopped)
  eventsIn(here('ST02'), 'a', [...stopped, ['gate', '02:30', '02:31']])
  eventsIn(here('ST04'), 'a', stopped.slice(0, 2))
  for (const id of ['ST01', 'ST02']) begun(w, id, at('01:00'), { status: 'stopped', at: at('02:01') })
  begun(w, 'ST06', at('01:00'), { status: 'built', at: at('02:01') })
  const opened = path.join(w.work, w.sh(['git', 'rev-parse', '--git-dir']).trim(), 'pinax-session')
  fs.writeFileSync(opened, 'again\n')
  transcriptAt(w, 'again.jsonl', [said('02:10', '/pinax:feat EP1 ST05'), ...spends('m1', '02:10')])
  const again = Date.parse(at('02:10')) / 1000
  fs.utimesSync(opened, again, again)
  const noted = (id, time) => {
    const notes = path.join(here(id), 'paused.md')
    fs.writeFileSync(notes, 'what it knows\n')
    fs.utimesSync(notes, Date.parse(at(time)) / 1000, Date.parse(at(time)) / 1000)
  }
  noted('ST03', '04:11')
  noted('ST04', '04:11')
  noted('ST05', '01:59')
  const from = (time) => (Date.now() - Date.parse(at(time))) / 60000
  const ends = { ST01: '02:01', ST03: '02:01', ST04: '01:21' }
  const least = Object.fromEntries(Object.entries(ends).map(([id, end]) => [id, from(end)]))
  const { out, text } = tallied(w)
  const { waits } = judged(out)
  assert.deepEqual(waits.waiting.map((x) => x.story), Object.keys(ends))
  const minutes = Object.fromEntries(waits.waiting.map((x) => [x.story, x.minutes]))
  // Told in whole minutes.
  for (const [id, end] of Object.entries(ends)) assert.ok(minutes[id] >= least[id] - 0.5 && minutes[id] <= from(end) + 0.5, `${id} waits from its build's end, ${end}: ${minutes[id]} min`)
  assert.match(lineOf(text, 'driver', 'still wait'), /ST01 \d+ min, ST03 \d+ min, ST04 \d+ min/)
})

// How a shell runs a script of the driver's, and the kind of work each is.
const RUNS = [
  [`"${DRIVE}/pulse"`, 'looks', 'quoted'],
  [`'${DRIVE}/pulse' --all`, 'looks', 'quoted'],
  [`"$(git rev-parse --show-toplevel)/${DRIVE}/pulse"`, 'looks', 'quoted, its folder asked for'],
  [`D=${DRIVE}; $D/pulse`, 'looks', 'its folder in a variable'],
  [`D="${DRIVE}" && "\${D}/pulse" | tail -3`, 'looks', 'its folder in a variable, quoted'],
  [`S=${DRIVE}/spec\n$S reset && git -C ../specs status`, 'specs', 'named by a variable'],
  [`export S=${DRIVE}/spec; $S retro run`, 'retros', 'named by an exported variable'],
  [`(${DRIVE}/pulse)`, 'looks', 'in a subshell'],
  [`(cd ../main && ${DRIVE}/pulse) 2>&1 | tail -3`, 'looks', 'in a subshell'],
  [`out=$(${DRIVE}/pulse 2>&1); echo "$out"`, 'looks', 'in a substitution'],
  [`echo "now: $(${DRIVE}/pulse | head -1)"`, 'looks', 'in a quoted substitution'],
  [`echo \`${DRIVE}/pulse\``, 'looks', 'in backquotes'],
  [`bash -c '${DRIVE}/pulse | tail -3'`, 'looks', 'in a shell of its own'],
  [`for n in 1 2 3; do ${DRIVE}/pulse; done`, 'looks', 'in a loop'],
  [`for s in pulse; do ${DRIVE}/$s; done`, 'looks', "named by a loop's variable"],
  [`while ! ${DRIVE}/pulse; do sleep 5; done`, 'looks', "a loop's condition"],
  [`until false\ndo\n  ${DRIVE}/pulse\ndone`, 'looks', 'in a loop of several lines'],
  [`if ${DRIVE}/pulse; then echo yes; fi`, 'looks', 'a condition'],
  [`if true; then echo no; else ${DRIVE}/pulse; fi`, 'looks', 'under a condition'],
  [`[[ -d tmp ]] && { ${DRIVE}/pulse; }`, 'looks', 'under a condition, in a group'],
  [`case $x in\n  a) ${DRIVE}/pulse ;;\nesac`, 'looks', 'under a case'],
  [`S=${DRIVE}/spec; for n in 1 2; do out=$("$S" next | tail -1); if grep -q ready <<<"$out"; then break; fi; done`, 'specs', 'all of these'],
]
// What only names one, or writes it down, runs none.
const RUNS_NONE = [
  [`S=${DRIVE}/pulse; cat "$S"`, null, 'read, by a variable'],
  [`for f in ${DRIVE}/pulse; do wc -l $f; done`, null, 'read in a loop'],
  [`git commit -m "a look; ${DRIVE}/pulse says it"`, null, 'in a message'],
  [`echo 'first | ${DRIVE}/pulse; $(${DRIVE}/pulse)'`, null, 'in quotes that run nothing'],
  [`cat > notes.md <<'E'\n${DRIVE}/pulse\n\`${DRIVE}/pulse\`\nE`, null, 'in a here-document'],
  [`true # ; ${DRIVE}/pulse`, null, 'in a comment'],
]
test("AC246b: a script of the driver's is counted as its kind of work however the shell runs it, and one only named is not", () => {
  const w = since('ac246b')
  // Each in a session of its own, which drove by that request alone or did not drive, at twice the price of the one
  // before: what a kind of work cost says which of them it holds.
  const cases = [...RUNS, ...RUNS_NONE]
  cases.forEach(([command], i) => {
    const [asked, result] = spends(`r${i}`, '01:00', command)
    const priced = { ...asked, message: { ...asked.message, usage: Object.fromEntries(Object.entries(asked.message.usage).map(([k, n]) => [k, typeof n === 'number' ? n * 2 ** i : n])) } }
    transcriptAt(w, `run-${i}.jsonl`, [said('01:00', 'on'), priced, result])
  })
  const { cost } = judged(tallied(w).out)
  const named = ([command, , how]) => `${how}: ${command}`
  const held = Object.fromEntries(Object.entries(kindsOf(cost)).map(([kind, dollars]) => [kind, cases.filter((_, i) => Math.floor(dollars / 2 ** i) % 2).map(named)]))
  const wanted = Object.fromEntries(Object.entries(Object.groupBy(RUNS, ([, kind]) => kind)).map(([kind, runs]) => [kind, runs.map(named)]))
  assert.deepEqual(held, wanted)
  assert.equal(cost.sessions, RUNS.length)
})

// The PATH of a shell outside the dev shell: it has nix where `nix` is given, a stand-in whose dev shell has shfmt.
const outside = (w, { nix } = {}) => {
  const has = (tool) => (dir) => fs.existsSync(path.join(dir, tool))
  const dirs = process.env.PATH.split(':')
  const real = dirs.find(has('shfmt'))
  assert.ok(real, 'the tests run where shfmt is')
  // A folder that holds either holds other tools too, so it is seen through links to those.
  const seen = dirs.filter((d) => has('shfmt')(d) || has('nix')(d)).map((dir, i) => {
    const at = path.join(w.fake, `seen-${i}`)
    fs.mkdirSync(at, { recursive: true })
    for (const n of fs.readdirSync(dir).filter((n) => !['shfmt', 'nix'].includes(n))) fs.symlinkSync(path.join(dir, n), path.join(at, n))
    return [dir, at]
  })
  const links = new Map(seen)
  w.env.PATH = [path.join(w.fake, 'bin'), ...dirs.map((d) => links.get(d) || d)].join(':')
  if (!nix) return
  const shell = path.join(w.fake, 'devshell')
  fs.mkdirSync(shell, { recursive: true })
  fs.symlinkSync(path.join(real, 'shfmt'), path.join(shell, 'shfmt'))
  fs.writeFileSync(path.join(w.fake, 'bin/nix'), `#!/usr/bin/env bash
echo "$*" >> "$FAKE_DIR/nix-calls"
[[ $1 == develop ]] || exit 2
while (($#)) && [[ $1 != -c && $1 != --command ]]; do shift; done
shift
PATH="$FAKE_DIR/devshell:$PATH" exec "$@"
`, { mode: 0o755 })
}

test('AC246b: with no shfmt to read its commands with, and no dev shell to have it from, the cost of the driver is said not to be known, and the rest is told', () => {
  const w = since('ac246b-unread')
  transcriptAt(w, 'driver.jsonl', morning)
  outside(w)
  const { out, text } = tallied(w)
  assert.match(judged(out).cost.not_known, /shfmt/)
  assert.ok(Array.isArray(judged(out).waits.waiting))
  assert.match(lineOf(text, 'driver', 'cost'), /not known.*shfmt/)
})

test('AC260b: run outside the dev shell, the tally says what the driver cost all the same, entering that shell once at most', () => {
  const w = since('ac260b')
  transcriptAt(w, 'driver.jsonl', morning)
  outside(w, { nix: true })
  const { out, text } = tallied(w)
  assert.equal(judged(out).cost.not_known, undefined)
  assert.equal(judged(out).cost.dollars, 8)
  assert.deepEqual(kindsOf(judged(out).cost), { builds: 2, looks: 1, specs: 3, retros: 1, other: 1 })
  assert.ok(lineOf(text, 'driver', '$8.00'))
  const calls = path.join(w.fake, 'nix-calls')
  assert.ok(!fs.existsSync(calls) || fs.readFileSync(calls, 'utf8').trim().split('\n').length === 1, 'a shell takes seconds to enter, and the driver ran hundreds of commands')
})

test('AC246c: a build whose record is in its worktree and in the folder of the builds is one, and no wait is negative', () => {
  const w = since('ac246c')
  epicAt(w, '2026-12-20T02:00:00Z', story('ST01'), story('ST02'), story('ST03'))
  const here = (id) => path.join(w.work, 'tmp/loop', id)
  // ST01's record was kept, twice, by a removal that then failed, and its build went on.
  eventsIn(here('ST01'), 'a', [['brief', '03:00', '03:01']])
  keptIn(w, 'ST01--20261220T031000', here('ST01'))
  eventsIn(here('ST01'), 'a', [['brief', '03:00', '03:01'], ['red', '03:20', '03:21']])
  keptIn(w, 'ST01--20261220T033000', here('ST01'))
  eventsIn(here('ST01'), 'a', [['brief', '03:00', '03:01'], ['red', '03:20', '03:21'], ['gate', '03:40', '03:41']])
  // ST02's report begins its build before its first event does.
  eventsIn(path.join(sharedOf(w), 'builds', 'ST02--20261220T060000'), 'a', [['brief', '04:00', '04:01'], ['report', '05:00', '05:01']])
  begun(w, 'ST02', at('03:59'), { at: at('05:01') })
  // ST03's second build began, in another worktree, while its first still ran.
  eventsIn(path.join(sharedOf(w), 'builds', 'ST03--20261220T070000'), 'a', [['brief', '04:00', '04:01'], ['gate', '06:00', '06:01']])
  eventsIn(here('ST03'), 'b', [['brief', '05:00', '05:01']])
  const { waits } = judged(tallied(w).out)
  assert.deepEqual(waits.started, [{ story: 'ST01', minutes: 60 }, { story: 'ST02', minutes: 120 }, { story: 'ST03', minutes: 120 }, { story: 'ST03', minutes: 0 }])
  assert.deepEqual(waits.waiting, [], 'a copy that was kept ends no build that goes on')
})

test("AC241a: the retro's brief gives the driver's skill, its figures and what changed since the last retro, and asks what of the skill is wrong, missing or a script's", () => {
  const w = since('ac241a-brief')
  w.env.GIT_COMMITTER_DATE = '2026-12-19T12:00:00Z'
  landChange(w, 'ST20', SKILL)
  Object.assign(w.env, { GIT_COMMITTER_DATE: '2026-12-20T12:00:00Z' })
  landChange(w, 'ST21', SKILL)
  landChange(w, 'ST22', `${DRIVE}/pulse`)
  landChange(w, 'ST23', 'docs/design/epics/ep02-b.md')
  landChange(w, 'ST24', 'crates/pinax-kernel/src/lib.rs')
  landChange(w, 'ST25', 'docs/design/decisions/d-011-a-choice.md')
  w.land({ 'docs/design/proposals.json': '{"proposals":[]}\n' }, 'docs(proposals): a change by ST26')
  w.sh(['git', 'fetch', '-q', 'origin'])
  delete w.env.GIT_COMMITTER_DATE
  transcriptAt(w, 'driver.jsonl', morning)
  const { text, tally } = retroBrief(w)
  assert.equal(judged(tally).cost.dollars, 8, 'the tally beside it holds the driver')
  const from = text.indexOf('## The driver')
  assert.ok(from >= 0, text)
  const section = text.slice(from, text.indexOf('\n## ', from + 1))
  assert.ok(section.includes(path.join(w.work, SKILL)), 'the skill it reads')
  assert.ok(section.includes('$8.00'), section)
  for (const id of ['ST21', 'ST22', 'ST23', 'ST25', 'ST26']) assert.ok(section.includes(`a change by ${id}`), `${id}: ${section}`)
  for (const id of ['ST20', 'ST24']) assert.ok(!section.includes(`a change by ${id}`), `${id}: ${section}`)
  assert.match(section.replace(/\s+/g, ' '), /wrong, missing, or better done by a script/)
  assert.match(section, /"driver"/)
})

test('AC241a: a retro that does not answer for the driver is not recorded, and one that knows nothing of the driver is', () => {
  const w = world('ac241a-unknown')
  const { driver: _, ...rest } = ANSWERS
  const proposals = [assessed('a script', [`${DRIVE}/pulse`])]
  const refused = retroBy(w, proposals, undefined, rest)
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out + refused.err, /"driver"/)
  assert.equal(proposalsOf(w), null)
  // No session of the driver's, no story, no epic that can be read.
  w.write('scripts/dev', '#!/bin/sh\nexit 3\n', 0o755)
  const { out, text } = tallied(w)
  const driver = judged(out)
  assert.ok(driver.cost.not_known, JSON.stringify(driver))
  assert.ok(driver.waits.not_known, JSON.stringify(driver))
  assert.match(lineOf(text, 'driver', 'cost'), /not known/)
  const held = retroBy(w, proposals)
  assert.equal(held.status, 0, held.out + held.err)
})

// What the records' branch may hold of the driver: these names, each with a number or, not known, nothing.
const WORK = ['builds', 'looks', 'specs', 'retros', 'main', 'other', 'agents']
const FIGURES = [
  ...['sessions', 'requests', 'dollars', 'unpriced', ...WORK.flatMap((k) => [`by_kind.${k}.requests`, `by_kind.${k}.dollars`])].map((k) => `cost.${k}`),
  ...['started', 'median_minutes', 'longest_minutes', 'waiting', 'not_known'].map((k) => `waits.${k}`),
  ...['builds', 'stopped', 'still', 'longest_minutes', 'not_known'].map((k) => `builds.${k}`),
  ...['read', 'rounds', 'most', 'not_known'].map((k) => `spec_rounds.${k}`),
]
const leaves = (v, at = '') => (v && typeof v === 'object' ? (Object.keys(v).length ? Object.entries(v).flatMap(([k, x]) => leaves(x, at ? `${at}.${k}` : k)) : [[at, v]]) : [[at, v]])
const sharedBy = (w) => {
  const entry = retrosOn(w).find((r) => r.driver)
  assert.ok(entry, `the entry holds the driver: ${onBranch(w).text}`)
  return entry.driver
}
test('AC241b: what is shared of the driver is counts, minutes and dollars alone', () => {
  const w = since('ac241b')
  const SECRET = 'marmalade'
  // Something in every part: stories that began, wait and are not known, builds that stopped and stood still, changes of
  // the specs read and not known, a model with no price.
  epicAt(w, '2026-12-19T20:00:00Z', story('ST01'), story('ST02'), story('ST03', { build: null }))
  begun(w, 'ST01', '2026-12-20T01:00:00Z')
  begun(w, 'ST03', '2026-12-20T01:00:00Z', { status: 'stopped' })
  eventsIn(path.join(w.work, 'tmp/loop/ST01'), 'a', [['brief', '01:00', '01:01'], ['red', '03:01', '03:02']])
  begun(w, 'spec-aaaaaaaaaaaa', at('02:00'), { review: { findings: 0, reads: [{ kind: 'spec', read: 1 }, { kind: 'spec', read: 2 }] } })
  begun(w, 'spec-bbbbbbbbbbbb', at('02:00'))
  const told = [said('07:00', `the ${SECRET} is mine, call me at home`), ...spends('m9', '07:00', `${DRIVE}/checked ST01 AC1 "${SECRET}"`)]
  const strange = spends('m10', '08:00')[0]
  transcriptAt(w, 'driver.jsonl', [...morning, ...told, { ...strange, message: { ...strange.message, model: `claude-${SECRET}` } }])
  const done = retroBy(w, [], undefined, { ...ANSWERS, driver: { none: `the ${SECRET} was asked for twice` } })
  assert.equal(done.status, 0, done.out + done.err)
  const driver = sharedBy(w)
  assert.deepEqual(leaves(driver).map(([k]) => k).toSorted(), FIGURES.toSorted())
  for (const [k, v] of leaves(driver)) assert.ok(typeof v === 'number' && v < 1e6, `${k} is a figure, and no time: ${v}`)
  assert.equal(driver.cost.dollars, 9)
  assert.equal(driver.cost.unpriced, 1)
  assert.deepEqual(driver.waits, { started: 1, median_minutes: 300, longest_minutes: 300, waiting: 1, not_known: 1 })
  assert.deepEqual(driver.builds, { builds: 2, stopped: 1, still: 1, longest_minutes: 120, not_known: 1 })
  assert.deepEqual(driver.spec_rounds, { read: 1, rounds: 2, most: 2, not_known: 1 })
  assert.ok(!onBranch(w).text.includes(SECRET), 'no word of a person, of the session or of the answer')
  assert.ok((done.out + done.err).includes(SECRET), 'the answer is said where the retro runs')
})

test('AC241b: of what is not known of the driver, no reason is shared', () => {
  const w = since('ac241b-unknown')
  w.write('scripts/dev', '#!/bin/sh\necho marmalade >&2\nexit 3\n', 0o755)
  const done = retroBy(w, [])
  assert.equal(done.status, 0, done.out + done.err)
  const driver = sharedBy(w)
  assert.deepEqual([driver.cost, driver.waits], [null, null])
  for (const [k, v] of leaves(driver)) assert.ok(v === null || typeof v === 'number', `${k}: ${v}`)
  assert.ok(!onBranch(w).text.includes('marmalade'))
})
