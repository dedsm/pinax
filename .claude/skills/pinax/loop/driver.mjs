// driver.mjs: the session that drives the builds, as the retro judges it: what it cost since the last retro by kind of
// work, how long each ready story a person said to build waited for its start, the builds that stopped or went an hour
// with no step, and the rounds of review each change of the specs took. It is read from this machine's own records: the
// driver's transcripts, the clone's reports and events, and the epics as each commit of the base held them. What it
// cannot tell it says is not known, and fails no retro. The records' branch is given its counts, minutes and dollars
// alone (sharedDriver, D-037).
import fs from 'node:fs'
import path from 'node:path'
import { checkoutsOf, retrosOf, runsOf, treesOf } from './records.mjs'
import { shellCommands } from './shell.mjs'
import { dollarsOf, idleIn, measure, median, round } from './span.mjs'
import { epicsAt, git, isSpec, linesOf, pausedNotes, priceOf, projectDir, readJson, readLines, requestOfLine, runKind, sharedDir } from './lib.mjs'

const minutesOf = (ms) => Math.round(ms / 60000)
const money = (n) => `$${n.toFixed(2)}`
const most = (xs) => (xs.length ? Math.max(...xs) : null)
const namesIn = (dir, options) => {
  try {
    return fs.readdirSync(dir, options).map(String)
  } catch {
    return []
  }
}
// A file written since the last retro: one that was not holds nothing of the time since.
const writtenSince = (file, since) => fs.statSync(file).mtimeMs >= since

// ---- What it cost ----

// The kinds of the driver's work, each by the commands that do it.
const WORK = {
  builds: 'starting, following and closing builds',
  looks: 'the looks at what builds',
  specs: 'writing and landing the specs',
  retros: 'retros',
  main: 'main and its CI',
  other: 'no command of its own: talk, reading, the rest',
  agents: 'the agents it started',
}
// Each driver's script a command runs (the config names the kind of work each does), and the kind of work the command is
// of, by the last of its programs that tells one.
const SCRIPT = /(?:^|\/)drive\/([\w-]+)$/
// A shell given a file or a command runs that.
const programsOf = (command) => shellCommands(command).flatMap((c) => (/^(?:ba)?sh$/.test(c.program) && c.rest[0] ? shellCommands(c.rest[0]).map((x) => ({ ...x, rest: [...x.rest, ...c.rest.slice(1)] })) : [c]))
const scriptOf = ({ program }) => SCRIPT.exec(program)?.[1]
const runsScript = (programs) => programs.some(scriptOf)
const OTHERS_WORK = { 'node loop.mjs tally': 'retros', 'node loop.mjs retro': 'retros', hc: 'builds', 'gh run': 'main', 'gh pr': 'main' }
const workOf = (cfg, programs) =>
  programs
    .map((p) => {
      const script = scriptOf(p)
      if (!script) return OTHERS_WORK[p.kind]
      return script === 'spec' && ['tally', 'retro'].includes(p.rest[0]) ? 'retros' : cfg.retro.driver.work[script]
    })
    .findLast(Boolean)

// The session's requests since the last retro, each once, with the kind of work it is of: that of the last command of
// its turn that tells one, or, before the first, of the first; `drives` when it ran a script of the driver's.
const requestsBy = (cfg, file, since) => {
  const seen = new Map()
  let drives = false
  let turn = []
  const ended = () => {
    let kind = turn.find((r) => r.kind)?.kind || 'other'
    for (const r of turn) r.kind = kind = r.kind || kind
    turn = []
  }
  for (const line of linesOf(file)) {
    if (!(Date.parse(line.timestamp) >= since)) continue
    const content = Array.isArray(line.message?.content) ? line.message.content : []
    if (line.type === 'user' && !content.some((b) => b?.type === 'tool_result')) ended()
    const r = requestOfLine(line)
    if (!r) continue
    if (!seen.has(r.key)) {
      seen.set(r.key, { model: r.model, usage: r.message.usage, kind: null })
      turn.push(seen.get(r.key))
    }
    for (const b of content) {
      const programs = programsOf(b?.type === 'tool_use' && b.name === 'Bash' ? b.input?.command : '')
      if (runsScript(programs)) drives = true
      const kind = workOf(cfg, programs)
      if (kind) seen.get(r.key).kind = kind
    }
  }
  ended()
  return { drives, requests: [...seen.values()] }
}

