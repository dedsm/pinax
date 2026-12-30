// span.mjs: a run's span, and what the session and its agents spent in it (P32): the one reading the report writes, so
// a run is never counted two ways (EP16's AC48 to AC50).
//
// A feat build starts at its first brief in the session (else its first step there, else its first `loop.mjs brief`
// in the transcript); a change to the specs alone at its own first event, its first edit of a path it changes or its
// first commit, whichever came first, never an edit made inside another run's span, never one made before the last commit
// to that path in the base the change started from, which was an earlier change's (P73), and never a shell command that
// only names a path (P10). It ends when its report is written, its minutes at its merge once it landed, and a stretch longer
// than an hour in which nothing of it was going is none of them. Another run of the session that overlaps it (a change to the
// specs made and reported in the middle of a build, in this worktree or another) is nested in it, and its span is left
// out: its requests, its agents and its minutes are its own. The session's other runs are read from every report of the
// session, the clone's shared copies among them (P10), never from this worktree's events alone. A later report of a run
// never starts later than an earlier report of it. An agent counts when its first request falls in the span: its
// transcript's first line carries the parent session's start, not the agent's. A request counts once, though a
// transcript writes one line per content block, by its message's id; a request Claude Code made up itself (model
// <synthetic>) counts not. Dollars are each request's tokens at its model's prices (the config's, dated).
import fs from 'node:fs'
import path from 'node:path'
import { KINDS, overlapOf, priceOf, readJson, readLines, requestOfLine, splitOf } from './lib.mjs'

export const zero = () => Object.fromEntries(KINDS.map((k) => [k, 0]))
export const add = (into, t) => KINDS.forEach((k) => (into[k] += t[k]))
export const sum = (t) => KINDS.reduce((n, k) => n + t[k], 0)
export const round = (n, places) => Math.round(n * 10 ** places) / 10 ** places
export const median = (xs) => {
  const s = xs.filter(Number.isFinite).sort((a, b) => a - b)
  if (!s.length) return null
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}
const ms = (s) => (s ? Date.parse(s) : NaN)
const iso = (t) => (Number.isFinite(t) ? new Date(t).toISOString().replace(/\.\d{3}Z$/, 'Z') : null)
// A span's bounds keep their milliseconds: a run nested in another is told from it to the millisecond.
const stamp = (t) => (Number.isFinite(t) ? new Date(t).toISOString() : null)

export const tokensOf = (u) => ({
  input: u.input_tokens || 0,
  output: u.output_tokens || 0,
  cache_read: u.cache_read_input_tokens || 0,
  cache_write: u.cache_creation_input_tokens || 0,
})
// A request's dollars by kind of token at its model's prices, its cache writes each at its own cache's rate.
export const dollarsByKind = (u, p) => {
  const t = tokensOf(u)
  const hour = Math.min(t.cache_write, (u.cache_creation && u.cache_creation.ephemeral_1h_input_tokens) || 0)
  return {
    input: (t.input * p.input) / 1e6,
    output: (t.output * p.output) / 1e6,
    cache_read: (t.cache_read * p.cache_read) / 1e6,
    cache_write: ((t.cache_write - hour) * p.cache_write_5m + hour * p.cache_write_1h) / 1e6,
  }
}
export const dollarsOf = (u, p) => {
  const d = dollarsByKind(u, p)
  return d.input + d.output + d.cache_read + d.cache_write
}

