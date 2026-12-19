// tally.mjs: the retro's tally, a script over every run's report in every worktree of the clone (AC16, AC25), the
// health line that follows each landed story with no agent, and when the retro is due (AC26): every few landed stories,
// or on a threshold newly crossed. It reads each run's own transcripts too, found by the report's session under
// Claude Code's projects folder, for what a report does not keep: every read a role made, the shell's included, and
// each shell command's kind and the tokens its output carries into later turns (AC32, AC37). The retro's one proposing
// agent reads the tally; its proposals, read from its own transcript, go into the project's list (the config's
// proposals, a spec the spec path takes), each with an id and a state, and David's decision on each is recorded there
// (AC31). When the retro was last done is kept in the clone's shared git directory, where every worktree finds it.
// Before the proposer proposes, a script gives it the loop's facts: each file of the loop with the guarantees it
// enforces (retro brief, retro facts); each proposal it records carries those facts, its expectations in the tally's
// own units and its advice, and waits for David whatever its advice. The tally judges each landed loop change once
// five builds of a size ran on it, against that size's builds before it, on cost, time and quality (findings by
// severity, CI runs red on the pushed head, defects found later in landed code), and its proposals' expectations; it
// names the changes that share a window of builds as a set, and the risk triggers the briefs keep predicting over or
// under their diffs. Nothing here reverts or changes anything: David decides (EP16's AC20 to AC22, Proofhouse's M0.01u,
// M0.01zt and M0.01zu).
import fs from 'node:fs'
import path from 'node:path'
import {
  LEVELS,
  SIZES,
  agentOf,
  allAt,
  byTime,
  cacheLifetime,
  config,
  files,
  finalJson,
  findingsByKind,
  git,
  landedStory,
  loopGlobs,
  matches,
  measure,
  now,
  offOf,
  options,
  patchOf,
  priceOf,
  readJson,
  readLines,
  refuse,
  requestOfLine,
  runKind,
  sessionId,
  sharedDir,
  splitOf,
  splitText,
  top,
  writeJson,
} from './lib.mjs'
import { proposalRecord, reportRecord, storyId, storyIds, trailerGrep, trailerKeys } from './mapping.mjs'
import { entriesOf, othersOf, spanOf, spanRecord, startOf, usageOf } from './span.mjs'

const round = (n, places = 2) => Math.round(n * 10 ** places) / 10 ** places
const median = (xs) => {
  const s = xs.filter(Number.isFinite).sort((a, b) => a - b)
  if (!s.length) return null
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}
const mean = (xs) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : null)
const money = (n) => `$${Number(n).toFixed(2)}`
const pct = (r) => `${r >= 1 ? '+' : ''}${Math.round((r - 1) * 100)}%`
const grouped = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',')
// The tools whose calls read facts a script could give: reading, searching and listing the code.
const FACT_TOOLS = new Set(['Read', 'Grep', 'Glob', 'LS'])
// The shell commands that read the same facts, by kind.
const SHELL_READS = new Set([
  'cat', 'head', 'tail', 'sed', 'awk', 'grep', 'rg', 'find', 'ls', 'wc', 'tree', 'jq', 'less', 'stat', 'file', 'diff',
  'git show', 'git diff', 'git log', 'git status', 'git blame', 'git ls-files', 'git ls-tree', 'git grep',
  'git rev-parse', 'git cat-file', 'rtk read',
])
// The words that only wrap a command, and the commands whose kind is their first argument too.
const WRAPPERS = new Set(['rtk', 'bypass', 'env', 'command', 'exec', 'time', 'nice'])
const WITH_SUB = new Set(['git', 'dev', 'cargo', 'nix', 'npm', 'npx', 'gh'])
const KINDS = ['input', 'output', 'cache_read', 'cache_write']
// A tool's output in tokens, at about four characters a token: a transcript keeps the text, not its count.
const CHARS_PER_TOKEN = 4

// Every report in every worktree of the clone, oldest first: each story's report.json, and the workflow loop's
// result.json from before (feat-<story>-<date>/), read for what both give; then each report kept in the shared git
// directory (P10), so a build whose worktree is gone is still tallied. A report found twice (a worktree's and its
// copy) counts once, the worktree's.
export const reports = (root, cfg) => {
  const trees = (git(['worktree', 'list', '--porcelain'], { cwd: root, allow: true }) || '')
    .split('\n')
    .filter((l) => l.startsWith('worktree '))
    .map((l) => l.slice('worktree '.length))
  const out = []
  const seen = new Set()
  const kept = path.join(sharedDir(root), 'reports')
  const found = [...new Set([root, ...trees])].flatMap((tree) => {
    const folder = path.join(tree, cfg.records)
    try {
      return fs
        .readdirSync(folder, { withFileTypes: true })
        .filter((e) => e.isDirectory())
        .map((e) => ({ tree, name: e.name, file: [path.join(folder, e.name, 'report.json'), path.join(folder, e.name, 'result.json')].find((f) => fs.existsSync(f)) }))
    } catch {
      return []
    }
  })
  let copies = []
  try {
    copies = fs.readdirSync(kept).filter((n) => n.endsWith('.json')).sort()
  } catch {
    copies = []
  }
  found.push(...copies.map((n) => ({ tree: kept, name: storyId(n.replace(/(--.*)?\.json$/, '')), file: path.join(kept, n), copy: true })))
  const runs = new Set()
  for (const { tree, name, file, copy } of found) {
    if (!file || seen.has(fs.realpathSync(file))) continue
    seen.add(fs.realpathSync(file))
    // A report written before D-012 (its story an E id under `epic`), read in the new words (mapping.mjs).
    const r = reportRecord(readJson(file))
    if (!r || typeof r !== 'object') continue
    const key = `${r.story || storyId(name)}\0${r.session || ''}\0${r.at || ''}`
    if (copy && runs.has(key)) continue
    runs.add(key)
    const old = path.basename(file) === 'result.json'
    const dated = name.match(/(\d{8})-(\d{6})$/)
    out.push({
      ...r,
      // The records the run left in a worktree, while one still holds them: its events and its review records.
      // Under its ST id, or the E id a run begun before D-012 keeps.
      dir: [...new Set([root, ...trees])].flatMap((t) => storyIds(r.story || name).map((id) => path.join(t, cfg.records, id))).find((d) => fs.existsSync(d)) || null,
      story: r.story || storyId(name),
      at: r.at || (dated ? `${dated[1].slice(0, 4)}-${dated[1].slice(4, 6)}-${dated[1].slice(6)}T${dated[2].slice(0, 2)}:${dated[2].slice(2, 4)}:${dated[2].slice(4)}Z` : null),
      status: old && r.status === 'done' ? 'landed' : r.status,
      size: typeof r.size === 'object' && r.size ? r.size : { declared: r.size || null },
      where: tree,
      old,
      ran_on: r.ran_on || (copy ? null : ranOn(path.join(tree, cfg.records, name), r)) || r.loop?.commit || null,
    })
  }
  return recount(root, cfg, out.sort(byTime))
}

// A report written before the span (span.mjs, P32) read again from its run's transcripts while they remain, by the same
// span the report now computes, oldest first, so a run nested in a later one is counted before it (EP16's AC50). Its
// usage is replaced here, in what the tally counts, and never on disk: the report stays as it was written. One whose
// session's transcript is gone is counted as written (`as_written`: its transcripts gone), and so is one whose start
// nothing records (its brief's event and its transcript's brief both gone, or a change to the specs whose commits this
// clone does not hold).
const recount = (root, cfg, list) => {
  const spans = new Map()
  const keyOf = (r) => `${r.story}\0${r.session}`
  for (const r of list) {
    if (r.span || r.old || !r.session) continue
    const file = sessionFile(r.session)
    if (!file) {
      r.as_written = 'its transcripts gone'
      continue
    }
    const others = othersOf(
      list.filter((x) => x.session === r.session && x !== r && byTime(x, r) < 0).map((x) => (spans.has(keyOf(x)) ? { ...x, span: spans.get(keyOf(x)) } : x)),
      r.story,
      r.session,
    )
    const kind = runKind(r)
    const spec = kind === 'specs' ? specOf(root, cfg, r) : null
    const start = startOf({
      kind,
      story: r.story,
      session: r.session,
      events: r.dir ? readLines(path.join(r.dir, 'events.jsonl')) : [],
      transcript: file,
      paths: spec?.paths || [],
      committed: spec ? spec.committed : NaN,
      others,
      strict: true,
    })
    const end = Date.parse(r.at)
    if (start === null || !Number.isFinite(end)) {
      r.as_written = 'its start not found'
      continue
    }
    const span = spanOf(start, end, others)
    const unpriced = new Set()
    const reviewers = new Map()
    for (const v of reviewsOf(r).flatMap((x) => x.reviews || [])) reviewers.set(v.agent, `reviewer:${v.kind}`)
    const { entries } = entriesOf({ project: path.dirname(file), session: r.session, span, prices: cfg.prices, unpriced, reviewers })
    const { tokens, dollars, roles, minutes } = usageOf(entries, span)
    const builder = entries.find((e) => e.role === 'builder')
    if (roles.builder) {
      roles.builder.failures = r.usage?.roles?.builder?.failures || 0
      Object.assign(roles.builder, cacheLifetime(builder.list, cfg.prices))
      roles.builder.effort = roles.builder.effort || r.models?.builder?.effort || null
    }
    r.written = { dollars: r.usage?.dollars ?? null, minutes: r.usage?.minutes ?? null }
    r.usage = {
      ...r.usage,
      agents: entries.map(({ list: _, ...e }) => e),
      roles: Object.fromEntries(Object.keys(roles).sort().map((k) => [k, roles[k]])),
      tokens,
      dollars: Math.round(dollars * 100) / 100,
      unpriced: [...unpriced].sort(),
      minutes: Math.round(minutes * 10) / 10,
    }
    r.recounted = spanRecord(span)
    spans.set(keyOf(r), r.recounted)
  }
  return list
}