// The driver's checkout: the one that has the base's own branch.
const driversCheckout = (root, cfg) => treesOf(root).find((t) => t.branch === String(cfg.base).split('/').slice(1).join('/'))?.path

const costOf = (root, cfg, since) => {
  const checkout = driversCheckout(root, cfg)
  if (!checkout) return { not_known: 'no checkout here has the branch the driver works on' }
  const project = projectDir(checkout)
  const by_kind = Object.fromEntries(Object.keys(WORK).map((k) => [k, { requests: 0, dollars: 0 }]))
  const unpriced = new Set()
  const spent = (kind, requests) => {
    for (const r of requests) {
      by_kind[kind || r.kind].requests += 1
      const prices = priceOf(cfg.prices, r.model)
      if (prices) by_kind[kind || r.kind].dollars += dollarsOf(r.usage, prices)
      else unpriced.add(String(r.model))
    }
  }
  let sessions = 0
  for (const name of namesIn(project).filter((n) => n.endsWith('.jsonl'))) {
    const file = path.join(project, name)
    if (!writtenSince(file, since)) continue
    const { drives, requests } = requestsBy(cfg, file, since)
    if (!drives) continue
    sessions += 1
    spent(null, requests)
    const agents = path.join(project, path.basename(name, '.jsonl'), 'subagents')
    for (const agent of namesIn(agents, { recursive: true }).filter((n) => /(^|\/)agent-[^/]+\.jsonl$/.test(n)).map((n) => path.join(agents, n)))
      if (writtenSince(agent, since)) spent('agents', measure(agent, (t) => t >= since, cfg.prices, unpriced).list)
  }
  if (!sessions) return { not_known: 'no session that drove is on this machine' }
  const kinds = Object.values(by_kind)
  const dollars = round(kinds.reduce((n, k) => n + k.dollars, 0), 2)
  for (const k of kinds) k.dollars = round(k.dollars, 2)
  return { sessions, requests: kinds.reduce((n, k) => n + k.requests, 0), dollars, by_kind, unpriced: [...unpriced].sort() }
}

// ---- What waited, stopped and stood still ----

// Each build's events, once, wherever this clone keeps them: in a checkout, or in what it kept of one that went. A build
// kept while its worktree stayed is the worktree's; of its copies the longest is read. `paused` says one in a checkout is.
const eventFiles = (root, cfg) => {
  const kept = path.join(sharedDir(root), 'builds')
  const builds = new Map()
  for (const x of [
    ...checkoutsOf(root).flatMap((tree) => namesIn(path.join(tree, cfg.records)).map((n) => ({ story: n, dir: path.join(tree, cfg.records, n), here: tree }))),
    ...namesIn(kept).map((n) => ({ story: n.split('--')[0], dir: path.join(kept, n) })),
  ]) {
    const file = path.join(x.dir, 'events.jsonl')
    if (isSpec(x.story) || !fs.existsSync(file)) continue
    const events = readLines(file).filter((e) => Number.isFinite(Date.parse(e.at)))
    if (!events.length) continue
    const key = [x.story, events[0].at, events[0].session].join(' ')
    const was = builds.get(key)
    if (!was || events.length > was.events.length) builds.set(key, { ...x, events, paused: Boolean(x.here && pausedNotes(x.here, cfg, x.story)) })
  }
  return [...builds.values()]
}
// Whether a build in a checkout stopped there: it is paused, or its last step is a report that says so, which a pause's, set
// aside, no longer does once the build is taken up again.
const stoppedHere = ({ dir, events, paused }) => paused || (events.at(-1).step === 'report' && readJson(path.join(dir, 'report.json'))?.status === 'stopped')