const FOLLOWS_CI = /loop\.mjs (?:send|ci)\b/
// One transcript's lines the span holds (`inside`, a time's test; all of them when none is given): each request once,
// its tool calls, its times.
export const measure = (transcript, inside, prices, unpriced) => {
  const requests = new Map()
  const tools = {}
  const times = []
  // When something was going: each request and result, and each command from its call to its result, or, in the background,
  // to the notice of its end.
  const going = []
  const began = new Map()
  // Its commands of those, but the ones that follow CI.
  const working = []
  const following = new Set()
  const ended = (id, t) => {
    if (!began.has(id)) return
    const span = { from: began.get(id), to: t }
    going.push(span)
    if (!following.has(id)) working.push(span)
  }
  for (const line of readLines(transcript)) {
    const t = ms(line.timestamp)
    if (inside && !inside(t)) continue
    for (const [, id] of String(line.content || line.attachment?.prompt || '').matchAll(/<tool-use-id>([^<]+)<\/tool-use-id>/g)) ended(id, t)
    if (line.type !== 'assistant' && line.type !== 'user') continue
    if (Number.isFinite(t)) {
      times.push(t)
      going.push({ from: t, to: t })
      for (const b of Array.isArray(line.message?.content) ? line.message.content : []) {
        if (b?.type === 'tool_use' && !began.has(b.id)) {
          began.set(b.id, t)
          if (FOLLOWS_CI.test(b.input?.command || '')) following.add(b.id)
        }
        if (b?.type === 'tool_result') ended(b.tool_use_id, t)
      }
    }
    const r = requestOfLine(line)
    if (!r) continue
    const m = r.message
    for (const b of Array.isArray(m.content) ? m.content : []) {
      if (b && b.type === 'tool_use') tools[b.name || '?'] = (tools[b.name || '?'] || 0) + 1
    }
    // The effort the request ran at, as Claude Code records it on the line, beside its model.
    if (!requests.has(r.key)) requests.set(r.key, { ...m, at: t, effort: r.effort })
  }
  const tokens = zero()
  const kinds = zero()
  let dollars = 0
  let priced = true
  for (const m of requests.values()) {
    add(tokens, tokensOf(m.usage))
    const p = priceOf(prices, m.model)
    if (p) {
      const d = dollarsByKind(m.usage, p)
      add(kinds, d)
      dollars += d.input + d.output + d.cache_read + d.cache_write
    } else {
      priced = false
      unpriced.add(String(m.model))
    }
  }
  const list = [...requests.values()]
  const first = list.length ? tokensOf(list[0].usage) : null
  return {
    model: list.length ? list[0].model : null,
    effort: list.find((m) => m.effort)?.effort || null,
    requests: list.length,
    tokens,
    first_request: first ? first.input + first.cache_write + first.cache_read : null,
    dollars: priced ? round(dollars, 4) : null,
    by_kind: priced ? Object.fromEntries(KINDS.map((k) => [k, round(kinds[k], 6)])) : null,
    tools,
    start: times.length ? iso(Math.min(...times)) : null,
    end: times.length ? iso(Math.max(...times)) : null,
    list,
    going,
    working,
  }
}

// The time of a transcript's first request; NaN with none.
const firstRequest = (transcript) => {
  for (const line of readLines(transcript)) {
    const r = requestOfLine(line)
    if (r && Number.isFinite(r.at)) return r.at
  }
  return NaN
}

// Whether a time falls in one of the spans given.
const within = (spans, t) => spans.some((s) => t >= s.from && t <= s.to)
const bounds = (s) => ({ ...s, from: ms(s.start), to: ms(s.end) })

// The first tool call of the transcript that edits or writes one of `paths` (its file_path), outside the spans given and
// no earlier than `since` says of that path: its time, NaN when none did. A shell command that names the path is no
// write (P10).
const WRITERS = new Set(['Edit', 'Write', 'MultiEdit', 'NotebookEdit'])
const firstWrite = (transcript, paths, others, since) => {
  for (const line of readLines(transcript)) {
    const t = ms(line.timestamp)
    if (line.type !== 'assistant' || !Array.isArray(line.message?.content) || within(others, t)) continue
    for (const b of line.message.content) {
      if (!b || b.type !== 'tool_use') continue
      const file = WRITERS.has(b.name) ? String(b.input?.file_path || b.input?.notebook_path || '') : ''
      if (file && paths.some((p) => (file === p || file.endsWith(`/${p}`)) && !(t < since.get(p)))) return t
    }
  }
  return NaN
}

