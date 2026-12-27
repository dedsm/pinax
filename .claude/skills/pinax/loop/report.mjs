// report.mjs: a feat run's report, written by a script from Claude Code's own records of the session (M0.01n, taken
// into M0.01zf), however the run ends. It reads, under $CLAUDE_CONFIG_DIR/projects/ (by default ~/.claude/projects/),
// the project directory that holds the session (the checkout's, or the one it started in): the session's transcript (<session>.jsonl, the session CLAUDE_CODE_SESSION_ID
// names) and each agent it started (<session>/subagents/agent-<id>.jsonl and its meta), and the story's own records
// (its events, gates, red and review records). It writes <records>/<story>/report.json, cleaned of what no record may
// hold, keeps a copy in the clone's shared git directory (pinax-loop/reports/<story>--<session>.json, one per run, a
// session's later report replacing its earlier one), where the tally finds it once the worktree is gone (P10), shares it
// with every other clone (records.mjs, D-037), and prints one line, then what became of its push.
//
// The run counts over its span (span.mjs, P32): a feat build from its first brief in the session, a change to the specs
// alone from its own first event, to now, less the session's other runs nested in it, read from every report of the
// session the clone keeps; the span is recorded, so a later report never starts later and the tally reads the run as
// it was counted. The report says which a run is: a feat build or a specs-only change (`kind`, and the line's first
// word). Its findings are recorded by reviewer kind and severity, so the judge reads the general reviewer's apart (P33).
import fs from 'node:fs'
import path from 'node:path'
import { notedOf, reratingOf, reviewRecords, state } from './brief.mjs'
import { nowAndThenLines, nowAndThenOf, repeatedOf, repeatedText } from './now-and-then.mjs'
import { add, dollarsByKind, dollarsOf, entriesOf, insideOf, othersOf, round, sessionReports, spanOf, spanRecord, startOf, sum, usageOf, zero } from './span.mjs'
import { picturesOf } from './design.mjs'
import { roundsOf } from './gate.mjs'
import { cleanRecord, keepReport, shareRecords, shareText, whoOf, withPowerState } from './records.mjs'
import { baselineOf, builds, measuresOver } from './tally.mjs'
import {
  SEVERITIES,
  byTime,
  READER_RUNS,
  allRecords,
  base,
  changeOf,
  ciWaitOf,
  classAt,
  commitPatch,
  commits,
  config,
  currentStory,
  diffRisk,
  findingsByKind,
  git,
  head,
  isSpec,
  KINDS,
  LEVELS,
  loopInfo,
  mergedOutside,
  now,
  offOf,
  offText,
  higher,
  options,
  ownText,
  priceOf,
  projectDir,
  readBrief,
  readJson,
  readLines,
  recordAt,
  recordsOf,
  redHeadsOf,
  requestOfLine,
  refuse,
  riskNow,
  sessionId,
  sharedDir,
  specChange,
  specChangeOf,
  top,
  writeJson,
} from './lib.mjs'

const ms = (s) => (s ? Date.parse(s) : NaN)

// What CI spent, from the ci step's record: its head, whether a job's cache was cold, each run's wall and each job's, with
// what its own compile cache restored as its step after the restore said (warm, partial or cold; null for a job with
// none); nothing when the record is from before CI's time was recorded.
const ciTimeOf = (record) => {
  if (!record || !Array.isArray(record.runs) || !record.runs.some((r) => 'wall_seconds' in r)) return {}
  return {
    head: record.head,
    cold: record.cache?.cold ?? null,
    runs: record.runs.map((r) => ({
      name: r.name,
      conclusion: r.conclusion || null,
      wall_seconds: r.wall_seconds ?? null,
      jobs: (r.jobs || []).map((j) => ({ name: j.name, started: j.started ?? null, ended: j.ended ?? null, wall_seconds: j.wall_seconds ?? null, cache: j.cache ?? null, cold: j.cold ?? null, compiled: j.compiled ?? null, tests: j.tests ?? null, runner: j.runner ?? null, machine: j.machine ?? null })),
    })),
  }
}
// The rounds as the report's text says them: how many, and what caused each after the second.
const roundsText = (rounds) =>
  rounds.length ? `${rounds.length} ${rounds.length === 1 ? 'round' : 'rounds'}${rounds.length > 2 ? `: ${rounds.slice(2).map((r, i) => `${i + 3}: ${r.causes.join(' and ')}`).join('; ')}` : ''}` : ''