// Each story's builds here, oldest first: when each began, its last step and whether it is over. A build taken up again in
// its worktree is the same one; one no events here are of the time of is told by its report.
const startsOf = (runs, files, landed) => {
  const starts = new Map()
  const add = (story, build) => starts.set(story, [...(starts.get(story) || []), build].sort((a, b) => a.from - b.from))
  for (const file of files) {
    const { story, here, events } = file
    add(story, { from: Math.min(...events.map((e) => Date.parse(e.at))), last: most(events.map((e) => Date.parse(e.end || e.at))), over: !here || landed.has(story) || stoppedHere(file) })
  }
  for (const r of runs) {
    const [from, last] = [Date.parse(r.span?.start || ''), Date.parse(r.at)]
    if (Number.isFinite(from) && !(starts.get(r.story) || []).some((b) => from <= b.last && last >= b.from)) add(r.story, { from, last, over: true })
  }
  return starts
}
// How long each story was ready, as the base's epics tell it, before each start of a build or, with none going on, until now: ready is open,
// said to be built and waiting on nothing, and what an earlier build took is no wait. The base's commits are read from the last back, no further than is asked.
const waitsOf = (root, cfg, since, starts, landed, now) => {
  const stories = epicsAt(root, cfg, cfg.base).flatMap((e) => e.stories)
  const ready = (s) => Boolean(s?.build) && s.status === 'open' && !s.waits.length
  const begun = stories.filter((s) => starts.get(s.id)?.some((b) => b.from >= since))
  const looked = stories.flatMap((s) => {
    const builds = starts.get(s.id) || []
    const from = builds.map((b, i) => ({ story: s.id, until: b.from, after: builds[i - 1]?.last ?? 0, started: true, from: null })).filter((x) => s.build && x.until >= since)
    const idle = ready(s) && !landed.has(s.id) && builds.every((b) => b.over)
    return [...from, ...(idle ? [{ story: s.id, until: now, after: builds.at(-1)?.last ?? 0, started: false, from: null }] : [])]
  })
  const commits = (git(['log', '--first-parent', '--format=%H %ct', cfg.base, '--', cfg.epics], { cwd: root }) || '').split('\n').filter(Boolean).map((l) => l.split(' '))
  let open = looked
  for (const [sha, seconds] of commits) {
    const at = Number(seconds) * 1000
    const asked = open.filter((x) => at <= x.until)
    if (!open.length) break
    if (!asked.length) continue
    const held = new Map(epicsAt(root, cfg, sha).flatMap((e) => e.stories.map((s) => [s.id, s])))
    const over = new Set(asked.filter((x) => !ready(held.get(x.story))))
    for (const x of asked) if (!over.has(x)) x.from = at
    open = open.filter((x) => !over.has(x))
  }
  const told = (started) => looked.filter((x) => x.started === started && x.from !== null).map((x) => ({ story: x.story, minutes: Math.max(0, minutesOf(x.until - Math.max(x.from, x.after))) }))
  return { started: told(true), waiting: told(false), not_known: [...new Set([...begun.filter((s) => !s.build).map((s) => s.id), ...looked.filter((x) => x.from === null).map((x) => x.story)])] }
}

// The builds of the time since the last retro: those that stopped, and those that went an hour or longer with no step of
// the loop, from the end of one to the start of the next, or until now in one with no report yet. The time after a report,
// a pause's among them, is no build's.
const buildsOf = (cfg, since, runs, files, landed, now) => {
  const mine = runs.filter((r) => runKind(r) === 'feat' && Date.parse(r.at) >= since)
  const longest = new Map()
  const told = new Set()
  for (const { story, dir, here, events, paused } of files) {
    const goes = here && !landed.has(story) && events.at(-1).step !== 'report' && !fs.existsSync(path.join(dir, 'report.json')) && !paused
    if (!goes && !events.some((e) => Date.parse(e.end || e.at) >= since)) continue
    told.add(story)
    // Its runs, each up to its report: steps that ran at once are looked at together. A silence the last retro fell in is
    // told whole.
    const ends = [...events.keys()].filter((i) => events[i].step === 'report' || i === events.length - 1)
    ends.forEach((end, n) => {
      const spans = events.slice(n ? ends[n - 1] + 1 : 0, end + 1).map((e) => ({ from: Date.parse(e.at), to: Date.parse(e.end || e.at) }))
      const to = goes && end === events.length - 1 ? now : most(spans.map((x) => x.to))
      for (const gap of idleIn(spans, Math.min(...spans.map((x) => x.from)), to).filter((g) => g.to >= since)) longest.set(story, Math.max(longest.get(story) || 0, minutesOf(gap.to - gap.from)))
    })
  }
  const stories = [...new Set([...mine.map((r) => r.story), ...told])]
  return {
    builds: stories.length,
    stopped: mine.filter((r) => r.status === 'stopped').map((r) => r.story),
    still: [...longest].map(([story, minutes]) => ({ story, minutes })),
    not_known: stories.filter((s) => !told.has(s)),
  }
}