// The first `loop.mjs brief` of the story the transcript ran, outside the spans given: NaN when none.
const firstBrief = (transcript, story, others) => {
  const word = new RegExp(`(^|\\s)${String(story).replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(\\s|$)`)
  for (const line of readLines(transcript)) {
    const t = ms(line.timestamp)
    if (line.type !== 'assistant' || !Array.isArray(line.message?.content) || within(others, t)) continue
    for (const b of line.message.content) {
      const command = b && b.type === 'tool_use' && b.name === 'Bash' ? String(b.input?.command || '') : ''
      if (/loop\.mjs\s+brief\b/.test(command) && word.test(command)) return t
    }
  }
  return NaN
}

// A report's span, the one it recorded; null with none.
export const spanOfReport = (r) => (r?.span?.start && r?.span?.end ? { start: r.span.start, end: r.span.end } : null)

// The session's other runs, each with its span: every report given of the session, but this run's, the latest report of
// each run.
export const othersOf = (reports, story, session) => {
  const latest = new Map()
  for (const r of reports) {
    if (!r || r.session !== session || r.story === story) continue
    const was = latest.get(r.story)
    if (!was || String(r.at || '') >= String(was.at || '')) latest.set(r.story, r)
  }
  return [...latest.values()].map((r) => ({ story: r.story, ...spanOfReport(r) })).filter((o) => o.start && o.end)
}

// Every report of the session a report can see: those this worktree's records hold, and the copies kept in the clone's
// shared git directory, where a report written in another worktree of the session is found.
export const sessionReports = (records, shared, session) => {
  const out = []
  const dirs = (() => {
    try {
      return fs.readdirSync(records, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => e.name)
    } catch {
      return []
    }
  })()
  for (const d of dirs) out.push(readJson(path.join(records, d, 'report.json')))
  let kept = []
  try {
    kept = fs.readdirSync(shared).filter((n) => n.endsWith(`--${session}.json`))
  } catch {
    kept = []
  }
  for (const n of kept) out.push(readJson(path.join(shared, n)))
  return out.filter((r) => r && r.session === session)
}

// Where a run starts, in milliseconds: -Infinity (the session's start) when nothing says, null when `strict` asks for a
// known start and none is found. `events` are the story's own (each with its session); a change to the specs gives its
// `paths`, the time each was last committed to before it (`since`, by path; none for a path no commit held) and its first
// commit's time (`committed`); `earlier` is an earlier report of the run.
export const startOf = ({ kind, story, session, events = [], transcript, paths = [], since = new Map(), committed = NaN, others = [], earlier = null, strict = false }) => {
  const outside = others.map(bounds)
  let start = NaN
  if (kind === 'specs') {
    const wrote = transcript ? firstWrite(transcript, paths, outside, since) : NaN
    start = Math.min(...[committed, wrote].filter(Number.isFinite))
  } else {
    const mine = events.filter((e) => e.session === session && Number.isFinite(ms(e.at)))
    const briefs = mine.filter((e) => e.step === 'brief')
    const from = (briefs.length ? briefs : mine).map((e) => ms(e.at))
    start = from.length ? Math.min(...from) : transcript ? firstBrief(transcript, story, outside) : NaN
  }
  const before = ms(earlier?.span?.start)
  if (Number.isFinite(before)) start = Number.isFinite(start) ? Math.min(start, before) : before
  if (Number.isFinite(start)) return start
  return strict ? null : -Infinity
}

// The span from its start to its end, with the session's other runs it overlaps, nested in it and left out.
export const spanOf = (start, end, others) => {
  const nested = others
    .map(bounds)
    .filter((o) => Number.isFinite(o.from) && Number.isFinite(o.to) && o.to >= start && o.from <= end)
    .sort((a, b) => a.from - b.from)
  return { start, end, nested }
}
export const spanRecord = (span) => ({
  start: stamp(span.start),
  end: stamp(span.end),
  nested: span.nested.map((n) => ({ story: n.story, start: n.start, end: n.end })),
})
export const insideOf = (span) => (t) => Number.isFinite(t) && t >= span.start && t <= span.end && !within(span.nested, t)

