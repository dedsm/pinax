// tally.mjs: the retro's tally, a script over every run's report in every worktree of the clone (AC16, AC25), the
// health line that follows each landed epic with no agent, and when the retro is due (AC26): every few landed epics,
// or on a threshold newly crossed. It reads each run's own transcripts too, found by the report's session under
// Claude Code's projects folder, for what a report does not keep: every read a role made, the shell's included, and
// each shell command's kind and the tokens its output carries into later turns (AC32, AC37). The retro's one proposing
// agent reads the tally; its proposals, read from its own transcript, go into the project's list (the config's
// proposals, a spec the spec path takes), each with an id and a state, and David's decision on each is recorded there
// (AC31). When the retro was last done is kept in the clone's shared git directory, where every worktree finds it.
import fs from 'node:fs'
import path from 'node:path'
import {
  agentOf,
  byTime,
  cacheLifetime,
  config,
  finalJson,
  git,
  landedEpic,
  measure,
  now,
  options,
  priceOf,
  readJson,
  readLines,
  refuse,
  sessionId,
  sharedDir,
  top,
  writeJson,
} from './lib.mjs'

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

// Every report in every worktree of the clone, oldest first: each epic's report.json, and the workflow loop's
// result.json from before (feat-<epic>-<date>/), read for what both give; then each report kept in the shared git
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
  found.push(...copies.map((n) => ({ tree: kept, name: n.replace(/(--.*)?\.json$/, ''), file: path.join(kept, n), copy: true })))
  const runs = new Set()
  for (const { tree, name, file, copy } of found) {
    if (!file || seen.has(fs.realpathSync(file))) continue
    seen.add(fs.realpathSync(file))
    const r = readJson(file)
    if (!r || typeof r !== 'object') continue
    const key = `${typeof r.epic === 'object' && r.epic ? r.epic.id : r.epic || name}\0${r.session || ''}\0${r.at || ''}`
    if (copy && runs.has(key)) continue
    runs.add(key)
    const old = path.basename(file) === 'result.json'
    const dated = name.match(/(\d{8})-(\d{6})$/)
    out.push({
      ...r,
      epic: typeof r.epic === 'object' && r.epic ? r.epic.id : r.epic || name,
      at: r.at || (dated ? `${dated[1].slice(0, 4)}-${dated[1].slice(4, 6)}-${dated[1].slice(6)}T${dated[2].slice(0, 2)}:${dated[2].slice(2, 4)}:${dated[2].slice(4)}Z` : null),
      status: old && r.status === 'done' ? 'landed' : r.status,
      size: typeof r.size === 'object' && r.size ? r.size : { declared: r.size || null },
      where: tree,
      old,
    })
  }
  return out.sort(byTime)
}

const sizeOf = (r) => r.size?.declared || r.size?.size || null