const grouped = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',')

// What was predicted beside what happened (EP16's AC22, Proofhouse's M0.01zt), and the calls declared beside their
// re-ratings (AC27, D-007). The risk: the level the brief took, with the level and reason the story declared, against the
// general reviewer's re-rating with its reason and the level the story's diff raises as git reports it, and whether the
// prediction ran over or under what happened: the re-rating held at its floors once there is one, else the diff's. The
// size: the declared one with its reason beside its re-rating with its, and the lines the gate measured. The cost: the
// declared size's baseline beside what the build cost. Before the code the declared call is the prediction: a report
// predicts no triggers (D-010).
const forecastOf = (root, cfg, said, mine, measured, dollars, rerating) => {
  const actual = diffRisk(cfg, mine)
  const level = said.risk?.level || 'low'
  // What happened: the re-rating held at the floors a script reads (the diff, a spec's own Risk:), never at the declared
  // risk, which riskNow holds as a floor for the reviewers (ST80): set against itself, a declared risk re-rated lower
  // would never read as over.
  const happened = rerating ? [rerating.risk, actual.level, said.risk?.spec || 'low'].reduce(higher) : actual.level
  const gap = LEVELS.indexOf(level) - LEVELS.indexOf(happened)
  const declared = said.story?.size || null
  const baseline = declared ? baselineOf(cfg, declared, builds(root, cfg).all) : null
  const predicted = { level, declared: said.declared?.risk ?? null, reason: said.declared?.risk_reason ?? null }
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

// The builder's own requests by the loop's step (ST101), the step each ran in as `carry` reads it: each step's requests,
// its dollars by kind of token at the model's prices, the mean context its requests carried, and the findings answered
// in it (`answered`: the times of the answers). A request on a model with no price counts its tokens' context and no
// dollars, as the carry does.
const stepsOf = (requests, answered, stepAt, prices) => {
  const by = {}
  const of = (name) => (by[name] = by[name] || { requests: 0, by_kind: zero(), context: 0, findings: 0 })
  for (const r of requests) {
    const x = of(stepAt(r.at))
    const p = priceOf(prices, r.model)
    x.requests += 1
    x.context += r.context
    if (p) add(x.by_kind, dollarsByKind(r.usage, p))
  }
  for (const t of answered) of(stepAt(t)).findings += 1
  return Object.fromEntries(
    Object.entries(by).map(([name, x]) => [
      name,
      { requests: x.requests, dollars: round(sum(x.by_kind), 4), by_kind: Object.fromEntries(KINDS.map((k) => [k, round(x.by_kind[k], 6)])), context_mean: x.requests ? Math.round(x.context / x.requests) : null, findings: x.findings },
    ]),
  )
}

// What the builder's reads cost to carry (D-030), from its transcript: each tool call's result in tokens (the context's
// growth to the next request less that request's output, shared among its calls by their characters; at most one token
// for two characters, so a notice that lands between two requests is not taken for a result), times the requests that
// carry it, from the next to the compaction that drops it or the span's end; priced as written once to the cache and
// read once by each request after. By tool and by the loop's step the call ran in (the last step the story's events
// started before it). And each compaction (P41): when, in which step, the context before and after, and the requests
// and cache reads that followed until the next. Null with no transcript.
const trailOf = (transcript, span, events, prices, answered = []) => {
  if (!fs.existsSync(transcript)) return null
  const inside = insideOf(span)
  const requests = []
  const byKey = new Map()
  const calls = []
  const chars = new Map()
  const compactions = []
  for (const line of readLines(transcript)) {
    const t = Date.parse(line.timestamp)
    if (!inside(t)) continue
    if (line.type === 'system' && line.subtype === 'compact_boundary') {
      compactions.push({ at: new Date(t).toISOString(), from: requests.length, trigger: line.compactMetadata?.trigger || null, pre_tokens: line.compactMetadata?.preTokens ?? null })
      continue
    }
    if (line.type === 'user' && Array.isArray(line.message?.content)) {
      for (const b of line.message.content) {
        if (b?.type !== 'tool_result') continue
        const text = typeof b.content === 'string' ? b.content : Array.isArray(b.content) ? b.content.map((x) => x?.text || '').join('') : ''
        chars.set(b.tool_use_id, text.length)
      }
      continue
    }
    const r = requestOfLine(line)
    if (!r) continue
    if (!byKey.has(r.key)) {
      const u = r.message.usage || {}
      byKey.set(r.key, requests.length)
      requests.push({ at: t, model: r.model, usage: u, context: (u.input_tokens || 0) + (u.cache_read_input_tokens || 0) + (u.cache_creation_input_tokens || 0), output: u.output_tokens || 0, cache_read: u.cache_read_input_tokens || 0 })
    }
    for (const b of r.message.content || []) if (b?.type === 'tool_use') calls.push({ id: b.id, at: byKey.get(r.key), time: t, name: b.name, input: JSON.stringify(b.input || {}).length })
  }
  if (!requests.length) return null
  const steps = events.filter((e) => e.step && e.at).map((e) => ({ step: e.step, at: Date.parse(e.at) })).sort((x, y) => x.at - y.at)
  const stepAt = (t) => [...steps].reverse().find((e) => e.at <= t)?.step || 'before the brief'
  const ends = compactions.map((c) => c.from)
  const spent = stepsOf(requests, answered, stepAt, prices)
  const carry = { tokens: 0, carried: 0, dollars: 0, by_tool: {}, by_step: {} }
  const byRequest = new Map()
  for (const c of calls) byRequest.set(c.at, [...(byRequest.get(c.at) || []), c])
  for (const [i, own] of byRequest) {
    if (i + 1 >= requests.length) continue
    const r = requests[i]
    const grow = Math.max(0, requests[i + 1].context - r.context - r.output)
    const sizes = own.map((c) => (chars.get(c.id) || 0) + c.input)
    const all = sizes.reduce((a, b) => a + b, 0) || 1
    const p = priceOf(prices, r.model)
    own.forEach((c, k) => {
      const tokens = Math.min(Math.round((grow * sizes[k]) / all), Math.round(sizes[k] / 2))
      const end = ends.find((x) => x > i) ?? requests.length
      const after = Math.max(0, end - i - 1)
      const dollars = p ? (tokens * ((p.cache_write_1h ?? p.cache_write ?? 0) + after * p.cache_read)) / 1e6 : 0
      for (const [key, name] of [['by_tool', c.name], ['by_step', stepAt(c.time)]]) {
        const x = (carry[key][name] = carry[key][name] || { calls: 0, tokens: 0, carried: 0, dollars: 0 })
        x.calls += 1
        x.tokens += tokens
        x.carried += tokens * after
        x.dollars += dollars
      }
      carry.tokens += tokens
      carry.carried += tokens * after
      carry.dollars += dollars
    })
  }
  const rounded = (o) => Object.fromEntries(Object.entries(o).sort((a, b) => b[1].dollars - a[1].dollars).map(([k, v]) => [k, { ...v, dollars: round(v.dollars, 4) }]))
  return {
    carry: { ...carry, dollars: round(carry.dollars, 4), by_tool: rounded(carry.by_tool), by_step: rounded(carry.by_step) },
    steps: spent,
    compactions: compactions.map((c, k) => {
      const until = compactions[k + 1]?.from ?? requests.length
      const after = requests.slice(c.from, until)
      return {
        at: c.at,
        step: stepAt(Date.parse(c.at)),
        trigger: c.trigger,
        pre_tokens: c.pre_tokens,
        context_after: after[0]?.context ?? null,
        requests_after: after.length,
        cache_read_after: after.reduce((n, x) => n + x.cache_read, 0),
      }
    }),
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

// The base a change started from: the parent its first commit was made on, before any rebase put another lane's commits
// under it. A rebase keeps a commit's author, its time and its subject or, reworded, its patch, so the commit as it was
// first made is the oldest of them in this worktree's reflog; with none there, the first commit's own parent.
const startedFrom = (root, first) => {
  const form = ['--format=%H%x09%at%x09%ae%x09%s']
  const rowOf = (line) => {
    const [sha, at, email, ...subject] = line.split('\t')
    return { sha, by: `${at} ${email}`, subject: subject.join('\t') }
  }
  const own = rowOf(git(['log', '-1', ...form, first], { cwd: root }))
  const held = (git(['log', '-g', ...form, 'HEAD'], { cwd: root, allow: true }) || '').split('\n').filter(Boolean).map(rowOf)
  const made = held.findLast((r) => r.by === own.by && (r.subject === own.subject || commitPatch(root, r.sha) === commitPatch(root, first)))
  return git(['rev-parse', '--verify', '-q', `${made?.sha || first}^`], { cwd: root, allow: true })
}
// When each path of a change to the specs alone was last committed to in the base it started from, in milliseconds: an
// edit before that was made for the change that commit landed (P73). A path that base never held has no time.
const committedBefore = (root, change) => {
  const from = startedFrom(root, change.commits[0].sha)
  const times = from ? change.paths.map((p) => [p, git(['log', '-1', '--format=%ct', from, '--', p], { cwd: root, allow: true })]) : []
  return new Map(times.filter(([, at]) => at).map(([p, at]) => [p, Number(at) * 1000]))
}

const severitiesOf = (findings) => findings.reduce((o, f) => ({ ...o, [f.severity]: (o[f.severity] || 0) + 1 }), {})
// What the general reviewer named of our own where a tool does the job, a line each; nothing in a run it did not read.
const ownLines = (own) => (!own ? [] : own.length ? own.map((o) => `of our own: ${ownText(o)}`) : ['of our own where a tool does the job: none'])
// What the closing read cost and raised, on the report's line; nothing in a run that had none.
const closingText = (reads) => {
  const own = reads.filter((r) => r.kind === 'closing')
  if (!own.length) return ''
  const by = SEVERITIES.map((k) => [k, own.reduce((n, r) => n + (r.severities[k] || 0), 0)]).filter(([, n]) => n)
  const found = by.reduce((n, [, x]) => n + x, 0)
  const dollars = own.every((r) => r.dollars !== null) ? `$${own.reduce((n, r) => n + r.dollars, 0).toFixed(2)}` : 'at no price'
  return `; closing read ${dollars} (${own.length} read${own.length === 1 ? '' : 's'}), ${found || 'no'} finding${found === 1 ? '' : 's'}${by.length ? ` (${by.map(([k, n]) => `${n} ${k}`).join(', ')})` : ''}`
}

export const report = async (args) => {
  const { opts } = options(args)
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, opts.story)
  const dir = recordsOf(root, cfg, story)
  const session = sessionId(opts.session)
  const said = readBrief(dir, {})
  // A run is landed once its pushed head's CI passed, as the state reads it from the base and the CI record, never on
  // the word given: a run still at another step is refused, naming it (EP16's AC35).
  const s = state(root, cfg, story)
  if (opts.status === 'landed' && s.step !== 'report' && s.step !== 'done') {
    refuse(`${story} has not landed: next is ${s.step}: ${s.why}; report it landed once its CI on its pushed head passed, or report it as it stands (--status stopped)`)
  }
  const events = readLines(path.join(dir, 'events.jsonl'))
  // A change to the specs alone is what it is, never a feat build; its work began with its own first event (span.mjs).
  const kind = isSpec(story) ? 'specs' : 'feat'
  // A run whose pull request merged (land.json): its own commits, which the merge squashed, from its land record, never
  // from the base, which holds one commit of it.
  // A pull request merged outside the loop (on GitHub, by hand) has no land record: its push record and the base say
  // how it landed (lib.mjs mergedOutside).
  const landedNow = s.step === 'report' || s.step === 'done'
  const merged = readJson(path.join(dir, 'land.json')) || (landedNow ? mergedOutside(root, cfg, readJson(path.join(dir, 'push.json'))) : null)
  // Read from git while the clone holds them (land keeps them under refs/pinax/landed/<id>); else as the land record
  // keeps them, each with its paths, from another clone.
  // A land record whose commits carry their paths (push records the commits its squash stands for, D-030) is read as
  // it is; one before, from git while the clone holds them.
  const recorded = (merged?.commits || []).length && merged.commits.every((c) => Array.isArray(c.files))
  const held = merged?.merge && merged.base && merged.head && git(['cat-file', '-e', `${merged.head}^{commit}`], { cwd: root, allow: true }) !== null
  const ownCommits = merged?.merge && merged.base && merged.head ? (!recorded && held ? commits(root, merged.base, merged.head) : (merged.commits || []).map((c) => ({ sha: c.sha, tree: c.tree || null, subject: c.subject, story: c.story ?? null, fixes: c.fixes || [], files: c.files || [], ...(c.lock_adds ? { lock_adds: true } : {}) }))) : null
  const change = kind === 'specs' ? (ownCommits ? specChangeOf(root, cfg, ownCommits) : specChange(root, cfg)) : null
  const own = change && change.id === story
  const project = projectDir(root, session)
  const transcript = path.join(project, `${session}.jsonl`)
  const shared = path.join(sharedDir(root), 'reports')
  const others = othersOf(sessionReports(allRecords(root, cfg), shared, session), story, session)
  const earlier = [path.join(shared, `${story}--${session}.json`), path.join(dir, 'report.json')]
    .map((f) => readJson(f))
    .filter((r) => r && r.session === session && r.span)
  const start = startOf({
    kind,
    story,
    session,
    events,
    transcript: fs.existsSync(transcript) ? transcript : null,
    paths: own ? change.paths : [],
    since: own ? committedBefore(root, change) : new Map(),
    committed: own ? ms(git(['log', '-1', '--format=%aI', change.commits[0].sha], { cwd: root })) : NaN,
    others,
    earlier: earlier.sort((a, b) => Date.parse(a.span.start) - Date.parse(b.span.start))[0] || null,
  })
  // Open at its end: nothing the session wrote after its report is written is in any transcript yet.
  const span = spanOf(start, Infinity, others)

  const unpriced = new Set()
  const reviewers = new Map()
  const runs = []
  for (const r of reviewRecords(root, cfg, story)) {
    for (const v of r.reviews || []) {
      reviewers.set(v.agent, `reviewer:${v.kind}`)
      // A reviewer the loop started is a session of its own, its transcript named in its review (D-035).
      if (v.transcript) runs.push({ id: v.agent, transcript: v.transcript, role: `reviewer:${v.kind}` })
    }
  }
  // And every run the loop started, a failed one's too, as review run kept it.
  const kept = path.join(recordsOf(root, cfg, story), READER_RUNS)
  for (const line of fs.existsSync(kept) ? fs.readFileSync(kept, 'utf8').split('\n') : []) {
    let a = null
    try {
      a = JSON.parse(line)
    } catch {}
    if (a?.session && a.transcript && !runs.some((r) => r.id === a.session)) runs.push({ id: a.session, transcript: a.transcript, role: a.role })
  }
  const { entries, missing } = entriesOf({ project, session, span, prices: cfg.prices, unpriced, reviewers, runs })
  const builder = entries.find((e) => e.role === 'builder')
  const failures = events.filter((e) => (e.step === 'gate' || e.step === 'red') && e.exit === 1 && !e.moved).length

  // When its merge landed it, the merge commit's own time, whoever merged it and whenever it is reported: the retro counts builds by it; null for one that merged nothing.
  const landed_at = merged?.merge ? git(['show', '-s', '--format=%cI', merged.merge], { cwd: root, allow: true }) || null : null
  const steps = events.map((e) => ({ from: ms(e.at), to: ms(e.end || e.at) })).filter((e) => Number.isFinite(e.from) && Number.isFinite(e.to))
  const { tokens, dollars, roles, minutes, idle } = usageOf(entries, span, { merged: ms(landed_at), steps })
  const ciWait = ciWaitOf(events, undefined, idle)
  if (roles.builder) {
    roles.builder.failures = failures
    // A transcript that names no effort: the one the brief set the builder.
    roles.builder.effort = roles.builder.effort || said.models?.builder?.effort || null
  }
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
  const mine = (ownCommits || changeOf(root, cfg, base(root, cfg))).filter((c) => c.story === story)
  // One refused before it ran, the base having moved, judged nothing.
  const gates = events.filter((e) => e.step === 'gate' && e.exit !== 3 && !e.moved)
  const lastGate = gates.length ? recordAt(dir, 'gate', root, gates[gates.length - 1].commit) : null
  const reviews = reviewRecords(root, cfg, story)
  const findings = reviews.flatMap((r) => (r.reviews || []).flatMap((v) => v.findings || []))
  const rerating = reratingOf(reviews)
  // Pushed and its CI passed (the state asks the base, fetched, and the CI record), a run is landed whatever was given:
  // a story merged by hand is never left stopped.
  const status = landedNow ? 'landed' : opts.status || (['push', 'ci', 'land'].includes(s.step) ? 'built' : 'stopped')
  const usage = {
    agents: entries.map(({ list, going, ...e }) => e),
    roles: Object.fromEntries(Object.keys(roles).sort().map((k) => [k, roles[k]])),
    tokens,
    dollars: round(dollars, 2),
    // The table that priced it, by the day it was read (ST96): a later table reads it again at its own rates.
    prices: cfg.prices.read,
    unpriced: [...unpriced].sort(),
    minutes: round(minutes, 1),
    // The minutes waiting on CI, and the build's own (P22): the tally counts the build's own.
    ci_wait_minutes: ciWait,
    build_minutes: round(Math.max(0, minutes - ciWait), 1),
    // What the minutes leave out: each stretch longer than an hour in which nothing of the run was going. A report from
    // before it was kept has none, and its minutes are ended at its merge when they are read (records.mjs buildMinutesOf).
    idle_minutes: round(idle.reduce((n, s) => n + s.to - s.from, 0) / 60000, 1),
    ...(missing ? { missing } : {}),
  }
  const spec = said.story
    ? {
        done_check_chars: String(said.story.done_when || '').length,
        gaps: said.gaps || [],
      }
    : null
  const agents = entries.filter((e) => e.role !== 'builder').length
  // The builder against what the brief set it: the requests off its model, off its effort (AC32, AC33).
  const briefed = said.models?.builder || null
  const off = briefed && roles.builder ? offText(briefed, roles.builder.ran) : null
  // Each read of each reviewer, in order: what it cost and what it raised, a kind's first apart from its later ones.
  const nth = {}
  const reads = reviews
    .flatMap((r) => r.reviews || [])
    .sort(byTime)
    .map((v) => ({
      kind: v.kind,
      read: (nth[v.kind] = (nth[v.kind] || 0) + 1),
      dollars: entries.find((e) => e.id === v.agent)?.dollars ?? v.cost?.dollars ?? null,
      severities: severitiesOf(v.findings || []),
    }))
  // What the last general reading said the change adds of our own where a tool does the job; null for none made.
  const ours = reviews.flatMap((r) => r.reviews || []).filter((v) => v.kind === 'general').sort(byTime).pop()?.own || null
  const line =
    `${kind} ${story} ${status}: $${usage.dollars.toFixed(2)}, ${grouped(sum(tokens))} tokens, ${usage.minutes} min${usage.idle_minutes ? ` (${usage.idle_minutes} more in which nothing ran, left out)` : ''}, ` +
    `${agents} agents, ${gates.length} ${gates.length === 1 ? 'gate' : 'gates'}, ${merged?.by === 'outside the loop' ? 'merged outside the loop, ' : ''}${loop.summary} (loop ${loop.source} ${String(loop.commit || '').slice(0, 12)} ${loop.digest.slice(0, 12)})` +
    `${usage.unpriced.length ? `; no price for ${usage.unpriced.join(', ')}` : ''}${missing ? `; ${missing}` : ''}${off ? `; ${off}` : ''}${closingText(reads)}`
  const rounds = roundsOf(dir).map(({ causes }) => ({ causes }))
  const out = {
    story,
    kind,
    epic: said.epic || null,
    status,
    head: tip,
    // How it landed (D-026): its pull request, the squashed commit merged, the merge, and the commits it squashed, each
    // with its subject; null for a run that has not merged one, and absent from a report written before.
    pull_request: merged?.merge
      ? { number: merged.pr?.number ?? null, url: merged.pr?.url ?? null, branch: merged.branch || null, head: merged.built || merged.head, squash: merged.squash || null, merge: merged.merge, merged_by: merged.by === 'outside the loop' ? 'outside the loop' : 'the loop', commits: (ownCommits || merged.commits || []).map((c) => ({ sha: c.sha, subject: c.subject })) }
      : null,
    at: now(),
    landed_at,
    session,
    // The span the run counted over: its start, its end and the session's runs nested in it, left out (P32).
    span: spanRecord({ ...span, end: Math.max(Date.now(), ...entries.map((e) => ms(e.end)).filter(Number.isFinite)) }),
    size: lastGate ? lastGate.size : null,
    spec,
    // The contexts the story declared: a later reviewer's brief counts the stories built in each.
    contexts: said.contexts || [],
    // The builder's model and effort as the brief set them, and the requests its transcript shows off that model and off
    // that effort, of all of them.
    models: briefed ? { builder: briefed, off: roles.builder ? offOf(roles.builder.ran, briefed) : null } : null,
    // The risk review ran at: the brief's and the diff's, the higher.
    // The risk the reviews ran at: the declared one, or the highest re-rating, held at its floors.
    risk: said.risk ? riskNow(root, cfg, said, mine, rerating).level : null,
    // What the brief predicted beside what happened, and the loop the brief ran on, where the tally places the build.
    forecast: said.story && said.risk ? forecastOf(root, cfg, said, mine, lastGate?.size, round(dollars, 2), rerating) : null,
    ran_on: ranOnOf(events),
    // Each head of it CI ran on, with what caused it (D-069): the tally sums those after the second.
    rounds,
    gates: { runs: gates.length, failed: gates.filter((e) => e.exit === 1).length },
    // The pushed heads whose CI went red, each once however often ci looked: a quality signal the tally weighs. And
    // what CI spent on the head it last followed, as the ci step recorded it (AC72): each run's wall and each job's,
    // and whether the compile cache was cold. A report written before records none, and the tally reads it so.
    // Each red head is kept by name too, the ones the ci step's record carries past a fix included (AC93).
    // The class of the change CI ran on (lib.mjs classOf): health sets a run only against runs of its class.
    ci: { red: new Set(events.filter((e) => e.step === 'ci' && e.exit === 1).map((e) => e.commit || e.at)).size, red_heads: redHeadsOf(dir), class: classAt(root, cfg, readJson(path.join(dir, 'ci.json'))?.head, mine), ...ciTimeOf(readJson(path.join(dir, 'ci.json'))) },
    // What each full check of the run spent, as its gate measured it: each phase's wall, own CPU and load, the machine with
    // the identity of its power state,
    // and the last check's tests and loop test files with theirs; an earlier check's tests are its own gate's
    // record, not carried again.
    suite: gates
      .filter((e) => e.suite)
      .map((e, i, all) => {
        const { suites, machine, ...rest } = e.suite
        return { commit: e.commit, ...rest, ...(machine === undefined ? {} : { machine: withPowerState(machine) }), ...(i === all.length - 1 && suites ? { suites } : {}) }
      }),
    review: {
      findings: findings.length,
      fixed: findings.filter((f) => f.answer && f.answer.fixed).length,
      rejected: findings.filter((f) => f.answer && f.answer.rejected).length,
      // The closing reviewer's low findings nothing answered, which the retro looks at again (D-062).
      noted: notedOf(reviews).map(({ id, title, where, why }) => ({ id, title, where, why })),
      severities: severitiesOf(findings),
      // By reviewer kind, each with its severities: the judge counts the general reviewer's (P33).
      by_kind: findingsByKind(reviews),
      reads,
      own: ours,
    },
    // The tests of the browser it adds or changes, run again and again before it landed; and the tests that failed and then
    // passed on the same code.
    repeated: spec ? repeatedOf(cfg, dir) : null,
    now_and_then: nowAndThenOf(dir),
    // The screens drawn for its reviewers, by name: the pictures themselves stay in the build's records (D-047).
    pictures: picturesOf(dir),
    usage,
    // What the builder's tool results cost to carry, by tool and by step, and each compaction of its session (D-030,
    // P41).
    // The builder's own requests by loop step, with the findings answered in each (ST101); absent from a report written
    // before, which the tally reads as not measured.
    ...((t) => ({ carry: t?.carry || null, steps: t?.steps || null, compactions: t ? t.compactions.map((c) => ({ ...c, findings_after: reviews.flatMap((r) => r.reviews || []).filter((v) => Date.parse(v.at || '') > Date.parse(c.at)).reduce((n, v) => n + (v.findings || []).length, 0) })) : null }))(trailOf(transcript, span, events, cfg.prices, findings.filter((f) => f.answer?.at).map((f) => Date.parse(f.answer.at)).filter(Number.isFinite))),
    // A declared model trial the brief put the story in (D-030): the tally counts the build there, not apart.
    trials: said.models?.trials || [],
    loop,
    line,
  }
  // Landed, the loop that runs this is the landed one (loop.mjs fetches the base before it takes its copy for a report):
  // its measures run once over this build's report, so a measure the story adds shows on its own build.
  if (status === 'landed') out.measures = { loop: loop.commit || null, lines: measuresOver(root, cfg, [out]) }
  // Clean before it is written anywhere, then shared with every other clone; a push that fails leaves it waiting.
  const { record } = cleanRecord(whoOf(root, cfg), out)
  writeJson(path.join(dir, 'report.json'), record)
  keepReport(root, record)
  const shared_as = shareText(cfg, shareRecords(root, cfg))
  return { data: record, text: [record.line, roundsText(rounds), ...ownLines(ours), ...record.review.noted.map((f) => `noted ${f.id} ${f.title} at ${f.where}`), repeatedText(record.repeated), ...nowAndThenLines(record.now_and_then), shared_as].filter(Boolean).join('\n'), story, fields: { status, kind } }
}