// What the session and its agents spent in the span: the builder's lines it holds, and every agent whose first request
// it holds, each with its role (a reviewer by the review records' agents or its description, the retro's proposer, or an
// agent). `missing` names a session with no transcript.
// The runs the loop started itself (D-035), each a session of its own with its transcript and role, count as an agent's.
export const entriesOf = ({ project, session, span, prices, unpriced, reviewers = new Map(), runs = [] }) => {
  const transcript = path.join(project, `${session}.jsonl`)
  if (!fs.existsSync(transcript)) return { entries: [], missing: `no transcript of session ${session} at ${transcript}` }
  const inside = insideOf(span)
  const entries = [{ id: session, label: 'session', role: 'builder', ...measure(transcript, inside, prices, unpriced) }]
  const folder = path.join(project, session, 'subagents')
  let names = []
  try {
    names = fs.readdirSync(folder).filter((n) => /^agent-.+\.jsonl$/.test(n))
  } catch {
    names = []
  }
  for (const n of names.sort()) {
    const id = n.slice('agent-'.length, -'.jsonl'.length)
    const first = firstRequest(path.join(folder, n))
    if (!inside(first)) continue
    const meta = readJson(path.join(folder, `agent-${id}.meta.json`), {})
    const label = meta.description || id
    const kind = String(label).match(/^review:\s*(\S+)/)
    // A scout the builder starts (its description `scout`) is a role of its own (D-024).
    const role = reviewers.get(id) || (kind ? `reviewer:${kind[1]}` : /^retro\b/.test(label) ? 'retro' : /^scout\b/.test(label) ? 'scout' : 'agent')
    // From its first request on: the prompt before it carries the parent session's start.
    entries.push({ id, label, role, ...measure(path.join(folder, n), (t) => t >= first, prices, unpriced) })
  }
  for (const r of runs) {
    if (!fs.existsSync(r.transcript)) continue
    const first = firstRequest(r.transcript)
    if (!inside(first)) continue
    entries.push({ id: r.id, label: r.role, role: r.role, ...measure(r.transcript, (t) => t >= first, prices, unpriced) })
  }
  return { entries, missing: null }
}

// A stretch in which nothing was going is a person away, or the night, once it is longer than this.
const IDLE = 3600000
// The stretches from `from` to `to`, longer than an hour, that none of `going` covers.
export const idleIn = (going, from, to) => {
  const idle = []
  let reach = from
  for (const g of [...going.filter((x) => x.to >= from && x.from <= to).sort((a, b) => a.from - b.from), { from: to, to }]) {
    if (g.from - reach > IDLE) idle.push({ from: reach, to: g.from })
    reach = Math.max(reach, g.to)
  }
  return idle
}

// The minutes the entries ran, from the first to the last, or to the merge once it landed (`merged`), less the time of the
// runs nested in the span and the stretches in which nothing was going (`idle`): no request, no command, no step of the
// run's (`steps`, each `{ from, to }`).
const clockOf = (entries, span, { merged = NaN, steps = [] } = {}) => {
  const starts = entries.map((e) => ms(e.start)).filter(Number.isFinite)
  const ends = entries.map((e) => ms(e.end)).filter(Number.isFinite)
  if (!starts.length || !ends.length) return { minutes: 0, idle: [], from: NaN, to: NaN }
  const from = Math.min(...starts)
  const to = Math.max(from, Number.isFinite(merged) ? merged : Math.max(...ends))
  let left = 0
  let reach = from
  for (const n of span.nested) {
    const a = Math.max(n.from, reach)
    const b = Math.min(n.to, to)
    if (b > a) left += b - a
    reach = Math.max(reach, n.to)
  }
  const idle = idleIn([...entries.flatMap((e) => e.going), ...steps, ...span.nested], from, to)
  return { minutes: (to - from - left - overlapOf(idle, from, to)) / 60000, idle, from, to }
}