// A change to the specs alone, for a report written before its span: its commits up to the head it reported, from the
// one whose patch-id names it (its id, lib.mjs specChange), the paths they change and its first commit's time; null when
// this clone does not hold them.
const specOf = (root, cfg, r) => {
  const id = String(r.story).replace(/^spec-/, '')
  const tip = r.head && git(['rev-parse', '--verify', '-q', `${r.head}^{commit}`], { cwd: root, allow: true })
  if (!tip || !id) return null
  const chain = (git(['rev-list', '--first-parent', '--max-count=50', tip], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
  const at = chain.findIndex((sha) => String(patchOf(root, `${sha}^`, sha) || sha).startsWith(id))
  if (at < 0) return null
  const mine = chain.slice(0, at + 1)
  const paths = [...new Set(mine.flatMap((sha) => (git(['diff-tree', '--no-commit-id', '--name-only', '-r', sha], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)))].sort()
  return { paths, committed: Date.parse(git(['log', '-1', '--format=%aI', mine[mine.length - 1]], { cwd: root, allow: true })) }
}

// A run's review records, from the records a worktree still holds: none once they are gone.
const reviewsOf = (r) => {
  if (!r.dir) return []
  let names = []
  try {
    names = fs.readdirSync(r.dir).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
  } catch {
    return []
  }
  return names.map((n) => readJson(path.join(r.dir, n), {})).sort(byTime)
}

const sizeOf = (r) => r.size?.declared || r.size?.size || null
// The risk a build declared, or, from before risks were declared, the one its brief ran at: its forecast's, else its
// last passing brief's in the records a worktree still holds, else the risk its report says the reviews ran at (the
// brief's, at its floors); null when none says. A judge's window is a size and that risk.
const riskOf = (r) => {
  if (!('brief_risk' in r)) {
    const briefs = r.dir ? readLines(path.join(r.dir, 'events.jsonl')).filter((e) => e && e.step === 'brief' && e.exit === 0 && e.risk && (!r.at || !e.at || e.at <= r.at)) : []
    r.brief_risk = briefs.length ? briefs[briefs.length - 1].risk : null
  }
  return r.forecast?.risk?.predicted?.declared || r.forecast?.risk?.predicted?.level || r.brief_risk || r.risk || null
}
const windowOf = (r) => [sizeOf(r), riskOf(r)].filter(Boolean).join(' ')

// The loop a build ran on, for a report written before the report named it: the one its brief ran (the last brief that
// passed before its report), since every step runs as origin/main has it then; else its first step's.
const ranOn = (dir, r) => {
  const events = readLines(path.join(dir, 'events.jsonl')).filter((e) => e && e.loop?.commit && (!r.at || !e.at || e.at <= r.at))
  const briefs = events.filter((e) => e.step === 'brief' && e.exit === 0)
  return (briefs.length ? briefs[briefs.length - 1] : events[0])?.loop?.commit || null
}

// A shell command's kind: its program, past any `cd …`, variables and wrappers, with its subcommand for git and the
// launchers, and the script (and the loop's step) for node and python. rtk wraps a command, but `rtk read <file>` is
// rtk's own file reader: its kind is `rtk read`, a read (EP16's AC10), never the shell's `read`.
export const shellKind = (command) => {
  const segments = String(command || '')
    .replace(/\\\n/g, ' ')
    .split(/&&|\|\||;|\||\n/)
    .map((s) => s.trim())
    .filter((s) => s && !s.startsWith('#'))
  const bare = (s) => /^cd(\s|$)/.test(s) || s.split(/\s+/).every((w) => /^[A-Za-z_][A-Za-z0-9_]*=/.test(w))
  let words = (segments.find((s) => !bare(s)) || '').split(/\s+/).filter((w) => w && !/^[<>]|^\d?>/.test(w))
  while (words.length) {
    if (path.basename(words[0]) === 'rtk' && words[1] === 'read') return 'rtk read'
    if (/^[A-Za-z_][A-Za-z0-9_]*=/.test(words[0]) || WRAPPERS.has(words[0])) words = words.slice(1)
    else if (words[0] === 'timeout') {
      words = words.slice(1)
      while (words[0]?.startsWith('-')) words = words.slice(1)
      words = words.slice(1)
    } else break
  }
  const name = path.basename(words[0] || '')
  const rest = words.slice(1).filter((w, i, all) => !w.startsWith('-') && !(name === 'git' && all[i - 1] === '-C'))
  if (WITH_SUB.has(name)) return rest[0] ? `${name} ${rest[0]}` : name
  if (name === 'node' || /^python3?$/.test(name)) {
    const script = rest[0] ? path.basename(rest[0]) : ''
    return [name, script, script === 'loop.mjs' ? rest[1] : null].filter(Boolean).join(' ')
  }
  return name
}
export const shellReads = (kind, command) => SHELL_READS.has(kind) && !(kind === 'sed' && /\s-i/.test(String(command)))

// Claude Code's projects folder, and a session's transcript in any project of it.
const projects = () => path.join(process.env.CLAUDE_CONFIG_DIR || path.join(process.env.HOME || '', '.claude'), 'projects')
const sessionFiles = new Map()
const sessionFile = (session) => {
  if (!session) return null
  if (sessionFiles.has(session)) return sessionFiles.get(session)
  let found = null
  try {
    for (const dir of fs.readdirSync(projects())) {
      const file = path.join(projects(), dir, `${session}.jsonl`)
      if (fs.existsSync(file)) {
        found = file
        break
      }
    }
  } catch {
    found = null
  }
  sessionFiles.set(session, found)
  return found
}
const textOf = (c) => (typeof c === 'string' ? c : Array.isArray(c) ? c.map((b) => (b && b.type === 'text' ? b.text : '')).join('') : '')

// The tool calls of one transcript, its lines from start to end: each with its tool, its command (Bash), the request
// that made it (`at`, its index among the requests), the tokens of its output, and those tokens times the requests after
// its own, which read that output again; and the requests themselves, in order, each with its time, model and usage.
const callsOf = (file, start, end) => {
  const from = Date.parse(start)
  const to = Date.parse(end) + 1000
  const order = new Map()
  const requests = []
  const uses = new Map()
  const sizes = new Map()
  for (const line of readLines(file)) {
    const t = Date.parse(line.timestamp)
    if (Number.isFinite(from) && !(t >= from)) continue
    if (Number.isFinite(to) && !(t <= to)) continue
    const m = line.message
    if (!m || !Array.isArray(m.content)) continue
    const r = requestOfLine(line)
    if (r) {
      const key = r.key
      if (!order.has(key)) {
        order.set(key, order.size)
        requests.push({ at: t, model: r.model, effort: r.effort, usage: m.usage })
      }
      for (const b of m.content) {
        if (b && b.type === 'tool_use') uses.set(b.id, { name: b.name || '?', command: b.name === 'Bash' ? String(b.input?.command || '') : null, at: order.get(key) })
      }
    } else if (line.type === 'user') {
      for (const b of m.content) if (b && b.type === 'tool_result') sizes.set(b.tool_use_id, textOf(b.content).length)
    }
  }
  const calls = [...uses.entries()].map(([id, u]) => {
    const tokens = Math.ceil((sizes.get(id) || 0) / CHARS_PER_TOKEN)
    return { ...u, tokens, carried: tokens * Math.max(0, order.size - u.at - 1) }
  })
  return { calls, requests }
}

// How a build's builder ran, request by request (EP16's AC32): the split its report keeps; for a report written before
// reports kept it, the split its transcript shows while it remains; else the one model its report names, at an effort
// not known. Set against the model the config sets the builder and the effort its brief set.
export const ranOf = (cfg, r) => {
  if (r.ran_as) return r.ran_as
  const own = r.usage?.roles?.builder
  let split = Array.isArray(own?.ran) ? own.ran : null
  let from = 'report'
  if (!split) {
    const file = sessionFile(r.session)
    const a = (r.usage?.agents || []).find((x) => x.role === 'builder')
    const requests = file && a ? callsOf(file, a.start, a.end).requests : []
    if (requests.length) {
      split = splitOf(requests)
      from = 'transcript'
    } else split = own?.model ? [{ model: own.model, effort: null, requests: own.requests || 0 }] : []
  }
  const briefed = { model: r.models?.builder?.model || cfg.models.builder.model, effort: r.models?.builder?.effort || null }
  r.ran_as = { split, from, off: offOf(split, briefed) }
  return r.ran_as
}

// The builds the numbers count: landed stories alone, never a stopped run or a change to the specs alone. A build any of
// whose builder requests ran off the configured model is kept apart: out of health, the size baselines, the effort
// trial, the judge's verdicts on loop changes and the verdict on a role's model, and listed with its split (AC32).
export const builds = (root, cfg, found = reports(root, cfg)) => {
  const landed = found.filter(landedStory)
  const apart = landed.filter((r) => ranOf(cfg, r).off.model > 0)
  return { landed, all: landed.filter((r) => !apart.includes(r)), apart }
}

// The effort trial's builds: briefed into it, and every builder request run at its effort, none off the configured
// model (AC33). Nothing in the loop sets a session's effort, so the brief's word is not taken for it.
export const trialBuilds = (cfg, rs) => {
  const trial = cfg.models.builder.trial
  if (!trial) return []
  return rs.filter((r) => r.models?.builder?.trial && ranOf(cfg, r).off.model === 0 && allAt(ranOf(cfg, r).split, trial.effort))
}

// Each role's tool calls and requests in a report, read from the run's own transcripts, a call's `at` the index of its
// request in the role's list: none for a role whose transcripts are gone.
// Each agent's first request is named in `starts`, so a measure of one request after another never joins two agents.
// Read once per report: the role measures and the loop changes' windows both ask.
const seenByReport = new WeakMap()
const transcriptsOf = (r) => {
  if (seenByReport.has(r)) return seenByReport.get(r)
  const file = sessionFile(r.session)
  const byRole = {}
  seenByReport.set(r, byRole)
  if (!file) return byRole
  for (const a of r.usage?.agents || []) {
    const own = a.role === 'builder' ? file : path.join(path.dirname(file), r.session, 'subagents', `agent-${a.id}.jsonl`)
    if (!fs.existsSync(own)) continue
    const { calls, requests } = a.role === 'builder' ? callsOf(own, a.start, a.end) : callsOf(own, null, null)
    const x = (byRole[a.role] = byRole[a.role] || { calls: [], requests: [], starts: [] })
    x.starts.push(x.requests.length)
    x.calls.push(...calls.map((c) => ({ ...c, at: c.at + x.requests.length })))
    x.requests.push(...requests)
  }
  return byRole
}

const readsFacts = (c) => FACT_TOOLS.has(c.name) || (c.command !== null && shellReads(shellKind(c.command), c.command))

// Whether reads went together (P43, EP16's AC90): a role's read requests, those whose every tool call only reads, and
// those of them that directly follow another read request of the same agent, each paying the whole context again for
// a read that could have gone with the one before. Null for a role whose transcripts are gone.
const togetherOf = (seen) => {
  if (!seen || !seen.requests.length) return null
  const byRequest = new Map()
  for (const c of seen.calls) byRequest.set(c.at, [...(byRequest.get(c.at) || []), c])
  const reads = (i) => (byRequest.get(i) || []).length > 0 && byRequest.get(i).every(readsFacts)
  const starts = new Set(seen.starts || [0])
  const out = { reads: 0, after_read: 0 }
  for (let i = 0; i < seen.requests.length; i++) {
    if (!reads(i)) continue
    out.reads += 1
    if (!starts.has(i) && reads(i - 1)) out.after_read += 1
  }
  return out
}
// A build's read requests by role, from its transcripts; null when none of its transcripts remains.
const buildTogether = (r) => {
  const seen = transcriptsOf(r)
  const roles = Object.fromEntries(
    Object.keys(seen)
      .sort()
      .map((role) => [role, togetherOf(seen[role])])
      .filter(([, t]) => t),
  )
  return Object.keys(roles).length ? roles : null
}
// The read requests after another in a build, every role's together: what the loop changes set beside dollars.
const afterReads = (r) => {
  const roles = buildTogether(r)
  return roles ? Object.values(roles).reduce((n, t) => n + t.after_read, 0) : null
}

// What giving a role its facts from a script would save in one build (the first retro's P2): the requests it would
// remove, those whose every tool call reads facts, priced by their cache reads and output at the role's prices; less the
// cache write of the facts added (what those reads returned, which still enters the context, at the cache rate the
// role's requests were written at). The facts are re-read by later requests either way, so their re-reads are not
// counted. Null with no price or no transcript.
const removedOf = (cfg, model, seen) => {
  const p = priceOf(cfg.prices, model)
  if (!p || !seen || !seen.requests.length) return null
  const byRequest = new Map()
  for (const c of seen.calls) byRequest.set(c.at, [...(byRequest.get(c.at) || []), c])
  const hour = seen.requests.some((r) => (r.usage?.cache_creation?.ephemeral_1h_input_tokens || 0) > 0)
  const write = hour ? p.cache_write_1h : p.cache_write_5m
  const out = { requests: 0, of: seen.requests.length, cache_read: 0, output: 0, facts: 0 }
  for (const [i, calls] of byRequest) {
    if (!calls.every(readsFacts)) continue
    const u = seen.requests[i]?.usage || {}
    out.requests += 1
    out.cache_read += u.cache_read_input_tokens || 0
    out.output += u.output_tokens || 0
    out.facts += calls.reduce((n, c) => n + c.tokens, 0)
  }
  out.read_dollars = (out.cache_read * p.cache_read) / 1e6
  out.output_dollars = (out.output * p.output) / 1e6
  out.facts_dollars = (out.facts * write) / 1e6
  out.dollars = out.read_dollars + out.output_dollars - out.facts_dollars
  return out
}

// A build's cache lifetime: the builder's longest wait and its cache writes against the 5-minute rate, as its report
// recorded them, else measured from its transcript; null with neither.
const cacheOf = (cfg, r, seen) => {
  const own = r.usage?.roles?.builder
  if (own && Number.isFinite(own.longest_wait_seconds) && own.cache_writes) return { longest_wait_seconds: own.longest_wait_seconds, cache_writes: own.cache_writes }
  return seen?.requests?.length ? cacheLifetime(seen.requests, cfg.prices) : null
}

// A role's dollars by kind of token at the config's prices; the cache writes are what the role's dollars leave, as
// the report priced each at its own cache's price. Null when the role has no price or no dollars.
const byKindOf = (cfg, role) => {
  const p = priceOf(cfg.prices, role.model)
  if (!p || !Number.isFinite(role.dollars)) return null
  const t = role.tokens || {}
  const out = { input: ((t.input || 0) * p.input) / 1e6, output: ((t.output || 0) * p.output) / 1e6, cache_read: ((t.cache_read || 0) * p.cache_read) / 1e6 }
  out.cache_write = Math.max(0, role.dollars - out.input - out.output - out.cache_read)
  return out
}

// A story's size measured again with the config's rule today, from its branch as its report left it: from where the
// branch left the base (the merge that brought its head in, or its first commit's parent while it is not merged) to
// its head. Null when its head is not in this clone.
const remeasure = (root, cfg, r) => {
  const tip = r.head && git(['rev-parse', '--verify', '-q', `${r.head}^{commit}`], { cwd: root, allow: true })
  if (!tip) return null
  const merges = (git(['rev-list', '--ancestry-path', '--first-parent', `${tip}..${cfg.base}`], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
  let from = merges.length ? git(['merge-base', tip, `${merges[merges.length - 1]}^1`], { cwd: root, allow: true }) : null
  if (!from) {
    const shas = (git(['log', '--format=%H', '-E', `--grep=${trailerGrep(r.story)}`, tip], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
    from = shas.length ? git(['rev-parse', '--verify', '-q', `${shas[shas.length - 1]}^`], { cwd: root, allow: true }) : null
  }
  if (!from || from === tip) return null
  return measure(root, cfg, from, sizeOf(r), { testsOnly: Boolean(r.size?.tests_only), to: tip })
}

// A size's baseline: the config's, but a provisional one is set from the size's first runs once it has enough.
export const baselineOf = (cfg, size, all) => {
  const given = cfg.health.baseline[size] || null
  if (!given || !given.provisional) return given
  const settle = cfg.health.settle || 5
  const runs = all.filter((r) => sizeOf(r) === size && Number.isFinite(r.usage?.dollars))
  if (runs.length < settle) return given
  const first = runs.slice(0, settle)
  return {
    dollars: round(median(first.map((r) => r.usage.dollars))),
    minutes: round(median(first.map((r) => r.usage.minutes)), 1),
    provisional: false,
    from: `its first ${settle} runs: ${first.map((r) => r.story).join(', ')}`,
  }
}

// The builder's effort trial: its builds against the earlier builds of their size, by review findings; and the
// builds briefed into it whose builder ran requests at another effort, which it does not count (AC33).
const trialOf = (cfg, all, landed) => {
  const trial = cfg.models.builder.trial
  if (!trial) return null
  const findings = (r) => r.review?.findings ?? 0
  const inTrial = trialBuilds(cfg, all)
  const briefed = landed.filter((r) => r.models?.builder?.trial)
  const off = briefed.filter((r) => ranOf(cfg, r).split.some((x) => x.effort && x.effort !== trial.effort))
  const firstAt = briefed.length ? briefed[0] : null
  const earlier = all.filter((r) => !r.old && r.review && !r.models?.builder?.trial && trial.sizes.includes(sizeOf(r)) && (!firstAt || byTime(r, firstAt) < 0))
  const bySize = {}
  for (const size of trial.sizes) {
    const theirs = earlier.filter((r) => sizeOf(r) === size)
    bySize[size] = { earlier: theirs.length, findings_per_build: theirs.length ? round(mean(theirs.map(findings))) : null }
  }
  const expected = mean(inTrial.map((r) => bySize[sizeOf(r)]?.findings_per_build).filter(Number.isFinite))
  const actual = mean(inTrial.map(findings))
  const verdict = !inTrial.length ? 'not started' : expected === null ? 'no earlier builds' : actual > expected ? 'rose' : 'held'
  return {
    sizes: trial.sizes,
    effort: trial.effort,
    builds: inTrial.length,
    of: trial.builds,
    briefed: briefed.length,
    off_effort: off.map((r) => ({ story: r.story, split: ranOf(cfg, r).split })),
    findings_per_build: actual === null ? null : round(actual),
    earlier: expected === null ? null : round(expected),
    by_size: bySize,
    verdict,
  }
}

// What CI and the full check spent on a build (AC73), from its report: its CI runs' wall (the longest of them, the
// runs going side by side), its longest job, each job's wall, whether the compile cache was cold, and the full check's
// wall per phase from its last gate that measured them. A report written before CI was recorded records none.
const phasesOfReport = (r) => [...(Array.isArray(r.suite) ? r.suite : [])].reverse().find((x) => Array.isArray(x?.phases))?.phases || null
const ciBuildOf = (r) => {
  const runs = Array.isArray(r.ci?.runs) ? r.ci.runs : []
  const phases = phasesOfReport(r)
  if (!runs.length) return { story: r.story, at: r.at, recorded: false, phases }
  const walls = runs.map((x) => x.wall_seconds).filter(Number.isFinite)
  // Each job's cache as the ci step named it (AC99), when it did: a report from before named the run's alone.
  const jobs = runs.flatMap((x) =>
    (x.jobs || []).filter((j) => Number.isFinite(j.wall_seconds)).map((j) => ({ name: j.name, seconds: j.wall_seconds, ...(typeof j.cold === 'boolean' ? { cold: j.cold } : {}) })),
  )
  const longest = jobs.reduce((m, j) => (!m || j.seconds > m.seconds ? j : m), null)
  return { story: r.story, at: r.at, recorded: true, run: walls.length ? Math.max(...walls) : null, longest, jobs, cold: r.ci.cold ?? null, phases }
}

// The jobs of a build whose cache the ci step named cold.
const coldJobs = (b) => b.jobs.filter((j) => j.cold === true).map((j) => j.name)

// CI's health (AC73): the baseline, the config's (a decision taken at a date) until `settle` warm runs are recorded,
// then the median run wall of the last `last` landed warm runs before the latest; and the latest build flagged when its
// run passes the baseline by the threshold, a job passes the ceiling, or a loop share (a job the config's ci.loopJob
// names) runs longer than the longest other job: add a share, within GitHub's macOS runners, or make the tests
// cheaper. A cold-cache run is named, and left out of the baseline and of the run's flag; its warm jobs are still
// flagged past the ceiling, and a loop share against the warm jobs alone (AC99). A job of a report from before the ci
// step named each job's cache is cold when its run was.
const ciHealthOf = (cfg, builds) => {
  const h = { threshold: 1.25, ceiling: 180, settle: 5, last: 10, ...(cfg.health.ci || {}) }
  const recorded = builds.filter((b) => b.recorded && Number.isFinite(b.run))
  const latest = recorded[recorded.length - 1] || null
  const warm = recorded.filter((b) => b !== latest && b.cold !== true).slice(-h.last)
  const baseline =
    warm.length >= h.settle
      ? {
          seconds: round(median(warm.map((b) => b.run)), 1),
          provisional: false,
          at: String(warm[warm.length - 1].at || '').slice(0, 10) || null,
          builds: warm.map((b) => b.story),
          from: `the median of the last ${warm.length} landed warm runs`,
        }
      : h.baseline || null
  const flags = []
  if (latest) {
    if (latest.cold !== true && baseline && latest.run > baseline.seconds * h.threshold) {
      flags.push({ kind: 'run', story: latest.story, seconds: latest.run, baseline: baseline.seconds, threshold: h.threshold })
    }
    const warmJobs = latest.jobs.filter((j) => (typeof j.cold === 'boolean' ? !j.cold : latest.cold !== true))
    // A loop share longer than every other job is flagged as that, with its remedy, and not again past the ceiling.
    const loop = new RegExp(cfg.ci?.loopJob || '^loop tests\\b')
    const others = warmJobs.filter((x) => !loop.test(x.name))
    const top = others.reduce((m, j) => (!m || j.seconds > m.seconds ? j : m), null)
    const shares = warmJobs.filter((x) => loop.test(x.name) && top && x.seconds > top.seconds)
    for (const j of warmJobs.filter((x) => x.seconds > h.ceiling && !shares.includes(x))) flags.push({ kind: 'job', story: latest.story, name: j.name, seconds: j.seconds, ceiling: h.ceiling })
    for (const j of shares) flags.push({ kind: 'loop', story: latest.story, name: j.name, seconds: j.seconds, longest: top })
  }
  const pctOf = (b) => (baseline ? `, ${pct(b.run / baseline.seconds)}` : '')
  const flagText = (f) =>
    f.kind === 'run'
      ? `its run past ${Math.round(f.threshold * 100)}% of the baseline`
      : f.kind === 'job'
        ? `${f.name} ${f.seconds} s past the ${f.ceiling} s ceiling`
        : `${f.name} ${f.seconds} s longer than every other job (${f.longest.name} ${f.longest.seconds} s): add a share, within GitHub's macOS runners, or make the tests cheaper`
  const line = !latest
    ? 'CI: no landed build records its CI yet'
    : latest.cold === true
      ? `CI of ${latest.story}: run ${latest.run} s, a cold cache${coldJobs(latest).length ? ` (${coldJobs(latest).join(', ')})` : ''}: named, and left out of the baseline; flagged: ${flags.map(flagText).join('; ') || 'none'}`
      : `CI of ${latest.story}: run ${latest.run} s${baseline ? ` (baseline ${baseline.seconds} s${pctOf(latest)})` : ''}${latest.longest ? `, longest job ${latest.longest.name} ${latest.longest.seconds} s` : ''}; flagged: ${flags.map(flagText).join('; ') || 'none'}`
  const where = baseline?.provisional !== false && baseline?.at ? `, recorded ${baseline.at}` : baseline?.at ? `, as of ${baseline.at}` : ''
  const baselineText = baseline
    ? `CI baseline: ${baseline.seconds} s${baseline.provisional ? ', provisional' : ''}${where}, from ${baseline.from || 'no builds'}${(baseline.builds || []).length ? ` (${baseline.builds.join(', ')})` : ''}`
    : 'CI baseline: none'
  return { baseline, flags, cold: latest?.cold === true ? latest.story : null, latest: latest?.story || null, line, baseline_text: baselineText, threshold: h.threshold, ceiling: h.ceiling }
}

// The project's list of proposals: each with its id and its state, as the retro recorded it and David decided.
const proposalsFile = (root, cfg) => path.join(root, cfg.proposals)
const listOf = (root, cfg) => {
  const data = readJson(proposalsFile(root, cfg), null)
  return data && Array.isArray(data.proposals) ? data : { about: ABOUT, proposals: [] }
}
// The list as the base (origin/main) has it, with what this worktree's copy adds: a decision on a proposal the base has
// (same id, same title), and a proposal the base lacks, renumbered after the base's when its id is taken there; so a
// retro run in a worktree behind the base never repeats an id.
const mergedList = (root, cfg) => {
  const mine = listOf(root, cfg)
  let theirs = null
  try {
    theirs = JSON.parse(git(['show', `${cfg.base}:${cfg.proposals}`], { cwd: root, allow: true }) || 'null')
  } catch {
    theirs = null
  }
  if (!theirs || !Array.isArray(theirs.proposals)) return mine
  const list = { ...theirs, proposals: [...theirs.proposals] }
  const taken = []
  for (const p of mine.proposals) {
    const i = list.proposals.findIndex((x) => x.id === p.id)
    if (i < 0) list.proposals.push(p)
    else if (list.proposals[i].title === p.title) list.proposals[i] = p
    else taken.push(p)
  }
  let n = maxId(list.proposals)
  for (const p of taken) list.proposals.push({ ...p, id: `P${++n}` })
  return list
}
const maxId = (proposals) => Math.max(0, ...proposals.map((p) => Number(String(p.id).replace(/^P/, '')) || 0))
const ABOUT =
  "The retro's proposals, each with its id and its state: open, accepted (naming its story) or dropped (with David's reason). " +
  '`loop.mjs retro record` adds them, `loop.mjs retro decide` records each decision, and the next retro reads them all.'

// The loop's files, and the guarantees each enforces: a path is in the loop when its domain's globs match it, and it
// enforces each guarantee whose files the config's retro.guarantees names it among.
export const factsOf = (cfg, paths) =>
  paths.map((file) => {
    const p = String(file).replace(/^\.\//, '')
    const guarantees = Object.entries(cfg.retro.guarantees || {})
      .filter(([, globs]) => matches(globs, p))
      .map(([g]) => g)
    return { path: String(file), loop: matches(loopGlobs(cfg), p), guarantees }
  })

// The measures an expectation may name, each a median per build the tally gives, and how a change in it is written.
const MEASURES = { dollars: (n) => `${n < 0 ? '-' : '+'}${money(Math.abs(n))}`, minutes: (n) => `${n < 0 ? '-' : '+'}${round(Math.abs(n), 1)} min` }
const signed = (measure, n) => (n === null ? 'not yet' : MEASURES[measure](n))

// The quality signals the judge sets beside cost and time, each a mean per build over the builds that know it (a report
// written before a signal was recorded knows nothing of it), worse when it rises: the critical and high findings, all
// findings, the pushed heads whose CI went red, and the defects later found in the build's landed code. The findings are
// the general reviewer's alone, the one every build has (P33): a build that calls more reviewers finds more without
// being worse. A report's findings by kind are its own, else read from its review records while they remain, else its
// findings as written, every kind together.
const SEVERITIES = ['critical', 'high', 'medium', 'low']
const finite = (n) => (Number.isFinite(n) ? n : null)
const kindsOf = (r) => {
  if (!('kinds' in r)) {
    const records = reviewsOf(r)
    r.kinds = r.review?.by_kind || (records.length ? findingsByKind(records) : null)
  }
  return r.kinds
}
const generalOf = (r) => {
  const kinds = kindsOf(r)
  if (kinds) return kinds.general || { findings: 0, severities: {} }
  return r.review ? { findings: finite(r.review.findings), severities: r.review.severities || null } : null
}
const QUALITY = {
  severe: { name: 'critical and high findings', of: (r) => (generalOf(r)?.severities ? (generalOf(r).severities.critical || 0) + (generalOf(r).severities.high || 0) : null) },
  findings: { name: 'findings', of: (r) => finite(generalOf(r)?.findings) },
  ci_red: { name: 'CI runs red on the pushed head', of: (r) => finite(r.ci?.red) },
  defects: { name: 'defects found later', of: (r, defects) => defects.filter((d) => d.fixes === r.story).length },
}
// Each other reviewer kind's findings a build, shown apart and never a regression: none for a build that knows no kinds.
const otherKinds = (rs) => [...new Set(rs.flatMap((r) => Object.keys(kindsOf(r) || {})))].filter((k) => k !== 'general').sort()

// Each defect a later story or its review found in code that had already landed: a commit on the base carrying, beside
// its own Story:, the fix trailer naming the story whose landed code it fixes. A fix's commits (its tests, then its code)
// may each carry both trailers: a story's fix of another counts once, at its first commit.
export const defectsOf = (root, cfg) => {
  // Each trailer by its name now or before D-012, each id read as its ST id (mapping.mjs).
  const keys = (kind) => trailerKeys(kind).map((k) => `key=${k}`).join(',')
  const log = git(['log', `--format=%H%x00%(trailers:${keys('story')},valueonly,separator=%x2C)%x00%(trailers:${keys('fixes')},valueonly,separator=%x2C)%x01`, cfg.base], { cwd: root, allow: true })
  const out = []
  for (const chunk of String(log || '').split('\x01')) {
    const [sha, story = '', fixes] = chunk.trim().split('\0')
    if (!sha || !fixes) continue
    const own = story.split(',').map((e) => storyId(e.trim())).filter(Boolean)
    for (const fixed of new Set(fixes.split(',').map((e) => storyId(e.trim())).filter(Boolean))) out.push({ commit: sha, story: own[0] || null, fixes: fixed })
  }
  const seen = new Set()
  return out.reverse().filter((d) => {
    const k = `${d.story}\0${d.fixes}`
    if (seen.has(k)) return false
    seen.add(k)
    return true
  })
}

// The builder's reading before its first write, beside dollars (P38): each measure's median over the builds whose
// report recorded it, with how many did; null when none did. Never a regression by itself: it says why dollars moved.
const READING = ['requests', 'context', 'facts_bytes', 'reread_bytes']
const readingSide = (rs) => {
  const known = rs.filter((r) => r.reading && READING.every((k) => Number.isFinite(r.reading[k])))
  if (!known.length) return null
  return { builds: known.length, ...Object.fromEntries(READING.map((k) => [k, round(median(known.map((r) => r.reading[k])), 0)])) }
}
const readingText = (x) =>
  x
    ? `context ${grouped(x.context)} tokens, ${x.requests} requests, facts read ${grouped(x.facts_bytes)} bytes, read again ${grouped(x.reread_bytes)} bytes (${x.builds} build${x.builds === 1 ? '' : 's'})`
    : 'not recorded'

// Each landed loop change on the base: a story whose commits change a file of the loop (or a commit with no story that
// does), landed at its last commit on the base's first-parent chain. A build ran on it when the loop its brief ran has
// that commit (by the chain), or, when its loop is not on the chain, when it ran after the change landed. Each window, a
// size and a declared risk, with builds on it is judged once each side holds `least` of them (P33): the change, whole,
// against the last `before` builds of the window that did not run on it, by the median of dollars and minutes (a ratio past the health threshold a regression) and the mean
// of each quality signal (a rise past its own threshold a regression); and each accepted proposal naming one of its
// stories has its expectations checked on the measure each names, those of one size and measure added. Changes whose
// windows of builds share one are a set. A file of the loop generated from elsewhere (the declaration's table, which
// archcheck regenerates for a product story that changes the declaration) makes no change of the loop. Nothing here
// reverts anything: David decides.
const loopChanges = (root, cfg, all, proposals, defects) => {
  const globs = loopGlobs(cfg)
  const generated = cfg.generated || []
  // Each commit's time, written as the reports write theirs (UTC, toISOString), so the two compare as text.
  const keys = trailerKeys('story').map((k) => `key=${k}`).join(',')
  const log = git(['log', '--first-parent', '-m', '--name-only', `--format=%x00%H %ct %(trailers:${keys},valueonly,separator=%x2C)`, cfg.base], { cwd: root, allow: true })
  if (!log) return []
  const chain = log
    .split('\0')
    .filter((chunk) => chunk.trim())
    .map((chunk) => {
      const [head, ...names] = chunk.split('\n').filter(Boolean)
      const [sha, seconds, stories = ''] = head.split(' ')
      return { sha, at: new Date(Number(seconds) * 1000).toISOString(), story: storyId(stories.split(',')[0].trim()) || null, files: names }
    })
    .reverse()
  const index = new Map(chain.map((c, i) => [c.sha, i]))
  // The changes: each story's commits together, landed at its last; a commit with no story, alone.
  const byKey = new Map()
  chain.forEach((c, j) => {
    const key = c.story || c.sha
    const x = byKey.get(key) || { story: c.story, files: new Set(), at: j }
    for (const f of c.files) if (matches(globs, f) && !matches(generated, f)) x.files.add(f)
    x.at = j
    byKey.set(key, x)
  })
  const builds = all.filter((r) => sizeOf(r) && Number.isFinite(r.usage?.dollars))
  const known = builds.map((r) => index.get(r.ran_on)).filter((i) => i !== undefined)
  const floor = known.length ? Math.min(...known) : -1
  const first = builds.length ? builds[0].at : null
  const recentFrom = all.slice(-(cfg.health.last || 20))[0]?.at || null
  const judge = cfg.retro.judge
  const out = []
  for (const x of [...byKey.values()].sort((a, b) => a.at - b.at)) {
    if (!x.files.size) continue
    const j = x.at
    const c = chain[j]
    if (known.length ? j <= floor : !first || c.at < first) continue
    const on = (r) => {
      const i = index.get(r.ran_on)
      return i !== undefined ? i >= j : Boolean(r.at && r.at >= c.at)
    }
    const stories = x.story ? [x.story] : []
    const theirs = proposals.filter((p) => p.state === 'accepted' && stories.includes(p.story))
    const sizes = {}
    // A window per size and declared risk: like judged with like (P33), never a window that mixes risks.
    for (const key of [...new Set(builds.map(windowOf))].sort()) {
      const size = key.split(' ')[0]
      const after = builds.filter((r) => windowOf(r) === key && on(r)).slice(0, judge.least)
      if (!after.length) continue
      const before = builds.filter((r) => windowOf(r) === key && !on(r)).slice(-judge.before)
      const side = (rs) => ({
        builds: rs.length,
        stories: rs.map((r) => r.story),
        dollars: rs.length ? round(median(rs.map((r) => r.usage.dollars))) : null,
        minutes: rs.length ? round(median(rs.map((r) => r.usage.minutes)), 1) : null,
        // Set beside dollars, never a regression: the median per build of the read requests after another (AC90).
        reads_after_reads: ((xs) => (xs.length ? round(median(xs), 1) : null))(rs.map(afterReads).filter(Number.isFinite)),
        reading: readingSide(rs),
      })
      const per = (rs, of) => {
        const xs = rs.map(of).filter(Number.isFinite)
        return xs.length ? round(mean(xs)) : null
      }
      const severities = (rs) => Object.fromEntries(SEVERITIES.map((v) => [v, per(rs, (r) => (generalOf(r)?.severities ? generalOf(r).severities[v] || 0 : null))]))
      const a = side(after)
      const b = side(before)
      // Each side holds the judge's `least` builds, or the window reads too early: a median of fewer is an accident.
      const judged = after.length >= judge.least && before.length >= judge.least
      const quality = {}
      for (const [q, { of }] of Object.entries(QUALITY)) quality[q] = { before: per(before, (r) => of(r, defects)), after: per(after, (r) => of(r, defects)) }
      quality.findings.by_severity = { before: severities(before), after: severities(after) }
      const kindOf = (k) => (r) => (kindsOf(r) ? kindsOf(r)[k]?.findings || 0 : null)
      quality.others = Object.fromEntries(otherKinds([...before, ...after]).map((k) => [k, { before: per(before, kindOf(k)), after: per(after, kindOf(k)) }]))
      const limits = judge.quality || {}
      const worse = (q) => quality[q].before !== null && quality[q].after !== null && round(quality[q].after - quality[q].before) > (limits[q] ?? 0)
      const regressions = judged ? [...Object.keys(MEASURES).filter((m) => b[m] > 0 && a[m] / b[m] > cfg.health.threshold), ...Object.keys(QUALITY).filter(worse)] : []
      const expected = new Map()
      for (const p of theirs) {
        for (const e of p.expectations || []) {
          if (e.size !== size || !Object.hasOwn(MEASURES, e.measure)) continue
          const y = expected.get(e.measure) || { measure: e.measure, expected: 0, proposals: [] }
          y.expected = round(y.expected + e.change, 2)
          y.proposals.push(p.id)
          expected.set(e.measure, y)
        }
      }
      sizes[key] = {
        size,
        risk: key.split(' ')[1] || null,
        after: a,
        before: b,
        quality,
        verdict: !judged ? 'too early' : regressions.length ? 'regressed' : 'held',
        regressions,
        expectations: [...expected.values()].map((y) => ({ ...y, measured: judged && a[y.measure] !== null && b[y.measure] !== null ? round(a[y.measure] - b[y.measure], 2) : null })),
      }
    }
    out.push({
      commit: c.sha,
      at: c.at,
      stories,
      files: [...x.files].sort(),
      proposals: theirs.map((p) => p.id),
      sizes,
      recent: Object.keys(sizes).length > 0 && Object.values(sizes).some((y) => y.verdict === 'too early' || !recentFrom || y.after.stories.some((e) => (builds.find((r) => r.story === e)?.at || '') >= recentFrom)),
    })
  }
  // Changes that landed close together share builds: each names the others whose window (the builds of a size judged on
  // it) holds a build of its own, so its verdict is read as shared by that set.
  const windows = out.map((c) => new Set(Object.values(c.sizes).flatMap((y) => y.after.stories)))
  out.forEach((c, i) => {
    c.shared = out.filter((d, k) => k !== i && [...windows[k]].some((e) => windows[i].has(e))).map((d) => d.commit)
  })
  return out
}

// Each recent loop change as text: per size, its builds against those before it, each regression with both sides, the
// set it shares its window with, and each expectation against what was measured.
const othersText = (x) => {
  const kinds = Object.entries(x.quality.others || {})
  return kinds.length ? `; other reviewers' findings, apart: ${kinds.map(([k, v]) => `${k} ${v.before ?? 'unknown'} a build before, ${v.after ?? 'unknown'} after`).join('; ')}` : ''
}
const readsText = (x) => `; reads after reads ${x.before.reads_after_reads ?? 'unknown'} a build before, ${x.after.reads_after_reads ?? 'unknown'} after`
const changesText = (changes, shown, least) => {
  const lines = []
  const nameOf = (c) => `loop change ${c.commit.slice(0, 12)} (${c.stories.join(', ') || 'no story'}${c.proposals.length ? `; ${c.proposals.join(', ')}` : ''})`
  for (const c of changes.filter((x) => shown.includes(x.commit))) {
    const name = nameOf(c)
    const set = changes.filter((d) => d.commit === c.commit || c.shared.includes(d.commit))
    if (c.shared.length) lines.push(`${name} shares its window of builds with ${set.filter((d) => d !== c).map(nameOf).join(', ')}: its verdict is read as shared by the set`)
    for (const [size, x] of Object.entries(c.sizes)) {
      const head = `${name}: ${size} ${x.after.builds} build${x.after.builds === 1 ? '' : 's'} on it, ${x.before.builds} before`
      // The reading before the first write, shown even too early: it tells the builder's reading apart from the stories.
      if (x.before.reading || x.after.reading) lines.push(`${name}: ${size} reading before the first write, the median of the builds that recorded it: before, ${readingText(x.before.reading)}; after, ${readingText(x.after.reading)}`)
      if (x.verdict === 'too early') {
        lines.push(`${head}: too early, each side needs ${least} (on it: ${x.after.stories.join(', ')}; before: ${x.before.stories.join(', ') || 'none'})`)
        continue
      }
      const both = (m) =>
        Object.hasOwn(QUALITY, m)
          ? `${QUALITY[m].name} ${x.quality[m].before ?? 'unknown'} a build before, ${x.quality[m].after ?? 'unknown'} after`
          : `${m} ${m === 'dollars' ? money(x.before[m]) : `${x.before[m]} min`} before, ${m === 'dollars' ? money(x.after[m]) : `${x.after[m]} min`} after`
      const at = c.shared.length ? `: it points at the set ${set.flatMap((d) => d.stories).join(', ')}` : ''
      lines.push(
        x.regressions.length
          ? `${head}: regression in ${x.regressions.map(both).join('; ')}${at}; David decides any revert, the loop reverts nothing${readsText(x)}`
          : `${head}: held (${[...Object.keys(MEASURES), ...Object.keys(QUALITY)].map(both).join('; ')})${readsText(x)}${othersText(x)}`,
      )
      for (const e of x.expectations) lines.push(`  ${size} ${e.measure}: expected ${signed(e.measure, e.expected)} (${e.proposals.join(', ')}), measured ${signed(e.measure, e.measured)}`)
    }
  }
  return lines
}

// The misses that repeat, from each report's forecast, named once one repeats in the config's number of builds. The
// risk triggers the briefs predicted, in the reports that predicted some (those from before stories declared their
// calls; none since D-010): a trigger a brief predicted that its diff did not raise (over), or one its diff raised
// unpredicted (under). And since they declare them (D-007),
// each declared risk and size the general reviewer's re-rating from the code set lower (over) or higher (under).
// Naming them changes nothing in the loop: whatever they point at is a proposal.
const missesOf = (cfg, builds) => {
  const repeat = cfg.retro.misses?.repeat || 2
  const risk = new Map()
  const note = (name, way, story) => {
    const m = risk.get(name) || { name, over: [], under: [] }
    m[way].push(story)
    risk.set(name, m)
  }
  const declared = new Map()
  const moved = (call, value, way, story) => {
    const key = `${call}\0${value}`
    const m = declared.get(key) || { call, declared: value, over: [], under: [] }
    m[way].push(story)
    declared.set(key, m)
  }
  const rank = (size) => (SIZES.includes(size) ? SIZES.indexOf(size) : SIZES.length)
  for (const r of builds) {
    const s = r.forecast?.size
    if (s?.declared && s.rerated?.size && s.rerated.size !== s.declared) {
      moved('size', s.declared, rank(s.declared) > rank(s.rerated.size) ? 'over' : 'under', r.story)
    }
    const f = r.forecast?.risk
    // A declared call names no trigger: it is set against its re-rating, never read as triggers.
    if (f?.predicted && 'declared' in f.predicted) {
      const by = f.predicted.declared && f.rerated?.level ? LEVELS.indexOf(f.predicted.declared) - LEVELS.indexOf(f.rerated.level) : 0
      if (by) moved('risk', f.predicted.declared, by > 0 ? 'over' : 'under', r.story)
      continue
    }
    if (!f?.predicted || !f?.actual || !Array.isArray(f.predicted.triggers)) continue
    const predicted = new Set((f.predicted.triggers || []).map((t) => t.trigger))
    const actual = new Set((f.actual.triggers || []).map((t) => t.trigger))
    for (const t of predicted) if (!actual.has(t)) note(t, 'over', r.story)
    for (const t of actual) if (!predicted.has(t)) note(t, 'under', r.story)
  }
  const repeats = (m) => m.over.length >= repeat || m.under.length >= repeat
  return { repeat, risk: [...risk.values()].filter(repeats), declared: [...declared.values()].filter(repeats) }
}
const missesText = (m) => {
  const lines = []
  for (const x of m.risk) {
    for (const way of ['over', 'under']) {
      if (x[way].length >= m.repeat) lines.push(`miss: the risk trigger "${x.name}" was predicted ${way} its diff in ${x[way].length} builds (${x[way].join(', ')})`)
    }
  }
  for (const x of m.declared || []) {
    for (const way of ['over', 'under']) {
      if (x[way].length >= m.repeat) {
        lines.push(`miss: the declared ${x.call} ${x.declared} was re-rated ${way === 'over' ? 'lower' : 'higher'} from the code in ${x[way].length} builds (${x[way].join(', ')})`)
      }
    }
  }
  return lines.length ? lines : ['misses: none that repeat']
}

export const tallyOf = (root, cfg) => {
  // The builds: landed stories alone, never a stopped run or a change to the specs alone; health, the baselines, the
  // trial, the judge and the models' verdict count those that ran on the configured model (all, last), and where the
  // work went counts every landed build (lastLanded).
  const { landed: every, all, apart } = builds(root, cfg)
  const last = all.slice(-(cfg.health.last || 20))
  const lastLanded = every.slice(-(cfg.health.last || 20))
  // Health by size against the baseline.
  const health = {}
  for (const r of last) {
    const size = sizeOf(r)
    if (!size) continue
    ;(health[size] = health[size] || []).push(r)
  }
  const crossed = []
  for (const [size, rs] of Object.entries(health)) {
    const dollars = median(rs.map((r) => r.usage?.dollars))
    const minutes = median(rs.map((r) => r.usage?.minutes))
    const baseline = baselineOf(cfg, size, all)
    const ratio = baseline ? { dollars: dollars / baseline.dollars, minutes: minutes / baseline.minutes } : null
    health[size] = { runs: rs.length, dollars, minutes, baseline, ratio }
    if (ratio) {
      for (const measure of ['dollars', 'minutes']) {
        if (ratio[measure] > cfg.health.threshold) {
          crossed.push({ size, measure, value: health[size][measure], baseline: baseline[measure], threshold: cfg.health.threshold })
        }
      }
    }
  }
  const parts = Object.entries(health)
    .sort()
    .map(([size, h]) => {
      const which = h.baseline?.provisional ? 'provisional baseline' : 'baseline'
      const d = h.dollars === null ? 'no dollars' : `${money(h.dollars)}${h.ratio ? ` (${which} ${money(h.baseline.dollars)}, ${pct(h.ratio.dollars)})` : ''}`
      const m = h.minutes === null ? 'no minutes' : `${round(h.minutes, 1)} min${h.ratio ? ` (${which} ${h.baseline.minutes}, ${pct(h.ratio.minutes)})` : ''}`
      return `${size} ${h.runs} run${h.runs === 1 ? '' : 's'} ${d}, ${m}`
    })
  const line = `loop health over the last ${last.length} runs: ${parts.join('; ') || 'no runs'}; crossed: ${crossed.map((c) => `${c.size} ${c.measure}`).join(', ') || 'none'}`
  // Each baseline as the config records it: a decision taken at a date, from the builds the tally then counted (AC56).
  const baselines = Object.keys(cfg.health.baseline)
    .sort()
    .map((size) => ({ size, ...baselineOf(cfg, size, all) }))
    .map((b) => {
      const where = b.at ? `, recorded ${b.at} by the tally at ${String(b.commit || 'an unnamed commit').slice(0, 12)}, from ${(b.builds || []).join(', ') || 'no builds'}` : b.from ? `, from ${b.from}` : ''
      return { ...b, text: `baseline ${b.size}: ${money(b.dollars)} and ${b.minutes} min${b.provisional ? ', provisional' : ''}${where}` }
    })
  // CI and the full check beside each landed build, and CI's health (AC73).
  const ciBuilds = every.map(ciBuildOf)
  const ci = { builds: ciBuilds.slice(-(cfg.health.last || 20)), ...ciHealthOf(cfg, ciBuilds) }
  // The landed builds counted as their reports were written: their transcripts gone, or their start not found (AC50).
  const asWritten = every.filter((r) => r.as_written)

  // Where each role's work went, by dollars and by kind of token, and how much of it read facts a script could give:
  // every read, the shell's included where the run's transcripts are still there.
  const roles = new Map()
  const shell = new Map()
  const cache = []
  for (const r of lastLanded) {
    const seen = transcriptsOf(r)
    const lifetime = cacheOf(cfg, r, seen.builder)
    if (lifetime) cache.push({ story: r.story, ...lifetime, over: lifetime.longest_wait_seconds > cfg.cache.wait })
    for (const [role, v] of Object.entries(r.usage?.roles || {})) {
      const x = roles.get(role) || {
        role,
        dollars: 0,
        tokens: 0,
        turns: 0,
        tools: {},
        builds: 0,
        reads: { calls: 0, shell: 0, from_transcripts: 0 },
        together: { builds: 0, reads: 0, after_read: 0 },
        removed: { builds: 0, requests: 0, of: 0, cache_read: 0, output: 0, facts: 0, read_dollars: 0, output_dollars: 0, facts_dollars: 0, dollars: 0 },
        by_kind: Object.fromEntries(KINDS.map((k) => [k, 0])),
      }
      x.dollars += v.dollars || 0
      x.tokens += Object.values(v.tokens || {}).reduce((a, b) => a + b, 0)
      x.turns += v.requests || 0
      for (const [k, n] of Object.entries(v.tools || {})) x.tools[k] = (x.tools[k] || 0) + n
      x.builds += 1
      const kinds = byKindOf(cfg, v)
      if (kinds) for (const k of KINDS) x.by_kind[k] += kinds[k]
      const calls = seen[role]?.calls
      const together = togetherOf(seen[role])
      if (together) {
        x.together.builds += 1
        x.together.reads += together.reads
        x.together.after_read += together.after_read
      }
      const removed = removedOf(cfg, v.model, seen[role])
      if (removed) {
        x.removed.builds += 1
        for (const k of Object.keys(x.removed).filter((k) => k !== 'builds')) x.removed[k] += removed[k]
      }
      if (calls) {
        const shellReads0 = calls.filter((c) => c.command !== null && shellReads(shellKind(c.command), c.command)).length
        x.reads.shell += shellReads0
        x.reads.calls += shellReads0 + calls.filter((c) => FACT_TOOLS.has(c.name)).length
        x.reads.from_transcripts += 1
      } else {
        x.reads.calls += Object.entries(v.tools || {}).filter(([k]) => FACT_TOOLS.has(k)).reduce((a, [, n]) => a + n, 0)
      }
      if (role === 'builder' && calls) {
        const p = priceOf(cfg.prices, v.model)
        for (const c of calls.filter((c) => c.command !== null)) {
          const kind = shellKind(c.command)
          const k = shell.get(kind) || { kind, calls: 0, read: shellReads(kind, c.command), output_tokens: 0, carried_tokens: 0, carried_dollars: 0 }
          k.calls += 1
          k.output_tokens += c.tokens
          k.carried_tokens += c.carried
          k.carried_dollars += p ? (c.carried * p.cache_read) / 1e6 : 0
          shell.set(kind, k)
        }
      }
      roles.set(role, x)
    }
  }
  const ranked = [...roles.values()]
    .map((x) => {
      const calls = Object.values(x.tools).reduce((a, b) => a + b, 0)
      const share = calls ? Math.min(1, x.reads.calls / calls) : 0
      return {
        ...x,
        dollars: round(x.dollars),
        by_kind: Object.fromEntries(KINDS.map((k) => [k, round(x.by_kind[k], 4)])),
        calls,
        // Priced by the requests the move would remove, never by the share of calls times the role's dollars.
        scriptable: { calls: x.reads.calls, share: round(share, 3), dollars: round(x.removed.dollars, 4) },
      }
    })
    .sort((a, b) => b.dollars - a.dollars)
  const shellKinds = [...shell.values()]
    .map((k) => ({ ...k, carried_dollars: round(k.carried_dollars, 4) }))
    .sort((a, b) => b.carried_tokens - a.carried_tokens || b.calls - a.calls)
  const moves = ranked
    .filter((x) => x.removed.dollars > 0)
    .sort((a, b) => b.removed.dollars - a.removed.dollars)
    .slice(0, 3)
    .map((x) => {
      const m = x.removed
      return {
        role: x.role,
        what: `give the ${x.role} the facts it reads from a script (the brief's fact sheet, widened) instead of ${x.scriptable.calls} reads and searches`,
        dollars: round(m.dollars, 4),
        per_build: round(m.dollars / m.builds, 4),
        arithmetic:
          `${m.requests} of ${m.of} requests only read facts (${x.reads.calls} reads, ${x.reads.shell} through the shell); removing them saves ` +
          `their ${grouped(m.cache_read)} cache-read tokens (${money(m.read_dollars)}) and ${grouped(m.output)} output tokens (${money(m.output_dollars)}), ` +
          `less the cache write of the ${grouped(m.facts)} tokens of facts added (${money(m.facts_dollars)}): ${money(m.dollars)} over ${m.builds} ` +
          `build${m.builds === 1 ? '' : 's'}, about ${money(m.dollars / m.builds)} a build`,
      }
    })

  // The cache lifetime the builder needs, measured on every build for the retro to choose from (the first retro's P4):
  // over the last few builds, how many waited longer than a 5-minute cache lives, and what their cache writes cost
  // against the 5-minute rate.
  const recent = cache.slice(-cfg.cache.builds)
  const waits = {
    builds: cache,
    last: recent.length,
    wait: cfg.cache.wait,
    over: recent.filter((b) => b.over).length,
    longest: recent.length ? Math.max(...recent.map((b) => b.longest_wait_seconds)) : null,
    dollars: round(recent.reduce((n, b) => n + b.cache_writes.dollars, 0), 4),
    at_5m: round(recent.reduce((n, b) => n + b.cache_writes.at_5m, 0), 4),
  }

  // Each role's model and effort judged on the builds before and after their last change, by the failures it caused.
  // A role's effort is its report's, or for the builder the brief's its report carries; an effort a report does not
  // know changes nothing.
  const judge = cfg.retro.judge
  const models = []
  const effortOf = (r, role) => r.usage.roles[role].effort || (role === 'builder' ? r.models?.builder?.effort : null) || null
  const same = (x, y) => x.model === y.model && x.effort === y.effort
  for (const role of roles.keys()) {
    const seq = last
      .filter((r) => r.usage?.roles?.[role]?.model)
      .map((r) => ({ model: r.usage.roles[role].model, effort: effortOf(r, role), failures: r.usage.roles[role].failures || 0 }))
    // A build whose effort is not known ran at the effort last known before it (the first known, before any).
    let known = seq.find((x) => x.effort)?.effort || null
    for (const x of seq) known = x.effort = x.effort || known
    let at = -1
    for (let i = 1; i < seq.length; i++) if (!same(seq[i], seq[i - 1])) at = i
    if (at < 0) continue
    const before = seq.slice(0, at).filter((x) => same(x, seq[at - 1])).slice(-judge.before)
    const after = seq.slice(at).filter((x) => same(x, seq[at])).slice(0, judge.after)
    const b = mean(before.map((x) => x.failures))
    const a = mean(after.map((x) => x.failures))
    const verdict = after.length < judge.least ? 'too early' : a < b ? 'better' : a > b ? 'worse' : 'same'
    models.push({
      role,
      from: seq[at - 1].model,
      to: seq[at].model,
      effort: { from: seq[at - 1].effort, to: seq[at].effort },
      before: { builds: before.length, failures_per_build: round(b, 2) },
      after: { builds: after.length, failures_per_build: round(a, 2) },
      verdict,
    })
  }

  // The builder's effort trial, and a move to end it when its builds' findings rose.
  const trial = trialOf(cfg, all, every)
  if (trial && trial.verdict === 'rose') {
    moves.push({
      role: 'builder',
      what: `end the trial of ${trial.effort} builder effort on ${trial.sizes.join(' and ')} builds: their review findings rose`,
      arithmetic: `${trial.findings_per_build} findings a build over ${trial.builds} trial builds, against ${trial.earlier} for the earlier builds of their size`,
    })
  }

  // Each story's spec weight: its done check's length, its tests against its code, its estimate against what it
  // measures with today's rule (the report's stored number when its commits are not in this clone).
  const specs = lastLanded
    .filter((r) => !r.old)
    .map((r) => {
      const today = remeasure(root, cfg, r)
      const measured = today ? { code: today.code, tests: today.tests } : r.size?.code !== undefined ? { code: r.size.code, tests: r.size.tests } : null
      // A story that reshapes the tests alone has its test lines measured as its code: it has no ratio, not one of 0.
      const reshaped = Boolean(today ? today.tests_only : r.size?.tests_only)
      return {
        story: r.story,
        done_check_chars: r.spec?.done_check_chars ?? null,
        tests_per_code: measured?.code && !reshaped ? round(measured.tests / measured.code, 3) : null,
        estimate: r.spec?.estimate_lines || null,
        measured,
        stored: r.size?.code !== undefined ? { code: r.size.code, tests: r.size.tests } : null,
        remeasured: Boolean(today),
        gaps: (r.spec?.gaps || []).length,
      }
    })

  // Every proposal with its state, so the next retro never proposes again what David dropped or took.
  const list = listOf(root, cfg).proposals
  const defects = defectsOf(root, cfg)
  // A proposal accepted before D-012 named its story by its E id (mapping.mjs); the list itself stays as written.
  const changes = loopChanges(root, cfg, all, list.map(proposalRecord), defects)
  const misses = missesOf(cfg, every)
  const states = { open: 0, accepted: 0, dropped: 0 }
  for (const p of list) states[p.state] = (states[p.state] || 0) + 1

  // When the retro is due: every few landed stories since the last retro, or a threshold newly crossed.
  const retros = readLines(path.join(sharedDir(root), 'retros.jsonl'))
  const lastRetro = retros[retros.length - 1] || { landed: 0, crossed: [] }
  const landed = every.length
  const since = landed - (lastRetro.landed || 0)
  const keys = crossed.map((c) => `${c.size} ${c.measure}`)
  const fresh = keys.filter((k) => !(lastRetro.crossed || []).includes(k))
  const due = since >= cfg.retro.every || fresh.length > 0
  const retro = {
    due,
    why: fresh.length ? `crossed: ${fresh.join(', ')}` : `${since} landed since the last retro, one every ${cfg.retro.every}`,
    landed_since: since,
    every: cfg.retro.every,
    proposals: cfg.proposals,
  }
  return {
    runs: last.length,
    landed,
    health,
    crossed,
    line,
    baselines,
    ci,
    as_written: asWritten.filter((r) => r.as_written === 'its transcripts gone').map((r) => r.story),
    start_not_found: asWritten.filter((r) => r.as_written === 'its start not found').map((r) => r.story),
    apart: apart.map((r) => ({ story: r.story, at: r.at, split: ranOf(cfg, r).split, from: ranOf(cfg, r).from })),
    roles: ranked,
    // Each recent build's read requests by role, and those right after another (AC90).
    reads_together: lastLanded.map((r) => ({ story: r.story, roles: buildTogether(r) })).filter((b) => b.roles),
    shell: shellKinds,
    moves,
    cache: waits,
    models,
    trial,
    specs,
    misses,
    proposals: list,
    states,
    changes,
    shown: changes.filter((c) => c.recent).map((c) => c.commit),
    defects,
    retro,
  }
}

export const tally = async () => {
  const root = top()
  const t = tallyOf(root, config())
  const text = [
    t.line,
    ...t.baselines.map((b) => b.text),
    t.ci.line,
    t.ci.baseline_text,
    ...t.ci.builds.filter((b) => b.recorded).slice(-5).map(ciBuildText),
    ...asWrittenText(t),
    ...t.roles.map(
      (r) =>
        `role ${r.role}: ${money(r.dollars)} (cache writes ${money(r.by_kind.cache_write)}, cache reads ${money(r.by_kind.cache_read)}, input ${money(r.by_kind.input)}, output ${money(r.by_kind.output)}), ` +
        `${r.turns} turns, ${r.calls} tool calls, ${Math.round(r.scriptable.share * 100)}% reading facts, ${r.reads.shell} through the shell (${money(r.scriptable.dollars)})` +
        (r.together.builds ? `, ${r.together.after_read} of ${r.together.reads} read requests right after another, over ${r.together.builds} build${r.together.builds === 1 ? '' : 's'}` : ''),
    ),
    ...t.shell.slice(0, 8).map((k) => `builder's shell ${k.kind}${k.read ? ' (reads)' : ''}: ${k.calls} calls, ${grouped(k.output_tokens)} tokens out, ${grouped(k.carried_tokens)} carried into later turns (${money(k.carried_dollars)})`),
    ...t.models.map((m) => {
      const at = (model, effort) => `${model}${effort ? ` at ${effort}` : ''}`
      return `model of ${m.role}: ${at(m.from, m.effort.from)} -> ${at(m.to, m.effort.to)}: ${m.verdict} (${m.before.builds} before, ${m.after.builds} after)`
    }),
    ...(t.apart.length ? [apartText(t.apart, config())] : []),
    ...(t.trial ? [`trial of ${t.trial.effort} effort on ${t.trial.sizes.join(' and ')}: ${t.trial.builds} of ${t.trial.of} builds, ${t.trial.findings_per_build ?? 'no'} findings a build against ${t.trial.earlier ?? 'none'} before: ${t.trial.verdict}`, ...(t.trial.briefed ? [offEffortText(t.trial)] : [])] : []),
    ...missesText(t.misses),
    ...t.moves.map((m) => `move: ${m.what}: ${m.arithmetic}`),
    ...changesText(t.changes, t.shown, config().retro.judge.least),
    ...(t.defects.length ? [`defects found in landed code: ${t.defects.slice(-10).map((d) => `${d.fixes} (fixed by ${d.commit.slice(0, 12)}${d.story ? ` in ${d.story}` : ''})`).join(', ')}`] : []),
    t.cache.last
      ? `cache lifetime over the last ${t.cache.last} build${t.cache.last === 1 ? '' : 's'}: ${t.cache.over} waited over ${t.cache.wait} s (longest ${t.cache.longest} s); builder cache writes ${money(t.cache.dollars)}, ${money(t.cache.at_5m)} at the 5-minute rate`
      : 'cache lifetime: no build measured yet',
    `proposals: ${t.states.open} open, ${t.states.accepted} accepted, ${t.states.dropped} dropped (${t.retro.proposals})`,
    `retro ${t.retro.due ? 'due' : 'not due'}: ${t.retro.why}`,
  ].join('\n')
  return { data: t, text }
}

// A build's CI and full check, as the tally sets them beside its dollars and minutes.
const ciBuildText = (b) =>
  `CI ${b.story}: run ${b.run} s${b.cold ? ' (cold cache)' : ''}${b.longest ? `, longest ${b.longest.name} ${b.longest.seconds} s` : ''}; jobs: ${b.jobs.map((j) => `${j.name} ${j.seconds} s`).join(', ') || 'none'}` +
  `; check phases: ${(b.phases || []).map((p) => `${p.name} ${p.seconds} s`).join(', ') || 'not recorded'}`

// The builds kept apart, each with its split, and the trial's briefed builds that ran off its effort.
const apartText = (apart, cfg) =>
  `kept apart, off the builder's configured model (${cfg.models.builder.model}): ${apart.map((a) => `${a.story} (${splitText(a.split)})`).join('; ')}`
const offEffortText = (trial) =>
  `effort trial: ${trial.off_effort.length} of ${trial.briefed} builds briefed into it ran off its effort${trial.off_effort.length ? ` (${trial.off_effort.map((x) => `${x.story}: ${splitText(x.split)}`).join('; ')})` : ''}`

// The builds counted as their reports were written, named (AC50).
const asWrittenText = (t) => [
  ...(t.as_written.length ? [`counted as written, their transcripts gone: ${t.as_written.join(', ')}`] : []),
  ...(t.start_not_found.length ? [`counted as written, their start not found: ${t.start_not_found.join(', ')}`] : []),
]

export const health = async () => {
  const root = top()
  const t = tallyOf(root, config())
  const text = [
    t.line,
    ...t.baselines.map((b) => b.text),
    t.ci.line,
    t.ci.baseline_text,
    ...(t.trial?.briefed ? [offEffortText(t.trial)] : []),
    ...(t.retro.due ? [`retro due (${t.retro.why}): run /pinax:retro; its proposals go into ${t.retro.proposals}`] : []),
  ].join('\n')
  const { builds: _, ...ci } = t.ci
  return { data: { line: t.line, baselines: t.baselines, crossed: t.crossed, ci, apart: t.apart, trial: t.trial, retro: t.retro }, text }
}

// What is wrong with a proposal's assessment: the files it would touch, its expectations in the tally's own units (a
// size, a measure, a change per build) and its advice, obvious or design with a one-line reason.
const assessmentOf = (cfg, p) => {
  const why = []
  if (!p || typeof p !== 'object') return ['not an object']
  if (!Array.isArray(p.files) || !p.files.length || !p.files.every((f) => typeof f === 'string' && f.trim())) why.push('no files it would touch')
  const sizes = Object.keys(cfg.health.baseline)
  const units = `a size (${sizes.join(', ')}), a measure (${Object.keys(MEASURES).join(' or ')}) and a change per build as a number`
  if (!Array.isArray(p.expectations) || !p.expectations.length) why.push(`no expectations (each ${units})`)
  else {
    for (const e of p.expectations) {
      if (!e || !sizes.includes(e.size) || !Object.hasOwn(MEASURES, e.measure) || !Number.isFinite(e.change)) why.push(`an expectation not in the tally's units (${units}): ${JSON.stringify(e)}`)
    }
  }
  const a = p.advice
  if (!a || !['obvious', 'design'].includes(a.route) || !String(a.why || '').trim()) why.push('no advice: obvious or design, with a one-line reason')
  return why
}

// The proposer's brief: the tally it reads, written beside it, the loop's files with the guarantees each enforces, and
// what each proposal must carry. The facts come first, from this script, so the proposer judges only what it cannot.
const proposerBrief = (root, cfg) => {
  const dir = path.join(root, cfg.records, 'retro')
  fs.mkdirSync(dir, { recursive: true })
  const tallyFile = path.join(dir, 'tally.json')
  writeJson(tallyFile, tallyOf(root, cfg))
  const facts = factsOf(cfg, files(root, cfg)).filter((f) => f.loop)
  const guarded = Object.keys(cfg.retro.guarantees || {}).map((g) => `- ${g}: ${facts.filter((f) => f.guarantees.includes(g)).map((f) => `\`${f.path}\``).join(', ') || 'no file of this checkout'}`)
  const sizes = Object.keys(cfg.health.baseline)
  const lines = [
    "# The retro's proposals",
    '',
    `You propose the build loop's next changes for David. Read the tally, \`${tallyFile}\`, the rules, \`${path.join(root, 'AGENTS.md')}\`, and the loop's README, \`${path.join(root, '.claude/skills/pinax/README.md')}\`.`,
    "The tally's `proposals` hold every past proposal with its state: never propose again one David dropped (its `reason` says why) or one he accepted.",
    "Its `changes` judge each landed loop change against the builds before it, its quality (findings by severity, CI runs red on the pushed head, defects found later) beside its cost and time, and its proposals' expectations; a change that shares its window of builds with others is judged as that set. Its `misses` name the declared sizes and risks the general reviewers keep re-rating lower or higher from the code, and, in builds from before stories declared them, the risk triggers the briefs kept predicting over or under their diffs. Weigh them before you expect anything again.",
    "A proposal that adds or splits agents prices the cache writes and re-reads it causes, from each role's dollars by kind of token.",
    'Propose at most five changes to the loop (a script that gives a role the facts it reads, a model, an effort, an epic rule, a check), each with the arithmetic from the tally that justifies it.',
    '',
    '## The guarantees, and the files that enforce them',
    '',
    "Every file of the loop is design: each proposal waits for David, whatever your advice. These files enforce the loop's guarantees; any other file of the loop enforces none:",
    '',
    ...guarded,
    '',
    `For any other path, \`node ${path.join(root, cfg.home, 'loop.mjs')} retro facts <path>...\` says whether it is in the loop and which guarantee it enforces.`,
    '',
    '## What each proposal carries',
    '',
    '- `files`: the paths it would change.',
    `- \`expectations\`: the effect it should have, in the tally's own units: each \`{"size": "M", "measure": "dollars", "change": -1.5}\`, its size one of ${sizes.join(', ')}, its measure ${Object.keys(MEASURES).join(' or ')} (the median per build), its change a number per build.`,
    '- `advice`: `{"route": "obvious" | "design", "why": "<one line>"}`: whether it can be built as stated or needs design first, and why, weighing the guarantees it touches; advice alone, since David decides every proposal.',
    '',
    'End with one fenced JSON block:',
    '',
    '```json',
    '{"proposals": [{"kind": "...", "title": "...", "why": "...", "arithmetic": "...", "files": ["..."], "expectations": [{"size": "M", "measure": "dollars", "change": -1.5}], "advice": {"route": "design", "why": "..."}}]}',
    '```',
  ]
  const file = path.join(dir, 'brief.md')
  fs.writeFileSync(file, `${lines.join('\n')}\n`)
  return {
    data: { path: file, tally: tallyFile, facts },
    text: `Start one agent with the Agent tool, as subagent_type pinax-reader on opus, its description "retro: proposals", its prompt only: Read ${file} and do what it says.`,
  }
}

const factsText = (facts) => facts.map((f) => `${f.path}: ${f.loop ? 'in the loop' : 'not in the loop'}; ${f.guarantees.length ? `enforces ${f.guarantees.join(', ')}` : 'enforces no guarantee'}`).join('\n')

const record = (root, cfg, rest) => {
  const [agentId, ...more] = rest
  if (!agentId) refuse('usage: retro record <agent id> [--session <id>]')
  const { opts } = options(more)
  const agent = agentOf(root, sessionId(opts.session), agentId)
  const { data } = finalJson(agent.transcript)
  if (!data || !Array.isArray(data.proposals)) return { status: 1, text: `the proposer ${agent.id} ended with no proposals block (a fenced JSON {"proposals": [...]})` }
  // Each proposal carries the files it would touch, its expectations and its advice, or none of the block is recorded.
  const wrong = data.proposals.flatMap((p, i) => assessmentOf(cfg, p).map((why) => `proposal ${i + 1} (${String(p?.title || 'untitled')}): ${why}`))
  if (wrong.length) return { status: 1, text: `the proposer ${agent.id} left proposals unassessed, so none is recorded:\n  ${wrong.join('\n  ')}` }
  const t = tallyOf(root, cfg)
  const at = now()
  const list = mergedList(root, cfg)
  let n = maxId(list.proposals)
  const added = data.proposals.map((p) => ({
    id: `P${++n}`,
    retro: at,
    kind: p.kind || 'proposal',
    title: String(p.title || ''),
    why: p.why || null,
    arithmetic: p.arithmetic || null,
    files: p.files.map(String),
    // The facts are the script's, found again for the files named, never what the proposer said of them.
    facts: factsOf(cfg, p.files),
    expectations: p.expectations.map((e) => ({ size: e.size, measure: e.measure, change: e.change })),
    advice: { route: p.advice.route, why: String(p.advice.why).trim() },
    state: 'open',
  }))
  list.proposals.push(...added)
  writeJson(proposalsFile(root, cfg), list)
  const dir = sharedDir(root)
  fs.mkdirSync(dir, { recursive: true })
  const entry = { at, landed: t.landed, crossed: t.crossed.map((c) => `${c.size} ${c.measure}`), proposals: added.map((p) => p.id), agent: agent.id }
  fs.appendFileSync(path.join(dir, 'retros.jsonl'), `${JSON.stringify(entry)}\n`)
  return {
    data: entry,
    text:
      `${added.length} proposals (${added.map((p) => p.id).join(', ')}) wait for David in ${cfg.proposals}, whatever their advice: ` +
      'nothing in the loop is built or lands without him; commit the list and send it through the spec path',
  }
}

const decide = (root, cfg, rest) => {
  const [id, ...more] = rest
  const { opts } = options(more)
  const usage = 'usage: retro decide <id> --accept <story> | --drop <reason>'
  if (!id || Boolean(opts.accept) === Boolean(opts.drop)) refuse(usage)
  const list = mergedList(root, cfg)
  const p = list.proposals.find((x) => x.id === id)
  if (!p) refuse(`no proposal ${id} in ${cfg.proposals}`)
  delete p.story
  delete p.epic
  delete p.reason
  if (opts.accept) Object.assign(p, { state: 'accepted', story: storyId(opts.accept) })
  else Object.assign(p, { state: 'dropped', reason: opts.drop })
  p.decided = now()
  writeJson(proposalsFile(root, cfg), list)
  return { data: p, text: `${id} ${p.state}${p.story ? `, into ${p.story}` : `: ${p.reason}`}: commit ${cfg.proposals} and send it through the spec path` }
}

export const retro = async (args) => {
  const [sub, ...rest] = args
  const root = top()
  const cfg = config()
  if (sub === 'brief') return proposerBrief(root, cfg)
  if (sub === 'facts') {
    if (!rest.length) refuse('usage: retro facts <path>...')
    const facts = factsOf(cfg, rest)
    return { data: { facts }, text: factsText(facts) }
  }
  if (sub === 'record') return record(root, cfg, rest)
  if (sub === 'decide') return decide(root, cfg, rest)
  return refuse('usage: retro brief | retro facts <path>... | retro record <agent id> [--session <id>] | retro decide <id> --accept <story> | --drop <reason>')
}