// How often a reviewer read each change of the specs: the most any one of them did.
const specRoundsOf = (since, runs) => {
  const mine = runs.filter((r) => runKind(r) === 'specs' && Date.parse(r.at) >= since)
  const read = mine.filter((r) => Array.isArray(r.review?.reads))
  const told = read.map((r) => ({ change: r.story, rounds: most(Object.values(Object.groupBy(r.review.reads, (x) => x.kind)).map((xs) => xs.length)) || 0 }))
  return { read: told, not_known: mine.filter((r) => !read.includes(r)).map((r) => r.story) }
}

// One part of it, or why it is not known: nothing here holds up a retro.
const known = (part) => {
  try {
    return part()
  } catch (e) {
    return { not_known: String(e?.message || e).split('\n')[0] }
  }
}
// Read for the tally and the retro alone, never at each landing: it is found in whole transcripts and in the epics of many
// commits. The last retro is the latest held on any machine.
export const driverOf = (root, cfg) => {
  const lastRetro = retrosOf(root, cfg).at(-1)
  const since = Date.parse(lastRetro?.at || '') || 0
  const now = Date.now()
  const runs = runsOf(root, cfg, { shared: false }).map((f) => f.record)
  const files = eventFiles(root, cfg)
  const landed = new Set(runs.filter((r) => r.status === 'landed').map((r) => r.story))
  return {
    since: lastRetro?.at || null,
    cost: known(() => costOf(root, cfg, since)),
    waits: known(() => waitsOf(root, cfg, since, startsOf(runs, files, landed), landed, now)),
    builds: known(() => buildsOf(cfg, since, runs, files, landed, now)),
    spec_rounds: known(() => specRoundsOf(since, runs)),
    before: lastRetro?.driver || null,
  }
}

// ---- What is said and what is shared of it ----

const told = (xs, unit = '') => xs.map((x) => `${x.story || x.change} ${x.minutes ?? x.rounds}${unit}`).join(', ')
const unknown = (what, part) => (typeof part.not_known === 'string' ? [`driver: ${what} not known: ${part.not_known}`] : null)
const notKnown = (what, xs, why) => (xs.length ? [`driver: ${what} not known of ${xs.join(', ')} (${why})`] : [])
const costText = (c) =>
  unknown('cost', c) || [
    `driver: ${money(c.dollars)} over ${c.requests} requests in ${c.sessions} session${c.sessions === 1 ? '' : 's'}: ${Object.entries(c.by_kind).filter(([, k]) => k.requests).sort((a, b) => b[1].dollars - a[1].dollars).map(([kind, k]) => `${kind} ${money(k.dollars)} (${k.requests} requests: ${WORK[kind]})`).join(', ')}`,
    ...(c.unpriced.length ? [`driver: cost not known of its requests to ${c.unpriced.join(', ')}, which have no price`] : []),
  ]
const waitsText = (w) =>
  unknown('how long ready stories waited', w) || [
    w.started.length ? `driver: ready stories waited for their start a median ${median(w.started.map((x) => x.minutes))} min: ${told(w.started, ' min')}` : 'driver: no story whose wait is known was started',
    ...(w.waiting.length ? [`driver: ready, and still waiting for a start: ${told(w.waiting, ' min')}`] : []),
    ...notKnown('the wait', w.not_known, 'no day said to build it, or not ready on the base when it began'),
  ]