// Spans as the fewest that cover the same time, none of which overlaps another, in order.
const united = (spans) => {
  const out = []
  for (const s of [...spans].filter((x) => x.to > x.from).sort((a, b) => a.from - b.from)) {
    const last = out.at(-1)
    if (last && s.from <= last.to) last.to = Math.max(last.to, s.to)
    else out.push({ from: s.from, to: s.to })
  }
  return out
}
const minutesIn = (spans) => spans.reduce((n, s) => n + s.to - s.from, 0) / 60000
// Where a build's minutes went: red, the waits for a turn (turns.mjs), each gate less its own, and each round of reviews, the reviewers that read at once, with the one
// that took longest and what it took by itself; and the builder's own work, all the rest, the loop's short steps in it.
// What ran at once is counted once, under the first of these it is, so they add up to the build's own minutes: the run's
// less the wait for CI (`ci_wait`), which is the time in which nothing else ran, no step of the loop's but those that
// follow CI and no command of the builder's (`working`). `clock` is clockOf's, `nested` the span's, `readers` the runs of the
// reviewers, each `{ kind, from, to }`, and `waitOf` the wait for CI outside the spans it is given.
export const stepMinutesOf = ({ events, readers, working, clock, nested, waitOf }) => {
  const at = (...steps) =>
    events
      .filter((e) => steps.includes(e.step))
      .map((e) => ({ from: Math.max(ms(e.at), clock.from), to: Math.min(ms(e.end || e.at), clock.to) }))
      .filter((s) => s.to > s.from)
  const [red, gates, rounds] = [united(at('red')), at('gate'), united(at('review run'))]
  const turns = events
    .filter((e) => e.waited)
    .map((e) => ({ from: Math.max(ms(e.waited.at), clock.from), to: Math.min(ms(e.waited.end), clock.to) }))
  const ci_wait = waitOf(united([...clock.idle, ...nested, ...working, ...at(...new Set(events.map((e) => e.step).filter((step) => !['ci', 'send'].includes(step))))]))
  let taken = united([...clock.idle, ...nested])
  const own = (spans) => {
    const before = minutesIn(taken)
    taken = united([...taken, ...spans])
    return round(minutesIn(taken) - before, 1)
  }
  const steps = { red: own(red), turns: own(turns), gates: gates.map((g) => own([g])), reviews: rounds.map((r) => ({ minutes: own([r]), ...longestIn(r, readers) })) }
  const spent = [steps.red, steps.turns, ...steps.gates, ...steps.reviews.map((r) => r.minutes)].reduce((n, m) => n + m, 0)
  const build = round(Math.max(0, clock.minutes - ci_wait), 1)
  return { ci_wait, build, steps: { ...steps, builder: round(Math.max(0, build - spent), 1) } }
}
const longestIn = (span, readers) => {
  const took = new Map()
  for (const r of readers) if (r.from < span.to && r.to > span.from) took.set(r.kind, (took.get(r.kind) || 0) + r.to - r.from)
  const [longest, time] = [...took].sort((a, b) => b[1] - a[1])[0] || [null, null]
  return { longest, longest_minutes: longest && round(time / 60000, 1) }
}

// The entries' spending, whole and by role: each role's model, effort, tokens, dollars (whole and by kind of token,
// ST86), requests, tools and its requests by model and effort (EP16's AC32).
export const usageOf = (entries, span, clock) => {
  const tokens = zero()
  let dollars = 0
  const roles = {}
  for (const e of entries) {
    add(tokens, e.tokens)
    dollars += e.dollars || 0
    const r = (roles[e.role] = roles[e.role] || { model: e.model, effort: e.effort, tokens: zero(), dollars: null, by_kind: null, requests: 0, tools: {} })
    r.effort = r.effort || e.effort
    add(r.tokens, e.tokens)
    if (e.by_kind) add((r.by_kind = r.by_kind || zero()), e.by_kind)
    r.requests += e.requests
    for (const [k, n] of Object.entries(e.tools)) r.tools[k] = (r.tools[k] || 0) + n
    if (e.dollars !== null) r.dollars = round((r.dollars || 0) + e.dollars, 4)
  }
  for (const [k, r] of Object.entries(roles)) {
    r.ran = splitOf(entries.filter((e) => e.role === k).flatMap((e) => e.list))
    if (r.by_kind) r.by_kind = Object.fromEntries(KINDS.map((x) => [x, round(r.by_kind[x], 4)]))
  }
  return { tokens, dollars, roles, ...clockOf(entries, span, clock) }
}
