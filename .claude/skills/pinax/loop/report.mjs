// report.mjs: a feat run's report, written by a script from Claude Code's own records of the session (M0.01n, taken
// into M0.01zf), however the run ends. It reads, under $CLAUDE_CONFIG_DIR/projects/ (by default ~/.claude/projects/),
// the checkout's project directory: the session's transcript (<session>.jsonl, the session CLAUDE_CODE_SESSION_ID
// names) and each agent it started (<session>/subagents/agent-<id>.jsonl and its meta), and the epic's own records
// (its events, gates, red and review records). It writes <records>/<epic>/report.json, keeps a copy in the clone's shared
// git directory (pinax-loop/reports/<epic>--<session>.json, one per run, a session's later report replacing its
// earlier one), where the tally finds it once the worktree is gone (P10), and prints one line, last.
//
// The session counts from the end of the last report it wrote for another epic (or its start) to now, and a change to
// the specs alone from its first edit of a path it changes or its first commit, whichever came first, never from a
// shell command that only names one of its paths; an agent counts when it started in that span. The report says
// which a run is: a feat build or a specs-only change (`kind`, and the line's first word). A request counts once, though a transcript writes one line per content block: by its
// message's id. Dollars are each request's tokens at its model's prices (the config's, dated); a model with no price
// has tokens and no dollars, and is named. A request Claude Code made up itself (model <synthetic>) counts not.
import fs from 'node:fs'
import path from 'node:path'
import { reratingOf, reviewRecords, state } from './brief.mjs'
import { baselineOf, builds } from './tally.mjs'
import {
  allRecords,
  base,
  cacheLifetime,
  commits,
  config,
  currentEpic,
  diffRisk,
  estimateOf,
  git,
  head,
  isSpec,
  LEVELS,
  listDirs,
  loopInfo,
  now,
  offOf,
  offText,
  options,
  priceOf,
  projectDir,
  readJson,
  readLines,
  recordsOf,
  refuse,
  riskNow,
  sessionId,
  sharedDir,
  specChange,
  splitOf,
  top,
  writeJson,
} from './lib.mjs'

const KINDS = ['input', 'output', 'cache_read', 'cache_write']
const zero = () => Object.fromEntries(KINDS.map((k) => [k, 0]))
const add = (into, t) => KINDS.forEach((k) => (into[k] += t[k]))
const sum = (t) => KINDS.reduce((n, k) => n + t[k], 0)
const round = (n, places) => Math.round(n * 10 ** places) / 10 ** places
const ms = (s) => (s ? Date.parse(s) : NaN)
const iso = (t) => (Number.isFinite(t) ? new Date(t).toISOString().replace(/\.\d{3}Z$/, 'Z') : null)
const grouped = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',')

const tokensOf = (u) => ({
  input: u.input_tokens || 0,
  output: u.output_tokens || 0,
  cache_read: u.cache_read_input_tokens || 0,
  cache_write: u.cache_creation_input_tokens || 0,
})
const dollarsOf = (u, p) => {
  const t = tokensOf(u)
  const hour = Math.min(t.cache_write, (u.cache_creation && u.cache_creation.ephemeral_1h_input_tokens) || 0)
  return (t.input * p.input + t.output * p.output + t.cache_read * p.cache_read + (t.cache_write - hour) * p.cache_write_5m + hour * p.cache_write_1h) / 1e6
}