const buildsText = (b) =>
  unknown('which builds stopped or stood still', b) || [
    `driver: of ${b.builds} build${b.builds === 1 ? '' : 's'}, stopped (a pause among them): ${b.stopped.join(', ') || 'none'}`,
    `driver: an hour or longer with no step: ${told(b.still, ' min') || 'none'}`,
    ...notKnown('an hour with no step', b.not_known, 'its events are not here'),
  ]
const roundsText = (s) =>
  unknown('the rounds of review of the specs', s) || [
    `driver: rounds of review of each change of the specs: ${told(s.read) || 'none landed'}`,
    ...notKnown('the rounds', s.not_known, 'its report kept no reads'),
  ]
export const driverText = (d) => {
  if (!d) return []
  const { before: b } = d
  return [
    ...costText(d.cost),
    ...waitsText(d.waits),
    ...buildsText(d.builds),
    ...roundsText(d.spec_rounds),
    ...(b ? [`driver, at the retro before: ${Number.isFinite(b.cost?.dollars) ? money(b.cost.dollars) : 'cost not known'}, a median wait of ${b.waits?.median_minutes ?? '?'} min, ${b.builds?.stopped ?? '?'} stopped, ${b.builds?.still ?? '?'} an hour with no step, ${b.spec_rounds?.rounds ?? '?'} rounds over ${b.spec_rounds?.read ?? '?'} changes of the specs`] : []),
  ]
}

// What the records' branch is given: figures alone, each made here from a number, null where it is not known. No story, no
// model and no reason goes with them.
export const sharedDriver = ({ cost, waits, builds, spec_rounds }) => {
  const of = (part, figures) => (typeof part.not_known === 'string' ? null : figures(part))
  return {
    cost: of(cost, (c) => ({ sessions: c.sessions, requests: c.requests, dollars: c.dollars, unpriced: c.unpriced.length, by_kind: Object.fromEntries(Object.keys(WORK).map((k) => [k, { requests: c.by_kind[k].requests, dollars: c.by_kind[k].dollars }])) })),
    waits: of(waits, (w) => ({ started: w.started.length, median_minutes: median(w.started.map((x) => x.minutes)), longest_minutes: most(w.started.map((x) => x.minutes)), waiting: w.waiting.length, not_known: w.not_known.length })),
    builds: of(builds, (b) => ({ builds: b.builds, stopped: b.stopped.length, still: b.still.length, longest_minutes: most(b.still.map((x) => x.minutes)), not_known: b.not_known.length })),
    spec_rounds: of(spec_rounds, (s) => ({ read: s.read.length, rounds: s.read.reduce((n, c) => n + c.rounds, 0), most: most(s.read.map((c) => c.rounds)), not_known: s.not_known.length })),
  }
}

// The brief's part of it: the figures, the skill, what changed of the specs, the skill and its scripts, where the
// corrections the driver was given and what it learned stand, and the question.
export const driverBrief = (root, cfg, driver) => {
  const { skill, paths } = cfg.retro.driver
  const changed = (git(['log', '--first-parent', '--format=%h %s', ...(driver.since ? [`--since=${driver.since}`] : []), cfg.base, '--', ...paths], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
  return [
    '## The driver',
    '',
    `The driver is the session that starts the builds, writes and lands the specs and holds the retros. Judge it as the builds are judged: what it costs, leaves waiting and gets wrong. Its skill is \`${path.join(root, skill)}\`. What was measured of it since the last retro, on this machine, is the tally's \`driver\`; what is not known is said to be:`,
    '',
    ...driverText(driver).map((l) => `- ${l}`),
    '',
    `What it was corrected in and what it learned is written into the specs, its skill and its scripts. What changed of them${driver.since ? ' since the last retro' : ''} (\`git show -m --first-parent <commit>\` shows each):`,
    '',
    ...(changed.length ? changed.map((l) => `- ${l}`) : ['- nothing']),
    '',
    "Ask what of the skill is wrong, missing, or better done by a script. Answer it in the block as `\"driver\"`: either `{\"proposal\": \"<the title of a proposal in this block>\"}`, or `{\"none\": \"<why nothing of it needs a change>\"}`.",
    '',
  ]
}