// A shell command's kind: its program, past any `cd …`, variables and wrappers, with its subcommand for git and the
// launchers, and the script (and the loop's step) for node and python. rtk wraps a command, but `rtk read <file>` is
// rtk's own file reader: its kind is `rtk read`, a read (S16's AC10), never the shell's `read`.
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
const shellReads = (kind, command) => SHELL_READS.has(kind) && !(kind === 'sed' && /\s-i/.test(String(command)))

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
    if (line.type === 'assistant' && m.usage && m.model !== '<synthetic>') {
      const key = m.id || line.requestId || line.uuid
      if (!order.has(key)) {
        order.set(key, order.size)
        requests.push({ at: t, model: m.model, usage: m.usage })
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

// Each role's tool calls and requests in a report, read from the run's own transcripts, a call's `at` the index of its
// request in the role's list: none for a role whose transcripts are gone.
const transcriptsOf = (r) => {
  const file = sessionFile(r.session)
  const byRole = {}
  if (!file) return byRole
  for (const a of r.usage?.agents || []) {
    const own = a.role === 'builder' ? file : path.join(path.dirname(file), r.session, 'subagents', `agent-${a.id}.jsonl`)
    if (!fs.existsSync(own)) continue
    const { calls, requests } = a.role === 'builder' ? callsOf(own, a.start, a.end) : callsOf(own, null, null)
    const x = (byRole[a.role] = byRole[a.role] || { calls: [], requests: [] })
    x.calls.push(...calls.map((c) => ({ ...c, at: c.at + x.requests.length })))
    x.requests.push(...requests)
  }
  return byRole
}

const readsFacts = (c) => FACT_TOOLS.has(c.name) || (c.command !== null && shellReads(shellKind(c.command), c.command))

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

// An epic's size measured again with the config's rule today, from its branch as its report left it: from where the
// branch left the base (the merge that brought its head in, or its first commit's parent while it is not merged) to
// its head. Null when its head is not in this clone.
const remeasure = (root, cfg, r) => {
  const tip = r.head && git(['rev-parse', '--verify', '-q', `${r.head}^{commit}`], { cwd: root, allow: true })
  if (!tip) return null
  const merges = (git(['rev-list', '--ancestry-path', '--first-parent', `${tip}..${cfg.base}`], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
  let from = merges.length ? git(['merge-base', tip, `${merges[merges.length - 1]}^1`], { cwd: root, allow: true }) : null
  if (!from) {
    const id = String(r.epic).replace(/[.[\]()*+?^$\\|{}]/g, '\\$&')
    const shas = (git(['log', '--format=%H', '-E', `--grep=^Epic:[[:space:]]*${id}[[:space:]]*$`, tip], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
    from = shas.length ? git(['rev-parse', '--verify', '-q', `${shas[shas.length - 1]}^`], { cwd: root, allow: true }) : null
  }
  if (!from || from === tip) return null
  return measure(root, cfg, from, sizeOf(r), { testsOnly: Boolean(r.size?.tests_only), to: tip })
}

// A size's baseline: the config's, but a provisional one is set from the size's first runs once it has enough.
const baselineOf = (cfg, size, all) => {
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
    from: `its first ${settle} runs: ${first.map((r) => r.epic).join(', ')}`,
  }
}

// The builder's effort trial: its builds against the earlier builds of their size, by review findings.
const trialOf = (cfg, all) => {
  const trial = cfg.models.builder.trial
  if (!trial) return null
  const findings = (r) => r.review?.findings ?? 0
  const inTrial = all.filter((r) => r.models?.builder?.trial)
  const firstAt = inTrial.length ? inTrial[0] : null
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
    findings_per_build: actual === null ? null : round(actual),
    earlier: expected === null ? null : round(expected),
    by_size: bySize,
    verdict,
  }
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
  "The retro's proposals, each with its id and its state: open, accepted (naming its epic) or dropped (with David's reason). " +
  '`loop.mjs retro record` adds them, `loop.mjs retro decide` records each decision, and the next retro reads them all.'

export const tallyOf = (root, cfg) => {
  // The builds: landed epics alone, never a stopped run or a change to the specs alone.
  const all = reports(root, cfg).filter(landedEpic)
  const last = all.slice(-(cfg.health.last || 20))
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

  // Where each role's work went, by dollars and by kind of token, and how much of it read facts a script could give:
  // every read, the shell's included where the run's transcripts are still there.
  const roles = new Map()
  const shell = new Map()
  const cache = []
  for (const r of last) {
    const seen = transcriptsOf(r)
    const lifetime = cacheOf(cfg, r, seen.builder)
    if (lifetime) cache.push({ epic: r.epic, ...lifetime, over: lifetime.longest_wait_seconds > cfg.cache.wait })
    for (const [role, v] of Object.entries(r.usage?.roles || {})) {
      const x = roles.get(role) || {
        role,
        dollars: 0,
        tokens: 0,
        turns: 0,
        tools: {},
        builds: 0,
        reads: { calls: 0, shell: 0, from_transcripts: 0 },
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
  const trial = trialOf(cfg, all)
  if (trial && trial.verdict === 'rose') {
    moves.push({
      role: 'builder',
      what: `end the trial of ${trial.effort} builder effort on ${trial.sizes.join(' and ')} builds: their review findings rose`,
      arithmetic: `${trial.findings_per_build} findings a build over ${trial.builds} trial builds, against ${trial.earlier} for the earlier builds of their size`,
    })
  }

  // Each epic's spec weight: its done check's length, its tests against its code, its estimate against what it
  // measures with today's rule (the report's stored number when its commits are not in this clone).
  const specs = last
    .filter((r) => !r.old)
    .map((r) => {
      const today = remeasure(root, cfg, r)
      const measured = today ? { code: today.code, tests: today.tests } : r.size?.code !== undefined ? { code: r.size.code, tests: r.size.tests } : null
      // An epic that reshapes the tests alone has its test lines measured as its code: it has no ratio, not one of 0.
      const reshaped = Boolean(today ? today.tests_only : r.size?.tests_only)
      return {
        epic: r.epic,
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
  const states = { open: 0, accepted: 0, dropped: 0 }
  for (const p of list) states[p.state] = (states[p.state] || 0) + 1

  // When the retro is due: every few landed epics since the last retro, or a threshold newly crossed.
  const retros = readLines(path.join(sharedDir(root), 'retros.jsonl'))
  const lastRetro = retros[retros.length - 1] || { landed: 0, crossed: [] }
  const landed = all.length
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
  return { runs: last.length, landed, health, crossed, line, roles: ranked, shell: shellKinds, moves, cache: waits, models, trial, specs, proposals: list, states, retro }
}

export const tally = async () => {
  const root = top()
  const t = tallyOf(root, config())
  const text = [
    t.line,
    ...t.roles.map(
      (r) =>
        `role ${r.role}: ${money(r.dollars)} (cache writes ${money(r.by_kind.cache_write)}, cache reads ${money(r.by_kind.cache_read)}, input ${money(r.by_kind.input)}, output ${money(r.by_kind.output)}), ` +
        `${r.turns} turns, ${r.calls} tool calls, ${Math.round(r.scriptable.share * 100)}% reading facts, ${r.reads.shell} through the shell (${money(r.scriptable.dollars)})`,
    ),
    ...t.shell.slice(0, 8).map((k) => `builder's shell ${k.kind}${k.read ? ' (reads)' : ''}: ${k.calls} calls, ${grouped(k.output_tokens)} tokens out, ${grouped(k.carried_tokens)} carried into later turns (${money(k.carried_dollars)})`),
    ...t.models.map((m) => {
      const at = (model, effort) => `${model}${effort ? ` at ${effort}` : ''}`
      return `model of ${m.role}: ${at(m.from, m.effort.from)} -> ${at(m.to, m.effort.to)}: ${m.verdict} (${m.before.builds} before, ${m.after.builds} after)`
    }),
    ...(t.trial ? [`trial of ${t.trial.effort} effort on ${t.trial.sizes.join(' and ')}: ${t.trial.builds} of ${t.trial.of} builds, ${t.trial.findings_per_build ?? 'no'} findings a build against ${t.trial.earlier ?? 'none'} before: ${t.trial.verdict}`] : []),
    ...t.moves.map((m) => `move: ${m.what}: ${m.arithmetic}`),
    t.cache.last
      ? `cache lifetime over the last ${t.cache.last} build${t.cache.last === 1 ? '' : 's'}: ${t.cache.over} waited over ${t.cache.wait} s (longest ${t.cache.longest} s); builder cache writes ${money(t.cache.dollars)}, ${money(t.cache.at_5m)} at the 5-minute rate`
      : 'cache lifetime: no build measured yet',
    `proposals: ${t.states.open} open, ${t.states.accepted} accepted, ${t.states.dropped} dropped (${t.retro.proposals})`,
    `retro ${t.retro.due ? 'due' : 'not due'}: ${t.retro.why}`,
  ].join('\n')
  return { data: t, text }
}

export const health = async () => {
  const root = top()
  const t = tallyOf(root, config())
  const text = `${t.line}${t.retro.due ? `\nretro due (${t.retro.why}): run /pinax:retro; its proposals go into ${t.retro.proposals}` : ''}`
  return { data: { line: t.line, crossed: t.crossed, retro: t.retro }, text }
}

const record = (root, cfg, rest) => {
  const [agentId, ...more] = rest
  if (!agentId) refuse('usage: retro record <agent id> [--session <id>]')
  const { opts } = options(more)
  const agent = agentOf(root, sessionId(opts.session), agentId)
  const { data } = finalJson(agent.transcript)
  if (!data || !Array.isArray(data.proposals)) return { status: 1, text: `the proposer ${agent.id} ended with no proposals block (a fenced JSON {"proposals": [...]})` }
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
    text: `${added.length} proposals (${added.map((p) => p.id).join(', ')}) wait for David in ${cfg.proposals}: commit it and send it through the spec path`,
  }
}

const decide = (root, cfg, rest) => {
  const [id, ...more] = rest
  const { opts } = options(more)
  const usage = 'usage: retro decide <id> --accept <epic> | --drop <reason>'
  if (!id || Boolean(opts.accept) === Boolean(opts.drop)) refuse(usage)
  const list = mergedList(root, cfg)
  const p = list.proposals.find((x) => x.id === id)
  if (!p) refuse(`no proposal ${id} in ${cfg.proposals}`)
  delete p.epic
  delete p.reason
  if (opts.accept) Object.assign(p, { state: 'accepted', epic: opts.accept })
  else Object.assign(p, { state: 'dropped', reason: opts.drop })
  p.decided = now()
  writeJson(proposalsFile(root, cfg), list)
  return { data: p, text: `${id} ${p.state}${p.epic ? `, into ${p.epic}` : `: ${p.reason}`}: commit ${cfg.proposals} and send it through the spec path` }
}

export const retro = async (args) => {
  const [sub, ...rest] = args
  const root = top()
  const cfg = config()
  if (sub === 'record') return record(root, cfg, rest)
  if (sub === 'decide') return decide(root, cfg, rest)
  return refuse('usage: retro record <agent id> [--session <id>] | retro decide <id> --accept <epic> | --drop <reason>')
}