// One transcript's entry, its lines from `since` on: each request once, its tool calls, its times.
const measure = (transcript, since, prices, unpriced) => {
  const requests = new Map()
  const tools = {}
  const times = []
  for (const line of readLines(transcript)) {
    const t = ms(line.timestamp)
    if (Number.isFinite(since) && !(t >= since)) continue
    if (line.type !== 'assistant' && line.type !== 'user') continue
    if (Number.isFinite(t)) times.push(t)
    const m = line.type === 'assistant' && line.message && line.message.usage ? line.message : null
    if (!m || m.model === '<synthetic>') continue
    for (const b of Array.isArray(m.content) ? m.content : []) {
      if (b && b.type === 'tool_use') tools[b.name || '?'] = (tools[b.name || '?'] || 0) + 1
    }
    const key = m.id || line.requestId || line.uuid
    // The effort the request ran at, as Claude Code records it on the line, beside its model.
    if (!requests.has(key)) requests.set(key, { ...m, at: t, effort: line.effort || null })
  }
  const tokens = zero()
  let dollars = 0
  let priced = true
  for (const m of requests.values()) {
    add(tokens, tokensOf(m.usage))
    const p = priceOf(prices, m.model)
    if (p) dollars += dollarsOf(m.usage, p)
    else {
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
    tools,
    start: times.length ? iso(Math.min(...times)) : null,
    end: times.length ? iso(Math.max(...times)) : null,
    list,
  }
}

// When the session first wrote one of a change's paths, at or after `after`: the first tool call that edits or writes
// it (its file_path); NaN when none did. A shell command that names the path is no write: reading a story early is not
// the change's work (P10).
const WRITERS = new Set(['Edit', 'Write', 'MultiEdit', 'NotebookEdit'])
const firstWrite = (transcript, paths, after) => {
  for (const line of readLines(transcript)) {
    const t = ms(line.timestamp)
    if (line.type !== 'assistant' || !Array.isArray(line.message?.content) || (Number.isFinite(after) && !(t >= after))) continue
    for (const b of line.message.content) {
      if (!b || b.type !== 'tool_use') continue
      const file = WRITERS.has(b.name) ? String(b.input?.file_path || b.input?.notebook_path || '') : ''
      if (file && paths.some((p) => file === p || file.endsWith(`/${p}`))) return t
    }
  }
  return NaN
}

// What was predicted beside what happened (S16's AC22, Proofhouse's M0.01zt), and the calls declared beside their
// re-ratings (AC27, D-007). The risk: the level the brief took, with the level and reason the epic declared, against the
// general reviewer's re-rating with its reason and the level the epic's diff raises as git reports it, and whether the
// prediction ran over or under what happened: the re-rating held at its floors once there is one, else the diff's. The
// size: the declared one with its reason beside its re-rating with its, and the lines the gate measured. The cost: the
// declared size's baseline beside what the build cost. A brief from before epics declared their calls keeps its
// triggers as the prediction.
const forecastOf = (root, cfg, said, mine, measured, dollars, rerating) => {
  const actual = diffRisk(cfg, mine)
  const level = said.risk?.level || 'low'
  const happened = rerating ? riskNow(root, cfg, said, mine, rerating).level : actual.level
  const gap = LEVELS.indexOf(level) - LEVELS.indexOf(happened)
  const declared = said.epic?.size || null
  const baseline = declared ? baselineOf(cfg, declared, builds(root, cfg).all) : null
  const predicted = said.declared
    ? { level, declared: said.declared.risk ?? null, reason: said.declared.risk_reason ?? null }
    : { level, triggers: (said.risk?.triggers || []).map((t) => ({ trigger: t.trigger, level: t.level })) }
  return {
    risk: {
      predicted,
      ...(said.declared ? { rerated: rerating ? { level: rerating.risk, reason: rerating.risk_reason } : null } : {}),
      actual: { level: actual.level, triggers: actual.triggers },
      miss: gap > 0 ? 'over' : gap < 0 ? 'under' : null,
    },
    size: {
      declared,
      ...(said.declared
        ? { reason: said.declared.size_reason ?? null, rerated: rerating ? { size: rerating.size, reason: rerating.size_reason } : null }
        : {}),
      lines: measured ? (measured.lines ?? measured.code + measured.tests) : null,
    },
    cost: { declared: { size: declared, dollars: baseline?.dollars ?? null }, actual: dollars },
  }
}

// The loop a build ran on: the one its brief ran (the last brief that passed), since every step runs as origin/main
// has it then; the report's own loop is the one the report step ran, after the build landed, which holds the build's own
// change. With no brief on record, the first step's loop, else none.
const ranOnOf = (events) => {
  const known = events.filter((e) => e.loop?.commit)
  const briefs = known.filter((e) => e.step === 'brief' && e.exit === 0)
  return (briefs.length ? briefs[briefs.length - 1] : known[0])?.loop?.commit || null
}

// Each event of every epic in this worktree, with its epic.
const everyEvent = (root, cfg) =>
  listDirs(allRecords(root, cfg)).flatMap((epic) =>
    readLines(path.join(allRecords(root, cfg), epic, 'events.jsonl')).map((e) => ({ ...e, epic })),
  )

export const report = async (args) => {
  const { opts } = options(args)
  const root = top()
  const cfg = config()
  const epic = currentEpic(root, cfg, opts.epic)
  const dir = recordsOf(root, cfg, epic)
  const session = sessionId(opts.session)
  const said = readJson(path.join(dir, 'brief.json'), {})
  // A run is landed once its pushed head's CI passed, as the state reads it from the base and the CI record, never on
  // the word given: a run still at another step is refused, naming it (S16's AC35).
  const s = state(root, cfg, epic)
  if (opts.status === 'landed' && s.step !== 'report' && s.step !== 'done') {
    refuse(`${epic} has not landed: next is ${s.step}: ${s.why}; report it landed once its CI on its pushed head passed, or report it as it stands (--status stopped)`)
  }
  const events = readLines(path.join(dir, 'events.jsonl'))
  const others = everyEvent(root, cfg).filter((e) => e.epic !== epic && e.step === 'report' && e.session === session)
  // A change to the specs alone is what it is, never a feat build, and its work began when the session first wrote one
  // of its paths, or with its first commit when that came first: the session's work before it (a retro, an earlier
  // task) is not the change's.
  const kind = isSpec(epic) ? 'specs' : 'feat'
  const after = others.length ? Math.max(...others.map((e) => ms(e.end))) : -Infinity
  const change = kind === 'specs' ? specChange(root, cfg) : null
  let began = NaN
  if (change && change.id === epic) {
    const committed = ms(git(['log', '-1', '--format=%aI', change.commits[0].sha], { cwd: root }))
    const wrote = firstWrite(path.join(projectDir(root), `${session}.jsonl`), change.paths, after)
    began = Math.min(...[committed, wrote].filter(Number.isFinite))
  }
  const since = Math.max(after, Number.isFinite(began) ? began : -Infinity)

  const project = projectDir(root)
  const unpriced = new Set()
  const entries = []
  const transcript = path.join(project, `${session}.jsonl`)
  const missing = fs.existsSync(transcript) ? null : `no transcript of session ${session} at ${transcript}`
  const reviewers = new Map()
  for (const r of reviewRecords(root, cfg, epic)) for (const v of r.reviews || []) reviewers.set(v.agent, `reviewer:${v.kind}`)
  if (!missing) {
    entries.push({ id: session, label: 'session', role: 'builder', ...measure(transcript, since, cfg.prices, unpriced) })
    const folder = path.join(project, session, 'subagents')
    let names = []
    try {
      names = fs.readdirSync(folder).filter((n) => /^agent-.+\.jsonl$/.test(n))
    } catch {
      names = []
    }
    for (const n of names.sort()) {
      const id = n.slice('agent-'.length, -'.jsonl'.length)
      const meta = readJson(path.join(folder, `agent-${id}.meta.json`), {})
      const first = readLines(path.join(folder, n)).find((l) => l.timestamp)
      if (Number.isFinite(since) && !(ms(first && first.timestamp) >= since)) continue
      const label = meta.description || id
      const kind = String(label).match(/^review:\s*(\S+)/)
      const role = reviewers.get(id) || (kind ? `reviewer:${kind[1]}` : /^retro\b/.test(label) ? 'retro' : 'agent')
      entries.push({ id, label, role, ...measure(path.join(folder, n), NaN, cfg.prices, unpriced) })
    }
  }
  const builder = entries.find((e) => e.role === 'builder')
  const failures = events.filter((e) => (e.step === 'gate' || e.step === 'red') && e.exit === 1).length

  const tokens = zero()
  let dollars = 0
  const roles = {}
  for (const e of entries) {
    add(tokens, e.tokens)
    dollars += e.dollars || 0
    const r = (roles[e.role] = roles[e.role] || { model: e.model, effort: e.effort, tokens: zero(), dollars: null, requests: 0, tools: {}, failures: 0 })
    r.effort = r.effort || e.effort
    add(r.tokens, e.tokens)
    r.requests += e.requests
    for (const [k, n] of Object.entries(e.tools)) r.tools[k] = (r.tools[k] || 0) + n
    if (e.dollars !== null) r.dollars = round((r.dollars || 0) + e.dollars, 4)
  }
  // Each role's requests by model and effort, as its transcripts show them request by request (S16's AC32).
  for (const [k, r] of Object.entries(roles)) r.ran = splitOf(entries.filter((e) => e.role === k).flatMap((e) => e.list))
  if (roles.builder) {
    roles.builder.failures = failures
    // How long the builder waited between two requests at most, and its cache writes as billed against the 5-minute
    // rate: what the retro chooses the cache lifetime from (the first retro's P4).
    Object.assign(roles.builder, cacheLifetime(builder.list, cfg.prices))
    // A transcript that names no effort: the one the brief set the builder.
    roles.builder.effort = roles.builder.effort || said.models?.builder?.effort || null
  }
  const starts = entries.map((e) => ms(e.start)).filter(Number.isFinite)
  const ends = entries.map((e) => ms(e.end)).filter(Number.isFinite)
  const minutes = starts.length && ends.length ? (Math.max(...ends) - Math.min(...starts)) / 60000 : 0

  // The loop's own faults: each step that could not do its work (exit 3), until that step next ran to a verdict,
  // with the session's dollars in that span.
  const faults = events
    .map((e, i) => ({ e, i }))
    .filter(({ e }) => e.exit === 3)
    .map(({ e, i }) => {
      const clean = events.slice(i + 1).find((x) => x.step === e.step && x.exit !== 3)
      const end = clean ? clean.end : e.end
      const spent = builder
        ? builder.list.filter((m) => m.at >= ms(e.at) && m.at <= ms(end)).reduce((n, m) => {
            const p = priceOf(cfg.prices, m.model)
            return n + (p ? dollarsOf(m.usage, p) : 0)
          }, 0)
        : 0
      return { step: e.step, at: e.at, end, why: e.why || null, minutes: round(Math.max(0, ms(end) - ms(e.at)) / 60000, 1), dollars: round(spent, 4) }
    })
  const counts = {}
  for (const f of faults) counts[f.step] = (counts[f.step] || 0) + 1
  const loop = {
    ...loopInfo(),
    faults,
    minutes: round(faults.reduce((n, f) => n + f.minutes, 0), 1),
    dollars: round(faults.reduce((n, f) => n + f.dollars, 0), 4),
  }
  loop.summary = faults.length ? `loop: ${Object.entries(counts).map(([k, n]) => `${k} ${n}`).join(', ')}` : 'loop: clean'

  const tip = head(root)
  const mine = commits(root, base(root, cfg)).filter((c) => c.epic === epic)
  const gates = events.filter((e) => e.step === 'gate' && e.exit !== 3)
  const lastGate = gates.length ? readJson(path.join(dir, `gate-${gates[gates.length - 1].commit}.json`)) : null
  const reviews = reviewRecords(root, cfg, epic)
  const findings = reviews.flatMap((r) => (r.reviews || []).flatMap((v) => v.findings || []))
  const rerating = reratingOf(reviews)
  // Pushed and its CI passed (the state asks the base, fetched, and the CI record), a run is landed whatever was given.
  const status = opts.status || (s.step === 'report' || s.step === 'done' ? 'landed' : ['push', 'ci'].includes(s.step) ? 'built' : 'stopped')
  const usage = {
    agents: entries.map(({ list, ...e }) => e),
    roles: Object.fromEntries(Object.keys(roles).sort().map((k) => [k, roles[k]])),
    tokens,
    dollars: round(dollars, 2),
    unpriced: [...unpriced].sort(),
    minutes: round(minutes, 1),
    full_checks: events.filter((e) => e.step === 'gate' && e.full_check).length,
    ...(missing ? { missing } : {}),
  }
  const spec = said.epic
    ? {
        done_check_chars: String(said.epic.done_when || '').length,
        estimate_lines: estimateOf(said.epic.estimate),
        gaps: said.gaps || [],
        touches: (said.epic.touches || []).length,
      }
    : null
  const agents = entries.filter((e) => e.role !== 'builder').length
  // The builder against what the brief set it: the requests off its model, off its effort (AC32, AC33).
  const briefed = said.models?.builder || null
  const off = briefed && roles.builder ? offText(briefed, roles.builder.ran) : null
  const line =
    `${kind} ${epic} ${status}: $${usage.dollars.toFixed(2)}, ${grouped(sum(tokens))} tokens, ${usage.minutes} min, ` +
    `${agents} agents, ${usage.full_checks} full checks, ${loop.summary} (loop ${loop.source} ${String(loop.commit || '').slice(0, 12)} ${loop.digest.slice(0, 12)})` +
    `${usage.unpriced.length ? `; no price for ${usage.unpriced.join(', ')}` : ''}${missing ? `; ${missing}` : ''}${off ? `; ${off}` : ''}`
  const out = {
    epic,
    kind,
    story: said.story || null,
    status,
    head: tip,
    at: now(),
    session,
    size: lastGate ? lastGate.size : null,
    estimate: said.epic ? said.epic.estimate || null : null,
    spec,
    domains: (said.domains || []).map((d) => d.name),
    // The builder's model and effort as the brief set them, whether the build was in the effort trial, and the
    // requests its transcript shows off that model and off that effort, of all of them.
    models: briefed ? { builder: briefed, off: roles.builder ? offOf(roles.builder.ran, briefed) : null } : null,
    // The risk review ran at: the brief's and the diff's, the higher.
    // The risk the reviews ran at: the declared one, or the highest re-rating, held at its floors.
    risk: said.risk ? riskNow(root, cfg, said, mine, rerating).level : null,
    // What the brief predicted beside what happened, and the loop the brief ran on, where the tally places the build.
    forecast: said.epic && said.risk ? forecastOf(root, cfg, said, mine, lastGate?.size, round(dollars, 2), rerating) : null,
    ran_on: ranOnOf(events),
    gates: { runs: gates.length, failed: gates.filter((e) => e.exit === 1).length },
    // The pushed heads whose CI went red, each once however often ci looked: a quality signal the tally weighs.
    ci: { red: new Set(events.filter((e) => e.step === 'ci' && e.exit === 1).map((e) => e.commit || e.at)).size },
    // What each full check of the run spent, as its gate measured it: its CPU seconds and wall time, with the load.
    suite: gates.filter((e) => e.suite).map((e) => ({ commit: e.commit, ...e.suite })),
    review: {
      findings: findings.length,
      fixed: findings.filter((f) => f.answer && f.answer.fixed).length,
      rejected: findings.filter((f) => f.answer && f.answer.rejected).length,
      severities: findings.reduce((o, f) => ({ ...o, [f.severity]: (o[f.severity] || 0) + 1 }), {}),
    },
    usage,
    loop,
    line,
  }
  writeJson(path.join(dir, 'report.json'), out)
  writeJson(path.join(sharedDir(root), 'reports', `${epic}--${session}.json`), out)
  return { data: out, text: line, epic, fields: { status, kind } }
}
