// tally.mjs: the retro's tally, a script over every run's report, this clone's and every other's (records.mjs, D-037;
// AC16, AC25), the health line that follows each landed story with no agent, and when the retro is due (AC26): every ten
// landed builds, or on a threshold newly crossed. It reads each run's own transcripts too, found by the report's session
// under Claude Code's projects folder, for what a report does not keep: every read a role made, the shell's included, and
// each shell command's kind and the tokens its output carries into later turns (AC32, AC37). The retro's one proposing
// agent reads the tally; its proposals, read from its own transcript, go into the project's list (the config's
// proposals, a spec the spec path takes), each with an id and a state, and David's decision on each is recorded there
// (AC31). When the retro was last done is the latest retro held on any machine.
// Before the proposer proposes, a script gives it the loop's facts: each file of the loop with the guarantees it
// enforces (retro brief, retro facts); each proposal it records carries those facts, its expectations in the tally's
// own units and its advice, and waits for David whatever its advice. The tally judges each landed loop change once
// five builds of a size ran on it, against that size's builds before it, on cost, time and quality (findings by
// severity, CI runs red on the pushed head, defects found later in landed code), and its proposals' expectations; it
// names the changes that share a window of builds as a set, and the declared sizes and risks the re-ratings keep
// setting lower or higher. Nothing here changes anything: a loop change that makes things worse is fixed forward, David deciding (EP16's AC20 to AC22, Proofhouse's M0.01u,
// M0.01zt and M0.01zu).
import fs from 'node:fs'
import path from 'node:path'
import { longFilesAnswered, longFilesBrief, longFilesOf, longFilesSchema, longFilesText } from './long-files.mjs'
import { notPutRight, nowAndThenOver } from './now-and-then.mjs'
import { briefsOf, buildMinutesOf, cleanRecord, keepRetro, landedAt, powerStateOf, readRecords, retrosOf, runsOf, shareRecords, shareText, whoOf } from './records.mjs'
import { add, zero } from './span.mjs'
import {
  CLASS_WORDS,
  KINDS,
  SEVERITIES,
  TEXT,
  readerEffort,
  readerRuns,
  LEVELS,
  SIZES,
  agentOf,
  allAt,
  builderEffort,
  baselineToday,
  byTime,
  config,
  declarationTable,
  finalJson,
  git,
  kindsAt,
  landedStory,
  matches,
  measure,
  now,
  offOf,
  oldShape,
  options,
  priceOf,
  readJson,
  readLines,
  refuse,
  reportToday,
  requestOfLine,
  runKind,
  sameModel,
  trialEffort,
  sessionId,
  splitText,
  tableOf,
  top,
  transcriptOf,
  writeJson,
  writtenToday,
} from './lib.mjs'


const round = (n, places = 2) => Math.round(n * 10 ** places) / 10 ** places
const median = (xs) => {
  const s = xs.filter(Number.isFinite).sort((a, b) => a - b)
  if (!s.length) return null
  const m = Math.floor(s.length / 2)
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2
}
const mean = (xs) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : null)
// The median of what is known, rounded; null when nothing is.
const middle = (xs, places = 2) => {
  const m = median(xs)
  return m === null ? null : round(m, places)
}
const money = (n) => (n === null || n === undefined ? 'no dollars' : `$${Number(n).toFixed(2)}`)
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
// A tool's output in tokens, at about four characters a token: a transcript keeps the text, not its count.
const CHARS_PER_TOKEN = 4

// Every run any machine reported, oldest first, each once (records.mjs's runsOf: this clone's worktrees and shared git
// directory, then the records' branch as last fetched). Each is read as it is written (EP16's AC109): one in a shape from
// before D-012, the span (P32) or the kind is never mapped or read again, but named in `passedOver`, with why, and passed
// over.
export const reports = (root, cfg, passedOver = []) =>
  runsOf(root, cfg, { passedOver })
    .flatMap(({ record, where, file }) => {
      // Read at today's prices (ST96), whatever table priced it.
      const today = reportToday(cfg.prices, record)
      if (today) return [{ ...today, where }]
      passedOver.push({ file, why: `priced at the table read ${record.usage.prices}, which the config does not keep` })
      return []
    })
    .sort(byTime)

// Whether a run's models have no price, so that it has no dollars (lib.mjs's reportToday).
const unpricedOf = (r) => !Number.isFinite(r.usage?.dollars) && Boolean(r.usage?.unpriced?.length)
const sizeOf = (r) => r.size?.declared || r.size?.size || null
// The risk a build declared, its forecast's: a window, of health and of the judge, is a size and that risk (P33, P40).
const riskOf = (r) => r.forecast?.risk?.predicted?.declared || null
export const windowOf = (r) => [sizeOf(r), riskOf(r)].filter(Boolean).join(' ')
// A build's measured lines, its code and its tests as its gate counted them; null when none were.
const measuredLines = (r) => (Number.isFinite(r.size?.lines) ? r.size.lines : Number.isFinite(r.size?.code) ? r.size.code + (r.size.tests || 0) : null)
// Dollars against lines (P48): the least-squares line through the counted builds whose lines were measured, so a
// build's dollars are read against what its lines predict; null with fewer than three such builds.
const fitOf = (rs) => {
  const xs = rs.map((r) => [measuredLines(r), r.usage?.dollars]).filter(([l, d]) => Number.isFinite(l) && Number.isFinite(d))
  if (xs.length < 3) return null
  const mx = mean(xs.map(([l]) => l))
  const my = mean(xs.map(([, d]) => d))
  const sxx = xs.reduce((n, [l]) => n + (l - mx) ** 2, 0)
  const sxy = xs.reduce((n, [l, d]) => n + (l - mx) * (d - my), 0)
  const syy = xs.reduce((n, [, d]) => n + (d - my) ** 2, 0)
  if (!sxx) return null
  const b = sxy / sxx
  return { a: round(my - b * mx, 4), b: round(b, 6), r: syy ? round(sxy / Math.sqrt(sxx * syy), 2) : null, builds: xs.length }
}
// A build's dollars over what its lines predict; null when its lines are unknown or the fit predicts nothing.
const perPredicted = (fit, r) => {
  const l = measuredLines(r)
  if (!fit || !Number.isFinite(l) || !Number.isFinite(r.usage?.dollars)) return null
  const p = fit.a + fit.b * l
  return p > 0 ? r.usage.dollars / p : null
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
// The seconds a `sleep` command sleeps: the sum of its arguments, each a number with s, m, h or d (none: seconds), as
// sleep(1) takes them; 0 for a command whose kind is not sleep.
const SLEEP_UNITS = { '': 1, s: 1, m: 60, h: 3600, d: 86400 }
export const sleepSeconds = (command) => {
  if (shellKind(command) !== 'sleep') return 0
  const segment = String(command || '')
    .split(/&&|\|\||;|\||\n/)
    .map((x) => x.trim())
    .find((x) => /^sleep(\s|$)/.test(x))
  return (segment || '')
    .split(/\s+/)
    .slice(1)
    .reduce((sum, w) => {
      const m = /^(\d+(?:\.\d+)?)([smhd]?)$/.exec(w)
      return m ? sum + Number(m[1]) * SLEEP_UNITS[m[2]] : sum
    }, 0)
}
export const shellReads = (kind, command) => SHELL_READS.has(kind) && !(kind === 'sed' && /\s-i/.test(String(command)))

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
  const moved = new Set()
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
        if (b && b.type === 'tool_use') uses.set(b.id, { name: b.name || '?', command: b.name === 'Bash' ? String(b.input?.command || '') : null, background: b.name === 'Bash' && b.input?.run_in_background === true, at: order.get(key) })
      }
    } else if (line.type === 'user') {
      for (const b of m.content) {
        if (!b || b.type !== 'tool_result') continue
        sizes.set(b.tool_use_id, textOf(b.content).length)
        // A command that ran in the background has a task id in its result: the shell moved it there (past its timeout), or the builder asked.
        if (line.toolUseResult?.backgroundTaskId) moved.add(b.tool_use_id)
      }
    }
  }
  const calls = [...uses.entries()].map(([id, u]) => {
    const tokens = Math.ceil((sizes.get(id) || 0) / CHARS_PER_TOKEN)
    return { ...u, background: !u.background && moved.has(id), asked: u.background, tokens, carried: tokens * Math.max(0, order.size - u.at - 1) }
  })
  return { calls, requests }
}

// How a build's builder ran, request by request (EP16's AC32): the split its report keeps, set against the model the
// config sets the builder and the effort its brief set.
export const ranOf = (cfg, r) => {
  if (r.ran_as) return r.ran_as
  const split = r.usage?.roles?.builder?.ran || []
  const briefed = { model: r.models?.builder?.model || cfg.models.builder.model, effort: r.models?.builder?.effort || null }
  r.ran_as = { split, from: 'report', off: offOf(split, briefed) }
  return r.ran_as
}

// The builds the numbers count: landed stories alone, never a stopped run or a change to the specs alone, which are
// listed apart (`specs`, P46). A build any of whose builder requests ran off the configured model is kept apart: out of
// health, the baselines, the judge's verdicts on loop changes and the verdict on a role's model, and
// listed with its split (AC32). A build a declared model trial counts (the config's models.trials, D-030) is neither:
// it is its trial's, listed there against its window, and a builder's trial keeps it out of the rest.
export const builds = (root, cfg, found = reports(root, cfg)) => {
  const landed = found.filter(landedStory)
  const onConfigured = (r) => sameModel(cfg.models.builder.model, r.models?.builder?.model || cfg.models.builder.model)
  const trials = {}
  const inTrial = new Set()
  for (const t of cfg.models?.trials || []) {
    trials[t.name] = modelTrialBuilds(cfg, t, landed)
    // In a trial of two models a build on the configured one stays with the rest.
    if (t.role === 'builder') for (const r of trials[t.name]) if (!t.beside || !onConfigured(r)) inTrial.add(r)
  }
  // A brief that names the configured model by a version asks no more of health than its family does.
  const off = (r) => !onConfigured(r) || offOf(ranOf(cfg, r).split, { model: cfg.models.builder.model }).model > 0
  const apart = landed.filter((r) => !inTrial.has(r) && off(r))
  return { landed, all: landed.filter((r) => !apart.includes(r) && !inTrial.has(r)), apart, trials, specs: found.filter((r) => runKind(r) === 'specs') }
}
// A declared model trial's builds (D-030): briefed into it (the report's `trials`), and run on its model, every
// builder request for a builder's trial, the reviewer's own model for a reviewer's. One a decision ended holds the
// builds the decision read; one of two models, those that count for either.
const briefedInto = (t, r) => (r.trials || r.models?.builder?.trials || []).includes(t.name) && (!t.ended?.builds || t.ended.builds.includes(r.story))
export const modelTrialBuilds = (cfg, t, landed) =>
  landed.filter((r) => {
    if (!briefedInto(t, r)) return false
    if (t.beside) return modelsOf(t).some((model) => countsFor(cfg, t, model, r))
    if (t.role === 'builder') return sameModel(t.model, r.models?.builder?.model) && ranOf(cfg, r).off.model === 0
    const ran = r.usage?.roles?.[t.role]?.model
    return Boolean(ran) && sameModel(t.model, ran)
  })

// ---- A builder's trial of two models (D-030): `model`, the one tried, and `beside`, the one it is set beside ----

const modelsOf = (t) => [t.model, t.beside]
// Whether a build counts for a model of the trial: briefed on it, and every builder request on that very version at the
// trial's effort. A request whose model or effort is unknown is not proven to be.
const countsFor = (cfg, t, model, r) => {
  const { split } = ranOf(cfg, r)
  return r.models?.builder?.model === model && split.every((x) => x.model && sameModel(model, x.model)) && allAt(split, trialEffort(t, riskOf(r)) || builderEffort(cfg, riskOf(r), sizeOf(r)))
}
// Whether a story of these contexts is the product's: they name more than the context the trial sets aside, which the
// config gives by its id in the declaration. One the declaration does not hold is refused: every story would count.
const productOf = (t) => {
  const aside = (declarationTable()?.contexts || []).find((c) => c.id === t.product.besides)
  if (!aside) refuse(`the model trial ${t.name} sets aside the context ${t.product.besides}, which the declaration does not hold: name it by its id (the loop's config, models.trials)`)
  return (contexts) => (contexts || []).some((c) => c !== aside.name)
}
// The trial as it stands, for the brief and the tally: each model's counted builds, every machine's, with the stories
// the clone's checkouts are building on it, which hold their turns; the builds that count for neither; and what ended it
// early: a later defect in a build on the model tried, or that model's builds with a critical or high finding of the
// general reviewer outnumbering the other's by the trial's `lead`. One a decision ended holds the builds the decision
// read, none being built, and no rule of its own ends it. `story`, the one asking, holds no turn of its own.
export const pairOf = (root, cfg, t, landed, { story = null, defects = null } = {}) => {
  const isProduct = productOf(t)
  const into = landed.filter((r) => briefedInto(t, r))
  const done = new Set(landed.map((r) => r.story))
  const open = (t.ended ? [] : briefsOf(root, cfg)).filter((b) => !b.over && b.story !== story && !done.has(b.story) && (b.said.models?.trials || []).includes(t.name))
  const sides = modelsOf(t).map((model) => {
    const runs = into.filter((r) => countsFor(cfg, t, model, r))
    const building = open.filter((b) => b.said.models.builder?.model === model)
    const held = [
      ...runs.map((r) => ({ size: sizeOf(r), product: isProduct(r.contexts) })),
      ...building.map((b) => ({ size: b.said.story.size, product: isProduct(b.said.contexts) })),
    ]
    return { model, runs, product: runs.filter((r) => isProduct(r.contexts)), building, held }
  })
  const [tried, other] = sides
  const found = defects || (tried.runs.length ? defectsOf(root, cfg) : [])
  const showing = (side, signal) => side.runs.filter((r) => QUALITY[signal].of(r, found) > 0).map((r) => r.story)
  const [defective, severe, theirs] = [showing(tried, 'defects'), showing(tried, 'severe'), showing(other, 'severe')]
  const ended = t.ended
    ? null
    : defective.length
      ? { rule: 'defects', stories: defective, why: `a later defect in ${defective.join(', ')}, built on ${t.model}` }
      : severe.length - theirs.length >= t.lead
        ? { rule: 'severe', stories: severe, why: `the builds on ${t.model} with a critical or high finding (${severe.join(', ')}) outnumber those on ${t.beside} (${theirs.join(', ') || 'none'}) by ${severe.length - theirs.length}` }
        : null
  return { sides, ended, isProduct, uncounted: into.filter((r) => !sides.some((s) => s.runs.includes(r))), defects: found }
}
// The model a story is given: of those that still need it, the one with fewer builds of its declared size, the model
// tried when they are level; null when neither needs it or the trial ended. A model needs any story until it has its
// builds, then the product's alone until it has those.
export const turnOf = (t, { sides, ended, isProduct }, { size, contexts }) => {
  if (ended) return null
  const needs = ({ held }) => held.length < t.builds || (isProduct(contexts) && held.filter((h) => h.product).length < t.product.builds)
  const ofSize = ({ held }) => held.filter((h) => h.size === size).length
  const [first, second] = sides.filter(needs)
  return (second && ofSize(second) < ofSize(first) ? second : first)?.model || null
}
// The tally's view of it, the two models side by side; build minutes only between builds of one machine and one size.
const pairView = (root, cfg, t, pair) => {
  const each = (rs, signal) => {
    const count = rs.map((r) => QUALITY[signal].of(r, pair.defects) || 0).map((n) => (signal === 'severe' ? Math.min(n, 1) : n)).reduce((a, b) => a + b, 0)
    return { count, per_build: rs.length ? round(count / rs.length) : null }
  }
  const sides = pair.sides.map(({ model, runs, product, building }) => ({
    model,
    builds: runs.map((r) => r.story),
    product: product.map((r) => r.story),
    asked: { builds: Math.max(0, t.builds - runs.length), product: Math.max(0, t.product.builds - product.length) },
    building: building.map((b) => b.story),
    dollars: Object.fromEntries(SIZES.map((size) => [size, middle(runs.filter((r) => sizeOf(r) === size).map((r) => r.usage?.dollars))]).filter(([, d]) => d !== null)),
    severe: each(runs, 'severe'),
    ci_red: each(runs, 'ci_red'),
    defects: each(runs, 'defects'),
  }))
  const machineOf = (r) => (r.suite || []).map((s) => s.machine?.id).filter(Boolean).pop() || null
  const machines = [...new Set(pair.sides.flatMap((s) => s.runs.map(machineOf)))].filter(Boolean).sort()
  const minutes = machines.flatMap((machine) =>
    SIZES.map((size) => ({ machine, size, ...Object.fromEntries(pair.sides.map((s) => [s.model, middle(s.runs.filter((r) => machineOf(r) === machine && sizeOf(r) === size).map((r) => buildMinutesOf(root, cfg, r)), 1)])) })).filter((x) => modelsOf(t).every((m) => x[m] !== null)),
  )
  const verdict = t.ended ? t.ended.verdict : pair.ended ? 'ended' : sides.every((s) => !s.asked.builds && !s.asked.product) ? 'due a decision' : sides.some((s) => s.builds.length || s.building.length) ? 'running' : 'not started'
  return { beside: t.beside, product: t.product.builds, verdict, ended: pair.ended, sides, minutes, uncounted: pair.uncounted.map((r) => ({ story: r.story, model: r.models?.builder?.model || null, ran: ranOf(cfg, r).split })) }
}
const pairText = (m) => {
  const said = { ended: `ended: ${m.ended?.why}: it takes no more stories`, 'due a decision': 'due a decision: each model has the builds it asks' }[m.verdict] || `${m.verdict}${m.decided ? `, by the decision of ${m.decided}` : ''}`
  const rate = (x) => `${x.count}${x.count ? ` (${x.per_build} a build)` : ''}`
  const asked = (n) => (n && !m.decided ? `, ${n} still asked` : '')
  return [
    `model trial ${m.name} (${m.role}, ${m.model} tried against ${m.beside}${effortText(m.effort)} effort${m.risks ? `, ${m.risks.join(' and ')} risk` : ''}): ${said}`,
    ...m.sides.map(
      (s) =>
        `model trial ${m.name}, ${s.model}: ${s.builds.length} of ${m.of} builds${s.builds.length ? ` (${s.builds.join(', ')})` : ''}${asked(s.asked.builds)}; ${s.product.length} of ${m.product} the product's${asked(s.asked.product)}` +
        `${s.building.length ? `; being built: ${s.building.join(', ')}` : ''}${s.builds.length ? `; median ${Object.entries(s.dollars).map(([size, d]) => `${money(d)} ${size}`).join(', ') || 'no dollars'}; critical or high findings in ${rate(s.severe)}; red CI runs ${rate(s.ci_red)}; later defects ${rate(s.defects)}` : ''}`,
    ),
    ...m.minutes.map((x) => `model trial ${m.name}, build minutes on ${x.machine}, ${x.size}: ${m.sides.map((s) => `${x[s.model]} on ${s.model}`).join(', ')}`),
    ...(m.uncounted.length ? [`model trial ${m.name}, counted for neither: ${m.uncounted.map((u) => `${u.story} (${splitText(u.ran)})`).join('; ')}`] : []),
  ]
}

// What ends a declared model trial as a regression: the judge's quality signals (QUALITY) that a single build shows,
// a critical or high finding, a red run on the pushed head, a defect later found in its landed code, in any of its
// builds; each signal with the builds that showed it.
const ENDS = ['severe', 'ci_red', 'defects']
export const regressionsOf = (root, cfg, theirs, defects = theirs.length ? defectsOf(root, cfg) : []) =>
  ENDS.map((signal) => ({ signal, stories: theirs.filter((r) => QUALITY[signal].of(r, defects) > 0).map((r) => r.story) })).filter((x) => x.stories.length)

// A declared model trial's verdict: regressed once any of its builds shows a signal that ends it, else running until it
// has counted its builds, then held. A builder's trial is set beside the counted builds of its windows (a size and a
// declared risk) whose every builder request ran on the configured model at the trial's effort for their risk, the
// effort trial's builds left out: their median dollars and build minutes, and each signal a build on both sides.
// One the owner decided on (`ended`) has the decision's verdict, whatever its builds show.
const verdictOf = (root, cfg, t, theirs, of, all, defects) => {
  const regressions = t.ended ? [] : regressionsOf(root, cfg, theirs, defects)
  const verdict = t.ended ? t.ended.verdict : regressions.length ? 'regressed' : !theirs.length ? 'not started' : Number.isFinite(of) && theirs.length < of ? 'running' : 'held'
  if (t.role !== 'builder') return { verdict, regressions }
  const windows = new Set(theirs.map(windowOf))
  const effortFor = (r) => trialEffort(t, riskOf(r)) || builderEffort(cfg, riskOf(r), sizeOf(r))
  const against = all.filter((r) => !r.models?.builder?.trial && windows.has(windowOf(r)) && allAt(ranOf(cfg, r).split, effortFor(r)))
  const side = (rs) => ({
    dollars: middle(rs.map((r) => r.usage?.dollars)),
    minutes: rs.length ? round(median(rs.map((r) => buildMinutesOf(root, cfg, r))), 1) : null,
  })
  const per = (rs, f) => {
    const xs = rs.map((r) => f(r, defects)).filter(Number.isFinite)
    return xs.length ? round(mean(xs)) : null
  }
  return {
    verdict,
    regressions,
    ...side(theirs),
    against: { stories: against.map((r) => r.story), ...side(against) },
    quality: Object.fromEntries(ENDS.map((k) => [k, { trial: per(theirs, QUALITY[k].of), against: per(against, QUALITY[k].of) }])),
  }
}
const effortText = (effort) =>
  !effort ? '' : typeof effort === 'string' ? ` at ${effort}` : ` at ${Object.entries(effort).map(([risk, e]) => `${e} for ${risk}`).join(', ')}`
const verdictText = (m, cfg) => {
  const ended = m.regressions.map((x) => `${QUALITY[x.signal].name} in ${x.stories.join(', ')}`).join('; ')
  const beside = !m.against
    ? ''
    : m.dollars === null
      ? ''
      : m.against.stories.length
        ? `; ${money(m.dollars)} and ${m.minutes} min a build against ${money(m.against.dollars)} and ${m.against.minutes} min for ${m.against.stories.join(', ')} on ${cfg.models.builder.model} at its efforts`
        : `; no counted build on ${cfg.models.builder.model} of its windows at its efforts to set it against`
  return `: ${m.verdict}${m.decided ? `, by the decision of ${m.decided}` : ''}${ended ? ` (${ended}): end the trial` : ''}${beside}`
}

// Each role's tool calls and requests in a report, read from the run's own transcripts, a call's `at` the index of its
// request in the role's list. They stay on the machine that ran it: a role any of whose agents' is not here is in no
// `byRole`, since what is left of it would read as all of it.
// Each agent's first request is named in `starts`, so a measure of one request after another never joins two agents.
// Read once per report: the role measures and the loop changes' windows both ask.
const seenByReport = new WeakMap()
const transcriptsOf = (r) => {
  if (seenByReport.has(r)) return seenByReport.get(r)
  const byRole = {}
  const missing = new Set()
  seenByReport.set(r, byRole)
  for (const a of r.usage?.agents || []) {
    const own = transcriptOf(r, a)
    const { calls, requests } = !own ? { calls: [], requests: [] } : a.role === 'builder' ? callsOf(own, a.start, a.end) : callsOf(own, null, null)
    if (!requests.length) {
      missing.add(a.role)
      continue
    }
    const x = (byRole[a.role] = byRole[a.role] || { calls: [], requests: [], starts: [] })
    x.starts.push(x.requests.length)
    x.calls.push(...calls.map((c) => ({ ...c, at: c.at + x.requests.length })))
    x.requests.push(...requests)
  }
  for (const role of missing) delete byRole[role]
  return byRole
}

// A role's dollars by kind of token at the config's prices; the cache writes are what the role's dollars leave, as
// the report priced each at its own cache's price. Null when the role has no price or no dollars.
const byKindOf = (cfg, role) => kindsAt(cfg.prices, role)

// A window's baseline (P40): a size and a declared risk, or a size alone for a build that declared none. The config's
// for the key when it holds one that is not provisional; else the median of the window's first `settle` counted builds
// once it has them; else, provisional, the config's or the median of what it has, named and never crossed.
export const baselineOf = (cfg, key, all, root = null) => {
  const given = baselineToday(cfg.prices, cfg.health.baseline[key]) || null
  if (given && !given.provisional) return given
  const settle = cfg.health.settle || 5
  const runs = all.filter((r) => windowOf(r) === key && Number.isFinite(r.usage?.dollars))
  const minutesOf = (r) => (root ? buildMinutesOf(root, cfg, r) : r.usage.minutes)
  if (runs.length >= settle) {
    const first = runs.slice(0, settle)
    return {
      dollars: round(median(first.map((r) => r.usage.dollars))),
      minutes: round(median(first.map(minutesOf)), 1),
      provisional: false,
      builds: first.map((r) => r.story),
      from: `its first ${settle} builds: ${first.map((r) => r.story).join(', ')}`,
    }
  }
  if (given) return given
  if (!runs.length) return null
  return {
    dollars: round(median(runs.map((r) => r.usage.dollars))),
    minutes: round(median(runs.map(minutesOf)), 1),
    provisional: true,
    builds: runs.map((r) => r.story),
    from: `its ${runs.length} build${runs.length === 1 ? '' : 's'} so far, provisional until ${settle}: ${runs.map((r) => r.story).join(', ')}`,
  }
}

// A build's findings of medium severity or higher, which a model trial's build lists.
const SEVERE_UP = ['critical', 'high', 'medium']
const severeOf = (r) => SEVERE_UP.reduce((n, v) => n + (r.review?.severities?.[v] || 0), 0)
// What CI and the full check spent on a build (AC73), from its report: its CI runs' wall (the longest of them, the
// runs going side by side), its longest job, each job's wall, whether the compile cache was cold, and the full check's
// wall per phase from its last gate that measured them. A report written before CI was recorded records none.
const phasesOfReport = (r) => [...(Array.isArray(r.suite) ? r.suite : [])].reverse().find((x) => Array.isArray(x?.phases))?.phases || null
const ciBuildOf = (r) => {
  const runs = Array.isArray(r.ci?.runs) ? r.ci.runs : []
  const phases = phasesOfReport(r)
  // A report from before the class was recorded ran every check.
  const kind = r.ci?.class || 'all'
  if (!runs.length) return { story: r.story, at: r.at, recorded: false, phases, class: kind }
  const walls = runs.map((x) => x.wall_seconds).filter(Number.isFinite)
  // Each job's cache as the ci step named it (AC99), when it did: a report from before named the run's alone.
  const jobs = runs.flatMap((x) =>
    (x.jobs || []).filter((j) => Number.isFinite(j.wall_seconds)).map((j) => ({ name: j.name, seconds: j.wall_seconds, ...(typeof j.cold === 'boolean' ? { cold: j.cold } : {}) })),
  )
  const longest = jobs.reduce((m, j) => (!m || j.seconds > m.seconds ? j : m), null)
  return { story: r.story, at: r.at, recorded: true, run: walls.length ? Math.max(...walls) : null, longest, jobs, cold: r.ci.cold ?? null, phases, class: kind }
}

// The test suites' speed, from each landed build's last check that measured its tests (its report's suite):
// the machine, whether it ran noisy, and each suite with its tests' CPU as measured. Seconds are
// comparable only on the machine that measured them (its identity and its cores), in the same power state, so a suite's
// CPU, its critical path and a test's CPU are set against the median of the last `last` quiet builds of that machine and
// state before each, and those of a build whose state is not known against nothing; a
// noisy build (a load past its cores) is kept, enters no median and raises no flag; a flag needs growth past
// `threshold`, by `least` CPU seconds at least, in each of the last `consecutive` of those builds, never one
// reading. A count and a share are the same anywhere: a test's share of its suite's CPU is set against the median of
// every machine's last quiet builds, flagged the same way, and each suite's count against the build before. The browser
// the workspace's tests share is in its suite's CPU and set against its own median, never counted or ranked as a test.
const SPEED = { threshold: 1.25, last: 10, consecutive: 2, least: 1, share_least: 0.02 }
const BROWSER = 'the browser of the run'
// By its identity, never its processor: a record from before ST116 names it, one since does not. Null when its power state
// is not known, as no record from before ST181 says it.
const machineKey = (m) => {
  const state = powerStateOf(m)
  return state && `${m.id}|${m.cores}|${state}`
}
// The build that brought the shared browser was measured by the gate before it, which wrote the browser as a suite of one
// test: read as every record since, the browser its suite's.
const suitesOf = ({ browser: apart, ...suites }) => {
  const [shared] = apart?.tests || []
  if (!shared || !suites.cargo) return suites
  const sum = (x, y) => (Number.isFinite(x) && Number.isFinite(y) ? round(x + y, 3) : null)
  const cpu = sum(suites.cargo.cpu, shared.cpu)
  const shareOf = (t) => (cpu > 0 ? round(t.cpu / cpu, 3) : null)
  const tests = (suites.cargo.tests || []).map((t) => ({ ...t, share: shareOf(t) }))
  const { name, ...cost } = shared
  return { ...suites, cargo: { ...suites.cargo, cpu, browser: { ...cost, share: shareOf(shared) }, tests } }
}
// A record from before ST181 holds beside each figure one divided by a speed factor, and its critical path's divided alone:
// only what was measured is read, the critical path's from its test.
const measuredOf = (cost) => {
  const { cpu_norm: _divided, ...measured } = cost
  return measured
}
const asMeasured = (suite) => {
  const tests = (suite.tests || []).map(measuredOf)
  const { critical, browser } = suite
  return {
    ...measuredOf(suite),
    ...(critical ? { critical: { name: critical.name, cpu: critical.cpu ?? tests.find((t) => t.name === critical.name)?.cpu ?? null } } : {}),
    ...(browser ? { browser: measuredOf(browser) } : {}),
    tests,
  }
}
const speedBuildOf = (r) => {
  const s = [...(Array.isArray(r.suite) ? r.suite : [])].reverse().find((x) => x?.suites && typeof x.suites === 'object')
  if (!s) return null
  const suites = Object.fromEntries(Object.entries(suitesOf(s.suites)).map(([suite, x]) => [suite, asMeasured(x)]))
  // Each suite's tests by name, built once: health looks each test up in every build it sets against.
  const byName = Object.fromEntries(Object.entries(suites).map(([suite, x]) => [suite, new Map((x.tests || []).map((t) => [t.name, t]))]))
  return { story: r.story, at: r.at, machine: s.machine || null, key: machineKey(s.machine), noisy: s.noisy === true, suites, byName }
}
const itemOf = (b, suite, name) => b.byName[suite]?.get(name) || null
const speedHealthOf = (cfg, measured) => {
  const h = { ...SPEED, ...(cfg.health.speed || {}) }
  const latest = measured[measured.length - 1] || null
  if (!latest) return { latest: null, machine: null, noisy: null, flags: [], counts: {}, line: 'test speed: no landed build measured its tests yet' }
  const quiet = measured.filter((b) => !b.noisy)
  const ofMachine = quiet.filter((b) => b.key !== null && b.key === latest.key)
  // The value of a measure in a build, and whether it grew against the median of the `last` builds before it in `pool`.
  const grew = (pool, b, valueOf, least) => {
    const v = valueOf(b)
    const before = pool.slice(0, pool.indexOf(b)).map(valueOf).filter(Number.isFinite).slice(-h.last)
    if (!Number.isFinite(v) || !before.length) return null
    const m = median(before)
    return v > m * h.threshold && v - m >= least ? { value: v, median: round(m, 3) } : null
  }
  // A measure flagged when each of the last `consecutive` builds of the pool, the latest among them, grew.
  const flags = []
  const run = (pool, kind, suite, name, valueOf, least) => {
    const lastOnes = pool.slice(-h.consecutive)
    if (latest.noisy || lastOnes.length < h.consecutive || lastOnes[lastOnes.length - 1] !== latest) return
    const each = lastOnes.map((b) => grew(pool, b, valueOf, least))
    if (each.every(Boolean)) flags.push({ kind, suite, ...(name ? { name } : {}), value: each[each.length - 1].value, median: each[each.length - 1].median, builds: lastOnes.map((b) => b.story) })
  }
  for (const [suite, x] of Object.entries(latest.suites)) {
    run(ofMachine, 'cpu', suite, null, (b) => b.suites[suite]?.cpu, h.least)
    run(ofMachine, 'browser', suite, null, (b) => b.suites[suite]?.browser?.cpu, h.least)
    run(ofMachine, 'critical', suite, x.critical?.name, (b) => b.suites[suite]?.critical?.cpu, h.least)
    for (const t of x.tests || []) {
      run(ofMachine, 'test', suite, t.name, (b) => itemOf(b, suite, t.name)?.cpu, h.least)
      run(quiet, 'share', suite, t.name, (b) => itemOf(b, suite, t.name)?.share, h.share_least)
    }
  }
  flags.sort((a, b) => `${a.kind} ${a.suite} ${a.name || ''}`.localeCompare(`${b.kind} ${b.suite} ${b.name || ''}`))
  const prev = measured[measured.length - 2] || null
  const counts = Object.fromEntries(Object.entries(latest.suites).map(([suite, x]) => [suite, { count: x.count, before: prev?.suites[suite]?.count ?? null, against: prev?.story || null }]))
  const signed = (n) => `${n < 0 ? '' : '+'}${n}`
  const countText = Object.entries(counts).map(([suite, c]) => `${suite} ${c.count} tests${c.before === null ? '' : ` (${signed(c.count - c.before)})`}`).join(', ')
  const medianOf = (valueOf) => {
    const xs = ofMachine.filter((b) => b !== latest).map(valueOf).filter(Number.isFinite).slice(-h.last)
    return xs.length ? round(median(xs), 1) : null
  }
  const shared = latest.suites.cargo?.browser
  const browser = shared ? { cpu: shared.cpu, median: medianOf((b) => b.suites.cargo?.browser?.cpu) } : null
  const browserText = (x) => (x.browser ? `, ${BROWSER} ${x.browser.cpu} of them${browser.median === null ? '' : ` (median ${browser.median})`}` : '')
  const suiteText = Object.entries(latest.suites)
    .map(([suite, x]) => {
      const m = medianOf((b) => b.suites[suite]?.cpu)
      return `${suite} ${x.cpu} CPU s${m === null ? (latest.key === null ? '' : ', no median of its machine yet') : ` (median ${m})`}${browserText(x)}, critical path ${x.critical?.name} ${x.critical?.cpu ?? '?'} CPU s`
    })
    .join('; ')
  const NAMED = { cpu: () => 'suite', browser: () => BROWSER, critical: (f) => `critical path (${f.name})`, test: (f) => f.name }
  const flagText = (f) =>
    f.kind === 'share'
      ? `${f.suite} ${f.name}'s share ${f.value} past ${Math.round(h.threshold * 100)}% of its median ${f.median} over ${f.builds.join(', ')}`
      : `${f.suite} ${NAMED[f.kind](f)} ${f.value} CPU s past ${Math.round(h.threshold * 100)}% of its median ${f.median} over ${f.builds.join(', ')}`
  const where = `test speed of ${latest.story} on ${latest.machine?.id || 'an unrecorded machine'}${latest.key === null ? ', its power state not known: its CPU set against nothing' : ''}`
  const line = latest.noisy
    ? `${where}: noisy (a load past its cores): kept, set against nothing, no flag; counts ${countText}`
    : `${where}: ${suiteText}; counts ${countText}; flagged: ${flags.map(flagText).join('; ') || 'none'}`
  return { latest: latest.story, machine: latest.machine?.id || null, noisy: latest.noisy, flags, counts, browser, threshold: h.threshold, line }
}
// The costliest tests and files: by local CPU (the median of each over the last quiet
// builds of the machine and power state of the suite's latest, or over that one alone when its state is not known) and,
// apart, by CI's wall on each runner kind (the median of each over its jobs' runs of that kind); and the tests each
// build added, against the build measured before it, with their cost.
const TOP = 10
const ranked = (byName, field) =>
  [...byName]
    .map(([name, xs]) => ({ name, [field]: round(median(xs), 3) }))
    .sort((a, b) => b[field] - a[field] || a.name.localeCompare(b.name))
    .slice(0, TOP)
const speedTallyOf = (cfg, measured, every) => {
  const h = { ...SPEED, ...(cfg.health.speed || {}) }
  const local = {}
  const quiet = measured.filter((x) => !x.noisy)
  for (const suite of new Set(quiet.slice(-h.last).flatMap((b) => Object.keys(b.suites)))) {
    const ran = quiet.filter((b) => b.suites[suite])
    const latest = ran[ran.length - 1]
    const m = (local[suite] = new Map())
    for (const b of ran.filter((x) => x === latest || (x.key !== null && x.key === latest.key)).slice(-h.last)) {
      for (const t of b.suites[suite].tests || []) if (Number.isFinite(t.cpu)) m.set(t.name, [...(m.get(t.name) || []), t.cpu])
    }
  }
  const ci = {}
  for (const r of every.slice(-h.last)) {
    for (const run of Array.isArray(r.ci?.runs) ? r.ci.runs : []) {
      for (const j of run.jobs || []) {
        if (!j.runner || !Array.isArray(j.tests)) continue
        const m = (ci[j.runner] = ci[j.runner] || new Map())
        for (const t of j.tests) if (Number.isFinite(t.seconds)) m.set(t.name, [...(m.get(t.name) || []), t.seconds])
      }
    }
  }
  // Each suite set against the last earlier build that ran it: a check that skipped the loop's tests adds none.
  const added = []
  measured.forEach((b, i) => {
    const tests = Object.keys(b.suites)
      .sort()
      .flatMap((suite) => {
        const before = measured.slice(0, i).reverse().find((x) => x.suites[suite])
        return before ? (b.suites[suite].tests || []).filter((t) => !itemOf(before, suite, t.name)).map((t) => ({ suite, name: t.name, cpu: t.cpu ?? null })) : []
      })
    if (tests.length) added.push({ story: b.story, tests })
  })
  return {
    costliest: {
      local: Object.fromEntries(Object.keys(local).sort().map((suite) => [suite, ranked(local[suite], 'cpu')])),
      ci: Object.fromEntries(Object.keys(ci).sort().map((kind) => [kind, ranked(ci[kind], 'seconds')])),
    },
    added: added.slice(-h.last),
  }
}

// The jobs of a build whose cache the ci step named cold.
const coldJobs = (b) => b.jobs.filter((j) => j.cold === true).map((j) => j.name)

// CI's health (AC73): the baseline, the config's (a decision taken at a date) until `settle` warm runs are recorded,
// then the median run wall of the last `last` landed warm runs before the latest; and the latest build flagged when its
// run passes the baseline by the threshold, a warm job passes its own median by the threshold (the median of its last
// `last` warm runs before the latest, a job with fewer set against none and named), or a loop share (a job the config's
// ci.loopJob names) runs longer than the longest other job: add a Linux share, or make the
// tests cheaper. The ceiling is the target, printed with the longest job's gap to it, and flags nothing (ST102). A
// cold-cache run is named, and left out of the baseline and of the run's flag; its warm jobs are still flagged against
// their medians, and a loop share against the warm jobs alone (AC99). A job of a report from before the ci step named
// each job's cache is cold when its run was. The latest run is set only against runs of its class (lib.mjs classOf:
// documents alone, the loop's own files alone, or every check), its baseline and its jobs' medians among them; the
// config's baseline is a run of every check's, so a run of another class has none until `settle` of its class ran. And
// only against runs of as many Linux shares: more shares make a run faster, so the slower runs of fewer would hide a
// slowdown. The config's baseline names its own number (`shares`).
const linuxSharesOf = (b) => Math.max(1, ...b.jobs.map((j) => Number(j.name.match(/^check \(linux, \d+\/(\d+)\)$/)?.[1] || 1)))
const isWarmJob = (b, j) => (typeof j.cold === 'boolean' ? !j.cold : b.cold !== true)
const ciHealthOf = (cfg, builds) => {
  const h = { threshold: 1.25, ceiling: 180, settle: 5, last: 10, ...(cfg.health.ci || {}) }
  const runs = builds.filter((b) => b.recorded && Number.isFinite(b.run))
  const latest = runs[runs.length - 1] || null
  const kind = latest?.class || 'all'
  const shares = latest ? linuxSharesOf(latest) : 1
  const recorded = runs.filter((b) => (b.class || 'all') === kind && linuxSharesOf(b) === shares)
  const warm = recorded.filter((b) => b !== latest && b.cold !== true).slice(-h.last)
  const ofRuns = `${kind === 'all' ? '' : ` of ${CLASS_WORDS[kind]}`}${shares > 1 ? ` in ${shares} Linux shares` : ''}`
  const baseline =
    warm.length >= h.settle
      ? {
          seconds: round(median(warm.map((b) => b.run)), 1),
          provisional: false,
          at: String(warm[warm.length - 1].at || '').slice(0, 10) || null,
          builds: warm.map((b) => b.story),
          from: `the median of the last ${warm.length} landed warm runs${ofRuns}`,
        }
      : kind === 'all' && (h.baseline?.shares || 1) === shares
        ? h.baseline || null
        : null
  const flags = []
  const unmeasured = []
  if (latest) {
    if (latest.cold !== true && baseline && latest.run > baseline.seconds * h.threshold) {
      flags.push({ kind: 'run', story: latest.story, seconds: latest.run, baseline: baseline.seconds, threshold: h.threshold })
    }
    const warmJobs = latest.jobs.filter((j) => isWarmJob(latest, j))
    // A loop share longer than every other job is flagged as that, with its remedy, and not again against its own median;
    // only in a run of every check: in another class the check jobs end in seconds, so a loop share is the run's longest
    // by design, and is set against its own median as any job.
    const loop = new RegExp(cfg.ci?.loopJob || '^loop tests\\b')
    const others = warmJobs.filter((x) => !loop.test(x.name))
    const top = others.reduce((m, j) => (!m || j.seconds > m.seconds ? j : m), null)
    const loopShares = kind === 'all' ? warmJobs.filter((x) => loop.test(x.name) && top && x.seconds > top.seconds) : []
    const before = recorded.slice(0, recorded.indexOf(latest))
    for (const j of warmJobs.filter((x) => !loopShares.includes(x))) {
      const runs = before.flatMap((b) => b.jobs.filter((x) => x.name === j.name && isWarmJob(b, x)).map((x) => x.seconds)).slice(-h.last)
      if (runs.length < h.last) {
        unmeasured.push({ name: j.name, runs: runs.length })
        continue
      }
      const med = round(median(runs), 1)
      if (j.seconds > med * h.threshold) flags.push({ kind: 'job', story: latest.story, name: j.name, seconds: j.seconds, median: med, threshold: h.threshold })
    }
    for (const j of loopShares) flags.push({ kind: 'loop', story: latest.story, name: j.name, seconds: j.seconds, longest: top })
  }
  const pctOf = (b) => (baseline ? `, ${pct(b.run / baseline.seconds)}` : '')
  const flagText = (f) =>
    f.kind === 'run'
      ? `its run past ${Math.round(f.threshold * 100)}% of the baseline`
      : f.kind === 'job'
        ? `${f.name} ${f.seconds} s past ${Math.round(f.threshold * 100)}% of its median ${f.median} s`
        : `${f.name} ${f.seconds} s longer than every other job (${f.longest.name} ${f.longest.seconds} s): add a Linux share, or make the tests cheaper`
  const gap = latest?.longest ? latest.longest.seconds - h.ceiling : null
  const target = gap === null ? '' : `; target ${h.ceiling} s, the longest job ${gap >= 0 ? `${gap} s over` : `${-gap} s under`} it`
  const noMedian = unmeasured.length ? `; no median yet (${unmeasured.map((u) => `${u.name} ${u.runs} of ${h.last} warm runs`).join(', ')})` : ''
  const ofClass = kind === 'all' ? '' : ` (${CLASS_WORDS[kind]})`
  const line = !latest
    ? 'CI: no landed build records its CI yet'
    : latest.cold === true
      ? `CI of ${latest.story}${ofClass}: run ${latest.run} s, a cold cache${coldJobs(latest).length ? ` (${coldJobs(latest).join(', ')})` : ''}: named, and left out of the baseline; flagged: ${flags.map(flagText).join('; ') || 'none'}${noMedian}${target}`
      : `CI of ${latest.story}${ofClass}: run ${latest.run} s${baseline ? ` (baseline ${baseline.seconds} s${pctOf(latest)})` : ''}${latest.longest ? `, longest job ${latest.longest.name} ${latest.longest.seconds} s` : ''}; flagged: ${flags.map(flagText).join('; ') || 'none'}${noMedian}${target}`
  const where = baseline?.provisional !== false && baseline?.at ? `, recorded ${baseline.at}` : baseline?.at ? `, as of ${baseline.at}` : ''
  const baselineText = baseline
    ? `CI baseline: ${baseline.seconds} s${baseline.provisional ? ', provisional' : ''}${where}, from ${baseline.from || 'no builds'}${(baseline.builds || []).length ? ` (${baseline.builds.join(', ')})` : ''}`
    : `CI baseline: none${ofRuns} until ${h.settle} warm runs of it: ${warm.length} of ${h.settle} warm runs so far`
  return { baseline, flags, cold: latest?.cold === true ? latest.story : null, latest: latest?.story || null, line, baseline_text: baselineText, threshold: h.threshold, ceiling: h.ceiling, gap, unmeasured }
}

// What a change's own CI run says of the time it adds, for its closing reviewer: `first`, the record of CI's first run of
// it, set against the landed builds' reports. The tests it ran that no landed build's CI had, the slowest first (null when
// it kept no test, or no report did to tell a new one from), and each job's wall beside the median of its last warm runs of
// the change's class (null with none).
export const addedTimeOf = (cfg, landed, first, kind) => {
  const jobs = (first.runs || []).flatMap((x) => x.jobs || [])
  const testsOf = (js) => js.flatMap((j) => (j.tests || []).map((t) => ({ suite: t.suite, name: t.name, seconds: t.seconds || 0 })))
  const keyOf = (t) => `${t.suite}\0${t.name}`
  const known = new Set(landed.flatMap((x) => testsOf((x.ci?.runs || []).flatMap((y) => y.jobs || []))).map(keyOf))
  const ran = testsOf(jobs)
  const last = cfg.health.ci?.last || 10
  const before = landed.map(ciBuildOf).filter((b) => b.recorded && b.class === kind)
  return {
    tests: ran.length && known.size ? ran.filter((t) => !known.has(keyOf(t))).sort((a, b) => b.seconds - a.seconds) : null,
    jobs: jobs
      .filter((j) => Number.isFinite(j.wall_seconds))
      .map((j) => {
        const runs = before.flatMap((b) => b.jobs.filter((x) => x.name === j.name && isWarmJob(b, x)).map((x) => x.seconds)).slice(-last)
        return { name: j.name, seconds: j.wall_seconds, cache: j.cache || null, median: runs.length ? round(median(runs), 1) : null, runs: runs.length }
      }),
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
  "The retro's proposals, each with its id and its state: open, accepted (naming its story) or dropped (with David's reason). " +
  '`loop.mjs retro record` adds them, `loop.mjs retro decide` records each decision, and the next retro reads them all.'

// The loop's files, and the guarantees each enforces: a path is in the loop when the config's loop paths match it
// (loopPaths, the one list of them), and it enforces each guarantee whose files the config's retro.guarantees names it
// among.
export const factsOf = (cfg, paths) =>
  paths.map((file) => {
    const p = String(file).replace(/^\.\//, '')
    const guarantees = Object.entries(cfg.retro.guarantees || {})
      .filter(([, globs]) => matches(globs, p))
      .map(([g]) => g)
    return { path: String(file), loop: matches(cfg.loopPaths || [], p), guarantees }
  })

// The measures an expectation may name, each a median per build the tally gives, and how a change in it is written.
const MEASURES = { dollars: (n) => `${n < 0 ? '-' : '+'}${money(Math.abs(n))}`, minutes: (n) => `${n < 0 ? '-' : '+'}${round(Math.abs(n), 1)} min` }
const signed = (measure, n) => (n === null ? 'not yet' : MEASURES[measure](n))

// The quality signals the judge sets beside cost and time, each a mean per build over the builds that know it (a report
// written before a signal was recorded knows nothing of it), worse when it rises: the critical and high findings, all
// findings, the pushed heads whose CI went red, and the defects later found in the build's landed code. The findings are
// the general reviewer's alone, the one every build has (P33): a build that calls more reviewers finds more without
// being worse. A report's findings by kind are its own; one that keeps none knows nothing of them.
const finite = (n) => (Number.isFinite(n) ? n : null)
const kindsOf = (r) => r.review?.by_kind || null
const generalOf = (r) => {
  const kinds = kindsOf(r)
  return kinds ? kinds.general || { findings: 0, severities: {} } : null
}
const QUALITY = {
  severe: { name: 'critical and high findings', of: (r) => (generalOf(r)?.severities ? (generalOf(r).severities.critical || 0) + (generalOf(r).severities.high || 0) : null) },
  findings: { name: 'findings', of: (r) => finite(generalOf(r)?.findings) },
  // A build that keeps its rounds sent its change to CI before its suites ran anywhere: a red run there is ordinary news,
  // and no signal (D-069).
  ci_red: { name: 'CI runs red on the pushed head', of: (r) => (Array.isArray(r.rounds) ? null : finite(r.ci?.red)) },
  defects: { name: 'defects found later', of: (r, defects) => defects.filter((d) => d.fixes === r.story).length },
}
// Each other reviewer kind's findings a build, shown apart and never a regression: none for a build that knows no kinds.
const otherKinds = (rs) => [...new Set(rs.flatMap((r) => Object.keys(kindsOf(r) || {})))].filter((k) => k !== 'general').sort()

// Each defect a later story or its review found in code that had already landed: a commit on the base carrying, beside
// its own Story:, the fix trailer naming the story whose landed code it fixes. A fix's commits (its tests, then its code)
// may each carry both trailers: a story's fix of another counts once, at its first commit; its fix of its own red CI
// head is none (P56).
export const defectsOf = (root, cfg) => {
  const log = git(['log', '--format=%H%x00%(trailers:key=Story,valueonly,separator=%x2C)%x00%(trailers:key=Fixes-story,valueonly,separator=%x2C)%x01', cfg.base], { cwd: root, allow: true })
  const out = []
  for (const chunk of String(log || '').split('\x01')) {
    const [sha, story = '', fixes] = chunk.trim().split('\0')
    if (!sha || !fixes) continue
    const own = story.split(',').map((e) => e.trim()).filter(Boolean)
    // A story's fix of its own red CI head (Fixes-story naming its own Story) is counted once, as its CI run red (P56).
    for (const fixed of new Set(fixes.split(',').map((e) => e.trim()).filter(Boolean))) if (!own.includes(fixed)) out.push({ commit: sha, story: own[0] || null, fixes: fixed })
  }
  const seen = new Set()
  return out.reverse().filter((d) => {
    const k = `${d.story}\0${d.fixes}`
    if (seen.has(k)) return false
    seen.add(k)
    return true
  })
}

// Each landed loop change on the base: a story whose commits change a file of the loop (or a commit with no story that
// does), landed at its last commit on the base's first-parent chain. A build ran on it when the loop its brief ran has
// that commit (by the chain), or, when its loop is not on the chain, when it ran after the change landed. Each window, a
// size and a declared risk, with builds on it is judged once each side holds `least` of them (P33): the change, whole,
// against the last `before` builds of the window that did not run on it, by the median of dollars (set against what
// each build's lines predict where both sides measured them, P48) and of the build's own minutes (its CI wait aside,
// P22), a ratio past the health threshold a regression, and the mean
// of each quality signal (a rise past its own threshold a regression); and each accepted proposal naming one of its
// stories has its expectations checked on the measure each names, those of one size and measure added. Changes whose
// windows of builds share one are a set. A file of the loop generated from elsewhere (the declaration's table, which
// archcheck regenerates for a product story that changes the declaration) makes no change of the loop. Nothing here
// changes anything: David decides what is fixed forward.
const loopChanges = (root, cfg, all, proposals, defects) => {
  const globs = cfg.loopPaths || []
  const generated = cfg.generated || []
  // Each commit's time, written as the reports write theirs (UTC, toISOString), so the two compare as text.
  const log = git(['log', '--first-parent', '-m', '--name-only', '--format=%x00%H %ct %(trailers:key=Story,valueonly,separator=%x2C)', cfg.base], { cwd: root, allow: true })
  if (!log) return []
  const chain = log
    .split('\0')
    .filter((chunk) => chunk.trim())
    .map((chunk) => {
      const [head, ...names] = chunk.split('\n').filter(Boolean)
      const [sha, seconds, stories = ''] = head.split(' ')
      return { sha, at: new Date(Number(seconds) * 1000).toISOString(), story: stories.split(',')[0].trim() || null, files: names }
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
  // A build with no price for its models is judged on all but its dollars.
  const builds = all.filter((r) => sizeOf(r) && (Number.isFinite(r.usage?.dollars) || unpricedOf(r)))
  const fit = fitOf(builds)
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
      const side = (rs) => {
        const predicted = rs.filter((r) => !unpricedOf(r)).map((r) => perPredicted(fit, r))
        return {
          builds: rs.length,
          stories: rs.map((r) => r.story),
          dollars: middle(rs.map((r) => r.usage.dollars)),
          minutes: rs.length ? round(median(rs.map((r) => buildMinutesOf(root, cfg, r))), 1) : null,
          // The median of dollars over what the build's lines predict (P48), when every build of the side measured them.
          per_predicted: predicted.length && predicted.every(Number.isFinite) ? round(median(predicted)) : null,
        }
      }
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
      // Dollars read against the lines (P48) when both sides measured them, raw when either did not.
      const ratio = (m) => (m === 'dollars' && a.per_predicted !== null && b.per_predicted ? a.per_predicted / b.per_predicted : b[m] > 0 ? a[m] / b[m] : null)
      const regressions = judged ? [...Object.keys(MEASURES).filter((m) => ratio(m) !== null && ratio(m) > cfg.health.threshold), ...Object.keys(QUALITY).filter(worse)] : []
      const expected = new Map()
      // A proposal names the table its dollars were expected at; one that names none, or an earlier one, is read at
      // today's prices by the factor of the builds it was set against.
      const written = writtenToday(before)
      for (const p of theirs) {
        const factor = tableOf(cfg.prices, p.prices) === cfg.prices ? 1 : written
        for (const e of p.expectations || []) {
          if (e.size !== size || !Object.hasOwn(MEASURES, e.measure)) continue
          const y = expected.get(e.measure) || { measure: e.measure, expected: 0, proposals: [] }
          y.expected = round(y.expected + (e.measure === 'dollars' ? e.change * factor : e.change), 2)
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
  return { changes: out, fit }
}

// Each recent loop change as text, one line per window of builds (A4): the changes whose window holds the same builds
// on each side read the same numbers, so each window is written once, the changes sharing it named once; each
// regression with both sides, and each expectation of a change against what was measured.
const othersText = (x) => {
  const kinds = Object.entries(x.quality.others || {})
  return kinds.length ? `; other reviewers' findings, apart: ${kinds.map(([k, v]) => `${k} ${v.before ?? 'unknown'} a build before, ${v.after ?? 'unknown'} after`).join('; ')}` : ''
}
const nameOf = (c) => `${c.commit.slice(0, 12)} (${c.stories.join(', ') || 'no story'}${c.proposals.length ? `; ${c.proposals.join(', ')}` : ''})`
const changesText = (changes, shown, least) => {
  const groups = new Map()
  for (const c of changes.filter((x) => shown.includes(x.commit))) {
    for (const [key, x] of Object.entries(c.sizes)) {
      const id = `${key}\0${x.after.stories.join(',')}\0${x.before.stories.join(',')}`
      const g = groups.get(id) || { key, x, changes: [] }
      g.changes.push(c)
      groups.set(id, g)
    }
  }
  const lines = []
  for (const { key, x, changes: set } of groups.values()) {
    // The set a regression points at: the changes of the window, and those whose windows share a build with theirs.
    const linked = changes.filter((d) => set.includes(d) || set.some((c) => c.shared.includes(d.commit)))
    const names = `${set.length > 1 ? 'loop changes' : 'loop change'} ${set.map(nameOf).join(', ')}`
    const head = `${key}: ${x.after.builds} build${x.after.builds === 1 ? '' : 's'} on ${names}, ${x.before.builds} before`
    if (x.verdict === 'too early') {
      lines.push(`${head}: too early, each side needs ${least} (on it: ${x.after.stories.join(', ')}; before: ${x.before.stories.join(', ') || 'none'})`)
      continue
    }
    const both = (m) =>
      Object.hasOwn(QUALITY, m)
        ? `${QUALITY[m].name} ${x.quality[m].before ?? 'unknown'} a build before, ${x.quality[m].after ?? 'unknown'} after`
        : m === 'dollars'
          ? `dollars ${money(x.before.dollars)} before, ${money(x.after.dollars)} after${x.before.per_predicted !== null && x.after.per_predicted !== null ? ` (${x.before.per_predicted} and ${x.after.per_predicted} of what their lines predict)` : ''}`
          : `build minutes ${x.before[m]} min before, ${x.after[m]} min after`
    lines.push(
      x.regressions.length
        ? `${head}: regression in ${x.regressions.map(both).join('; ')}${linked.length > 1 && linked.some((d) => d.stories.length) ? `: it points at the set ${linked.flatMap((d) => d.stories).join(', ')}` : ''}: fixed forward, as David decides`
        : `${head}: held (${[...Object.keys(MEASURES), ...Object.keys(QUALITY)].map(both).join('; ')})${othersText(x)}`,
    )
    for (const c of set) {
      for (const e of c.sizes[key].expectations) lines.push(`  ${key} ${e.measure} of ${nameOf(c)}: expected ${signed(e.measure, e.expected)} (${e.proposals.join(', ')}), measured ${signed(e.measure, e.measured)}`)
    }
  }
  return lines
}

// The misses that repeat, from each report's forecast, named once one repeats in the config's number of builds: each
// declared risk and size the general reviewer's re-rating from the code set lower (over) or higher (under) (D-007).
// Naming them changes nothing in the loop: whatever they point at is a proposal. A risk trigger a brief predicted, in
// the reports from before stories declared their calls, is no measure (ST80).
const missesOf = (cfg, builds) => {
  const repeat = cfg.retro.misses?.repeat || 2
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
    if (f?.predicted && 'declared' in f.predicted) {
      const by = f.predicted.declared && f.rerated?.level ? LEVELS.indexOf(f.predicted.declared) - LEVELS.indexOf(f.rerated.level) : 0
      if (by) moved('risk', f.predicted.declared, by > 0 ? 'over' : 'under', r.story)
    }
  }
  const repeats = (m) => m.over.length >= repeat || m.under.length >= repeat
  return { repeat, declared: [...declared.values()].filter(repeats) }
}
const missesText = (m) => {
  const lines = []
  for (const x of m.declared || []) {
    for (const way of ['over', 'under']) {
      if (x[way].length >= m.repeat) {
        lines.push(`miss: the declared ${x.call} ${x.declared} was re-rated ${way === 'over' ? 'lower' : 'higher'} from the code in ${x[way].length} builds (${x[way].join(', ')})`)
      }
    }
  }
  return lines.length ? lines : ['misses: none that repeat']
}

// What each reviewer's first read of a story and its later ones cost and raised, over the builds whose reports keep each
// read, the others named; and the gates' checks' share of the builds' own minutes, over those that recorded both.
const readsOf = (root, cfg, all) => {
  const kinds = new Map()
  const not_measured = []
  const none = () => ({ reads: 0, dollars: 0, severities: {} })
  for (const r of all) {
    if (!Array.isArray(r.review?.reads)) {
      not_measured.push(r.story)
      continue
    }
    for (const v of r.review.reads) {
      const x = kinds.get(v.kind) || { kind: v.kind, first: none(), later: none() }
      const into = v.read === 1 ? x.first : x.later
      into.reads += 1
      into.dollars = round(into.dollars + (v.dollars || 0), 4)
      for (const [k, n] of Object.entries(v.severities || {})) into.severities[k] = (into.severities[k] || 0) + n
      kinds.set(v.kind, x)
    }
  }
  const timed = all
    .map((r) => ({ of: buildMinutesOf(root, cfg, r), seconds: (Array.isArray(r.suite) ? r.suite : []).map((x) => x.wall_seconds).filter(Number.isFinite) }))
    .filter((x) => x.of > 0 && x.seconds.length)
  const [minutes, of] = [timed.reduce((n, x) => n + x.seconds.reduce((a, b) => a + b, 0) / 60, 0), timed.reduce((n, x) => n + x.of, 0)]
  return {
    reviewers: [...kinds.values()].sort((a, b) => b.first.dollars + b.later.dollars - a.first.dollars - a.later.dollars),
    not_measured,
    full_checks: { builds: timed.length, minutes: round(minutes, 1), of: round(of, 1), share: of ? round(minutes / of, 3) : null },
  }
}
// The rounds of the builds that keep them (D-069): how many a build took, and those after the second summed by what caused
// each, one with two causes counted under both.
const roundsOver = (all) => {
  const kept = all.filter((x) => Array.isArray(x.rounds) && x.rounds.length)
  const later = kept.flatMap((x) => x.rounds.slice(2))
  const causes = {}
  for (const c of later.flatMap((x) => x.causes || [])) causes[c] = (causes[c] || 0) + 1
  return { builds: kept.length, rounds: kept.reduce((n, x) => n + x.rounds.length, 0), later: later.length, causes: Object.fromEntries(Object.entries(causes).sort((a, b) => b[1] - a[1])) }
}
// The proposals that wait for a decision, by the saving a build each expects, the largest first: in dollars, then in
// minutes, each the most any size it names saves.
const openByWorth = (list) => {
  const saves = (p, measure) => Math.max(0, ...(p.expectations || []).filter((e) => e.measure === measure).map((e) => -e.change))
  return list
    .filter((p) => p.state === 'open')
    .map((p) => ({ id: p.id, title: p.title, dollars: saves(p, 'dollars'), minutes: saves(p, 'minutes') }))
    .sort((a, b) => b.dollars - a.dollars || b.minutes - a.minutes)
}
const openText = (p) =>
  `open proposal ${p.id}: ${p.title}: ${[...(p.dollars ? [`${money(p.dollars)}`] : []), ...(p.minutes ? [`${p.minutes} min`] : [])].join(' and ') || 'no saving'} expected a build`

// Given `found`, the reports it reads in place of every worktree's: the report runs the measures over its own build.
export const tallyOf = (root, cfg, found = null) => {
  // The builds: landed stories alone, never a stopped run or a change to the specs alone; health, the baselines, the
  // judge and the models' verdict count those that ran on the configured model (all, last), and where the
  // work went counts every landed build (lastLanded).
  const passedOver = []
  const { landed: every, all, apart, trials: inTrials, specs: allSpecRuns } = builds(root, cfg, found || reports(root, cfg, passedOver))
  // The specs-only runs measured wrongly (the config's specRuns.leftOut) stay as they were written and count nowhere.
  const leftOut = new Map((cfg.specRuns?.leftOut || []).map((x) => [x.story, x.why]))
  const specRuns = allSpecRuns.filter((r) => !leftOut.has(r.story))
  const last = all.slice(-(cfg.health.last || 20))
  const lastLanded = every.slice(-(cfg.health.last || 20))
  // Dollars against lines over the counted builds (P48): health and the judge read dollars against what lines predict.
  const fit = fitOf(all)
  // Health by window, a size and a declared risk (P40), against the window's own baseline; a provisional one is named
  // and never crossed. Minutes are the build's own, its CI wait aside (P22); dollars cross on what the builds' lines
  // predict when the window's builds and its baseline's measured them, raw when not (P48).
  const health = {}
  for (const r of last) {
    const key = windowOf(r)
    if (!key) continue
    ;(health[key] = health[key] || []).push(r)
  }
  const crossed = []
  const perOf = (rs) => {
    const xs = rs.filter((r) => !unpricedOf(r)).map((r) => perPredicted(fit, r))
    return xs.length && xs.every(Number.isFinite) ? median(xs) : null
  }
  for (const [key, rs] of Object.entries(health)) {
    const dollars = median(rs.map((r) => r.usage?.dollars))
    const minutes = median(rs.map((r) => buildMinutesOf(root, cfg, r)))
    const baseline = baselineOf(cfg, key, all, root)
    const baseRuns = all.filter((r) => (baseline?.builds || []).includes(r.story))
    const per = { builds: perOf(rs), baseline: baseRuns.length === (baseline?.builds || []).length ? perOf(baseRuns) : null }
    const ratio = baseline
      ? {
          dollars: per.builds !== null && per.baseline ? per.builds / per.baseline : dollars / baseline.dollars,
          raw_dollars: dollars / baseline.dollars,
          minutes: minutes / baseline.minutes,
          by_lines: per.builds !== null && Boolean(per.baseline),
        }
      : null
    // A median of a few builds says little of the loop: too early to say is never past the baseline.
    const early = rs.length < (cfg.health.least || 1)
    health[key] = { runs: rs.length, ...(early ? { early } : {}), dollars, minutes, baseline, ratio, per_predicted: per.builds === null ? null : round(per.builds) }
    if (ratio && !baseline.provisional) {
      for (const measure of ['dollars', 'minutes']) {
        if (!early && ratio[measure] > cfg.health.threshold) {
          crossed.push({ size: key, measure, value: health[key][measure], baseline: baseline[measure], threshold: cfg.health.threshold, ...(measure === 'dollars' && ratio.by_lines ? { by_lines: round(ratio.dollars) } : {}) })
        }
      }
    }
  }
  const parts = Object.entries(health)
    .sort()
    .map(([key, h]) => {
      const which = h.baseline?.provisional ? 'provisional baseline' : 'baseline'
      const lines = h.ratio?.by_lines ? `; against its lines ${pct(h.ratio.dollars)}` : ''
      const d = h.dollars === null ? 'no dollars' : `${money(h.dollars)}${h.ratio ? ` (${which} ${money(h.baseline.dollars)}, ${pct(h.ratio.raw_dollars)}${lines})` : ''}`
      const m = h.minutes === null ? 'no minutes' : `${round(h.minutes, 1)} build min${h.ratio ? ` (${which} ${h.baseline.minutes}, ${pct(h.ratio.minutes)})` : ''}`
      return `${key} ${h.runs} run${h.runs === 1 ? '' : 's'} ${d}, ${m}${h.early ? `: too early to say, fewer than ${cfg.health.least}` : ''}`
    })
  const line = `loop health over the last ${last.length} runs: ${parts.join('; ') || 'no runs'}; crossed: ${crossed.map((c) => `${c.size} ${c.measure}`).join(', ') || 'none'}`
  // Each window's baseline: the config's (a decision taken at a date, from the builds the tally then counted, AC56), or
  // the window's own first builds.
  const windows = [...new Set([...Object.keys(health), ...Object.keys(cfg.health.baseline)])].sort()
  const baselines = windows
    .map((key) => ({ size: key, ...(baselineOf(cfg, key, all, root) || {}) }))
    .filter((b) => Number.isFinite(b.dollars))
    .map((b) => {
      // A settled entry names the decision that set it.
      const by = b.decision ? `, set by ${b.decision}` : ''
      const tallied = b.commit ? ` by the tally at ${String(b.commit).slice(0, 12)}` : ''
      const where = b.at ? `, recorded ${b.at}${tallied}${by}, from ${(b.builds || []).join(', ') || 'no builds'}` : b.from ? `, from ${b.from}` : ''
      const measured = b.measured ? `, ${money(b.measured.dollars)} at the prices of ${b.measured.prices}` : ''
      return { ...b, text: `baseline ${b.size}: ${money(b.dollars)}${measured} and ${b.minutes} min${b.provisional ? ', provisional' : ''}${where}` }
    })
  // CI and the full check beside each landed build, and CI's health (AC73).
  const ciBuilds = every.map(ciBuildOf)
  const ci = { builds: ciBuilds.slice(-(cfg.health.last || 20)), ...ciHealthOf(cfg, ciBuilds) }
  // The test suites' speed, over every landed build that measured its tests.
  const measuredSpeed = every.map(speedBuildOf).filter(Boolean)
  const speed = { ...speedHealthOf(cfg, measuredSpeed), ...speedTallyOf(cfg, measuredSpeed, every) }

  // Where each role's work went, by dollars and by kind of token, and how much of it read facts a script could give:
  // every read, the shell's included, of the runs whose transcripts are here; the others are named as not measured, never
  // given their report's count, which holds none of the shell's.
  const roles = new Map()
  const shell = new Map()
  // How the builder waited, by the size its build declared: the seconds its sleeps slept and the commands its shell moved to
  // the background, read from its transcript.
  const waits = { builds: 0, not_measured: [], sleeps: 0, sleep_seconds: 0, asked: 0, background: 0, by_size: {} }
  for (const r of lastLanded) {
    const seen = transcriptsOf(r)
    for (const [role, v] of Object.entries(r.usage?.roles || {})) {
      const x = roles.get(role) || {
        role,
        dollars: 0,
        tokens: 0,
        turns: 0,
        tools: {},
        builds: 0,
        reads: { calls: null, shell: null, from_transcripts: 0, not_measured: [] },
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
      if (calls) {
        const shellReads0 = calls.filter((c) => c.command !== null && shellReads(shellKind(c.command), c.command)).length
        x.reads.shell += shellReads0
        x.reads.calls += shellReads0 + calls.filter((c) => FACT_TOOLS.has(c.name)).length
        x.reads.from_transcripts += 1
      } else {
        x.reads.not_measured.push(r.story)
        if (role === 'builder') waits.not_measured.push(r.story)
      }
      if (role === 'builder' && calls) {
        const mine = (waits.by_size[sizeOf(r) || 'none'] = waits.by_size[sizeOf(r) || 'none'] || { builds: 0, sleeps: 0, sleep_seconds: 0, asked: 0, background: 0 })
        mine.builds += 1
        waits.builds += 1
        for (const c of calls.filter((c) => c.command !== null)) {
          const slept = sleepSeconds(c.command)
          const wait = { sleeps: shellKind(c.command) === 'sleep' ? 1 : 0, sleep_seconds: slept, asked: c.asked ? 1 : 0, background: c.background ? 1 : 0 }
          for (const [k, n] of Object.entries(wait)) {
            mine[k] += n
            waits[k] += n
          }
        }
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
      return { ...x, dollars: round(x.dollars), by_kind: Object.fromEntries(KINDS.map((k) => [k, round(x.by_kind[k], 4)])), calls }
    })
    .sort((a, b) => b.dollars - a.dollars)
  const shellKinds = [...shell.values()]
    .map((k) => ({ ...k, carried_dollars: round(k.carried_dollars, 4) }))
    .sort((a, b) => b.carried_tokens - a.carried_tokens || b.calls - a.calls)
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

  // Each story's spec weight: its done check's length and its tests against its code, as its report measured them.
  const specs = lastLanded.map((r) => {
    const measured = r.size?.code !== undefined ? { code: r.size.code, tests: r.size.tests } : null
    // A story that reshapes the tests alone has its test lines measured as its code: it has no ratio, not one of 0.
    return {
      story: r.story,
      done_check_chars: r.spec?.done_check_chars ?? null,
      tests_per_code: measured?.code && !r.size?.tests_only ? round(measured.tests / measured.code, 3) : null,
      measured,
      gaps: (r.spec?.gaps || []).length,
    }
  })

  // Every proposal with its state, so the next retro never proposes again what David dropped or took.
  const list = listOf(root, cfg).proposals
  const defects = defectsOf(root, cfg)
  const { changes } = loopChanges(root, cfg, all, list, defects)
  const misses = missesOf(cfg, every)
  const reads = readsOf(root, cfg, lastLanded)
  const rounds = roundsOver(lastLanded)
  const nowAndThen = nowAndThenOver(every)
  const states = { open: 0, accepted: 0, dropped: 0 }
  for (const p of list) states[p.state] = (states[p.state] || 0) + 1

  // When the retro is due: every so many landed builds since the last retro (the config's `retro.every`), or a threshold newly crossed.
  // The last retro is the latest held on any machine, and a build counts by when it landed: a clone learns of another's
  // builds and retros in any order, so a count kept at the retro would tell nothing.
  const retros = retrosOf(root, cfg)
  const lastRetro = retros[retros.length - 1] || { crossed: [] }
  const landed = every.length
  const later = lastRetro.at ? every.filter((r) => landedAt(r) > Date.parse(lastRetro.at)) : every
  const since = later.length
  const noted = later.flatMap((r) => (r.review?.noted || []).map((f) => ({ story: r.story, ...f })))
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
  const measures = measuresOf(cfg, { retros, every })
  // The declared model trials (D-030): each with its builds, set against the counted builds of their windows.
  const modelTrials = (cfg.models?.trials || []).map((t) => {
    const theirs = inTrials[t.name] || []
    const of = Number.isFinite(t.builds) ? t.builds : Array.isArray(t.stories) ? t.stories.length : null
    return {
      name: t.name,
      role: t.role,
      model: t.model,
      effort: t.effort || null,
      ...(Array.isArray(t.risks) ? { risks: t.risks } : {}),
      of,
      ...(t.beside ? pairView(root, cfg, t, pairOf(root, cfg, t, every, { defects })) : verdictOf(root, cfg, t, theirs, of, all, defects)),
      ...(t.ended ? { decided: t.ended.at } : {}),
      builds: theirs.map((r) => {
        const base = baselineOf(cfg, windowOf(r), all, root)
        return { story: r.story, window: windowOf(r), dollars: r.usage?.dollars ?? null, minutes: buildMinutesOf(root, cfg, r), findings: r.review?.findings ?? null, severe: severeOf(r), baseline: base ? { dollars: base.dollars, minutes: base.minutes, provisional: Boolean(base.provisional) } : null }
      }),
    }
  })
  // The runs of a change to the specs alone, apart from the builds (P46): each with its dollars and minutes by role.
  const specRunsOf = specRuns.map((r) => ({
    story: r.story,
    status: r.status,
    dollars: r.usage?.dollars ?? null,
    minutes: r.usage?.minutes ?? null,
    roles: Object.fromEntries(Object.entries(r.usage?.roles || {}).map(([k, v]) => [k, round(v.dollars || 0)])),
  }))
  // The builds whose builder's context was compacted, beside their dollars and the findings recorded after (P41).
  const compacted = lastLanded.filter((r) => (r.compactions || []).length).map((r) => ({ story: r.story, dollars: r.usage?.dollars ?? null, compactions: r.compactions }))
  // What the builder's tool results cost to carry, by tool and by step, summed over the builds that recorded it (D-030).
  const carry = { builds: 0, dollars: 0, by_tool: {}, by_step: {} }
  for (const r of lastLanded.filter((x) => x.carry)) {
    carry.builds += 1
    carry.dollars += r.carry.dollars || 0
    for (const key of ['by_tool', 'by_step']) {
      for (const [k, v] of Object.entries(r.carry[key] || {})) {
        const x = (carry[key][k] = carry[key][k] || { calls: 0, tokens: 0, carried: 0, dollars: 0 })
        x.calls += v.calls || 0
        x.tokens += v.tokens || 0
        x.carried += v.carried || 0
        x.dollars += v.dollars || 0
      }
    }
  }
  // The builder's own requests by loop step, summed by size over the builds that recorded them; the others named.
  const steps = { by_size: {}, not_measured: [] }
  for (const r of lastLanded) {
    if (!r.steps || typeof r.steps !== 'object') {
      steps.not_measured.push(r.story)
      continue
    }
    const size = (steps.by_size[sizeOf(r) || 'unsized'] = steps.by_size[sizeOf(r) || 'unsized'] || { builds: 0, steps: {} })
    size.builds += 1
    for (const [name, v] of Object.entries(r.steps)) {
      const x = (size.steps[name] = size.steps[name] || { requests: 0, dollars: 0, by_kind: zero(), context: 0, findings: 0 })
      x.requests += v.requests || 0
      x.dollars += v.dollars || 0
      if (v.by_kind) add(x.by_kind, { ...zero(), ...v.by_kind })
      x.context += (v.context_mean || 0) * (v.requests || 0)
      x.findings += v.findings || 0
    }
  }
  for (const size of Object.values(steps.by_size)) {
    size.steps = Object.fromEntries(
      Object.entries(size.steps).map(([name, { context, ...x }]) => [name, { ...x, dollars: round(x.dollars, 4), by_kind: Object.fromEntries(KINDS.map((k) => [k, round(x.by_kind[k], 6)])), context_mean: x.requests ? Math.round(context / x.requests) : null }]),
    )
  }
  return {
    measures,
    undeclared: PRINTED.filter((key) => !measures.some((m) => m.key === key)),
    runs: last.length,
    landed,
    health,
    crossed,
    line,
    unpriced: [...every, ...specRuns].filter(unpricedOf).map((r) => ({ story: r.story, models: r.usage.unpriced, lacking: r.usage.unpriced.filter((m) => !priceOf(cfg.prices, m)) })),
    baselines,
    ci,
    speed,
    passed_over: passedOver.map((p) => ({ file: p.file, why: p.why })),
    apart: apart.map((r) => ({ story: r.story, at: r.at, split: ranOf(cfg, r).split, from: ranOf(cfg, r).from, briefed: r.models?.builder?.model || null })),
    fit,
    model_trials: modelTrials,
    spec_runs: specRunsOf,
    idle_not_read: last.filter((r) => (buildMinutesOf(root, cfg, r), r.idle_not_read)).map((r) => r.story),
    spec_runs_left_out: allSpecRuns.filter((r) => leftOut.has(r.story)).map((r) => ({ story: r.story, dollars: r.usage?.dollars ?? null, minutes: r.usage?.minutes ?? null, why: leftOut.get(r.story) })),
    compacted,
    carry: { ...carry, dollars: round(carry.dollars, 2) },
    steps,
    reads,
    rounds,
    now_and_then: nowAndThen,
    long_files: longFilesOf(root, cfg, retros),
    noted,
    roles: ranked,
    shell: shellKinds,
    waits: { ...waits, sleep_seconds: round(waits.sleep_seconds, 1), by_size: Object.fromEntries(SIZES.filter((k) => waits.by_size[k]).concat(Object.keys(waits.by_size).filter((k) => !SIZES.includes(k))).map((k) => [k, { ...waits.by_size[k], sleep_seconds: round(waits.by_size[k].sleep_seconds, 1) }])) },
    models,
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

// The runs a measure read from transcripts could not be taken of: theirs are on the machine that ran them.
const notHere = (stories) => (stories.length ? `, not measured in ${stories.join(', ')} (no transcripts on this machine)` : '')
// What the tally prints, a measure's lines under its key (the config's measures, ST80), each key's lines from the tally
// and the config.
// Why a run has no dollars: its models have no price, or they do and its tokens were kept as one count.
const unpricedText = ({ unpriced }) => {
  const told = (runs, key) => runs.map((u) => `${u.story} (${u[key].join(', ')})`).join('; ')
  const [none, mixed] = [unpriced.filter((u) => u.lacking.length), unpriced.filter((u) => !u.lacking.length)]
  return [
    ...(none.length ? [`no price for the models of ${told(none, 'lacking')}: in no median of dollars until the config's prices hold them`] : []),
    ...(mixed.length ? [`an agent's tokens not told apart by the models it ran on, in ${told(mixed, 'models')}: in no median of dollars`] : []),
  ]
}
// The builds whose minutes may hold hours in which nothing ran.
const idleText = ({ idle_not_read: xs }) => (xs.length ? [`build minutes that may hold hours in which nothing ran, ended at the merge alone: ${xs.join(', ')} (no transcripts on this machine)`] : [])
const LINES = {
  health: (t, cfg) => [t.line, ...unpricedText(t), ...idleText(t), ...t.baselines.map((b) => b.text), `retro ${t.retro.due ? 'due' : 'not due'}: ${t.retro.why}`],
  ci: (t, cfg) => [t.ci.line, t.ci.baseline_text, ...t.ci.builds.filter((b) => b.recorded).slice(-5).map(ciBuildText)],
  phases: (t, cfg) => t.ci.builds.filter((b) => b.recorded || b.phases).slice(-5).map((b) => `check ${b.story}: phases ${(b.phases || []).map((p) => `${p.name} ${p.seconds} s${Number.isFinite(p.cpu) ? ` (${p.cpu} CPU s)` : ''}`).join(', ') || 'not recorded'}`),
  speed: (t, cfg) => [
    t.speed.line,
    ...Object.entries(t.speed.costliest.local).map(([suite, xs]) => `costliest ${suite} tests by local CPU: ${xs.map((x) => `${x.name} ${x.cpu} s`).join(', ')}`),
    ...Object.entries(t.speed.costliest.ci).map(([kind, xs]) => `costliest tests on CI's ${kind}, by wall: ${xs.map((x) => `${x.name} ${x.seconds} s`).join(', ')}`),
    ...t.speed.added.map((a) => `${a.story} added: ${a.tests.map((x) => `${x.suite} ${x.name} ${x.cpu ?? '?'} CPU s`).join(', ')}`),
  ],
  passed_over: (t, cfg) => passedOverText(t),
  roles: (t, cfg) => t.roles.map(
    (r) =>
      `role ${r.role}: ${money(r.dollars)} (cache writes ${money(r.by_kind.cache_write)}, cache reads ${money(r.by_kind.cache_read)}, input ${money(r.by_kind.input)}, output ${money(r.by_kind.output)}), ` +
      `${r.turns} turns, ${r.calls} tool calls, ${r.reads.from_transcripts ? `${r.reads.calls} reads (${r.reads.shell} through the shell)` : 'no reads measured'}${notHere(r.reads.not_measured)}`,
  ),
  shell: (t, cfg) => [
    ...t.shell.slice(0, 8).map((k) => `builder's shell ${k.kind}${k.read ? ' (reads)' : ''}: ${k.calls} calls, ${grouped(k.output_tokens)} tokens out, ${grouped(k.carried_tokens)} carried into later turns (${money(k.carried_dollars)})`),
    ...(t.waits.builds
      ? [
          `builder's shell waits: ${t.waits.sleeps} sleeps for ${grouped(t.waits.sleep_seconds)} s, ${t.waits.background} moved to the background, ${t.waits.asked} asked to run there, over ${t.waits.builds} build${t.waits.builds === 1 ? '' : 's'}`,
          ...Object.entries(t.waits.by_size).map(([size, x]) => `builder's shell waits ${size}: ${x.builds} build${x.builds === 1 ? '' : 's'}, ${x.sleeps} sleeps for ${grouped(x.sleep_seconds)} s, ${x.background} moved to the background, ${x.asked} asked to run there`),
        ]
      : []),
    ...(t.waits.not_measured.length ? [`builder's shell${notHere(t.waits.not_measured)}`] : []),
  ],
  models: (t, cfg) => t.models.map((m) => {
    const at = (model, effort) => `${model}${effort ? ` at ${effort}` : ''}`
    return `model of ${m.role}: ${at(m.from, m.effort.from)} -> ${at(m.to, m.effort.to)}: ${m.verdict} (${m.before.builds} before, ${m.after.builds} after)`
  }),
  apart: (t, cfg) => t.apart.length ? [apartText(t.apart, cfg)] : [],
  forecast: (t, cfg) => missesText(t.misses),
  judge: (t, cfg) => [
    ...changesText(t.changes, t.shown, cfg.retro.judge.least),
    ...(t.defects.length ? [`defects found in landed code: ${t.defects.slice(-10).map((d) => `${d.fixes} (fixed by ${d.commit.slice(0, 12)}${d.story ? ` in ${d.story}` : ''})`).join(', ')}`] : []),
  ],
  fit: (t, cfg) => [
    t.fit
      ? `dollars against lines: $${round(t.fit.a)} + $${round(t.fit.b * 100)} per 100 lines over ${t.fit.builds} counted builds (r = ${t.fit.r ?? 'unknown'}): health and the judge read dollars against it where lines were measured`
      : 'dollars against lines: fewer than three counted builds measured their lines',
  ],
  model_trials: (t, cfg) =>
    t.model_trials.length
      ? t.model_trials.flatMap((m) =>
          m.beside
            ? pairText(m)
            : `model trial ${m.name} (${m.role} on ${m.model}${effortText(m.effort)}${m.risks ? `, ${m.risks.join(' and ')} risk` : ''}): ${m.builds.length}${m.of && !m.decided ? ` of ${m.of}` : ''} builds${m.builds.length ? `: ${m.builds.map((b) => `${b.story} (${b.window}) ${money(b.dollars)}, ${b.minutes} build min, ${b.findings ?? 'no'} findings${b.baseline ? ` against ${money(b.baseline.dollars)} and ${b.baseline.minutes} min${b.baseline.provisional ? ', provisional' : ''}` : ''}`).join('; ')}` : ''}${verdictText(m, cfg)}`,
        )
      : ['model trials: none declared'],
  spec_runs: (t, cfg) => {
    const rs = t.spec_runs.filter((r) => Number.isFinite(r.dollars))
    const without = t.spec_runs_left_out.map((r) => `left out of the specs' cost: ${r.story} (${money(r.dollars)}, ${r.minutes} min): ${r.why}`)
    if (!rs.length) return ['changes to the specs alone: none reported', ...without]
    const roles = [...new Set(rs.flatMap((r) => Object.keys(r.roles)))].sort()
    return [
      `changes to the specs alone, apart from the builds: ${rs.length} runs, ${money(rs.reduce((n, r) => n + r.dollars, 0))} and ${round(rs.reduce((n, r) => n + (r.minutes || 0), 0), 1)} min in all, a median ${money(median(rs.map((r) => r.dollars)))} and ${round(median(rs.map((r) => r.minutes)), 1)} min; by role: ${roles.map((k) => `${k} ${money(rs.reduce((n, r) => n + (r.roles[k] || 0), 0))}`).join(', ')}`,
      ...rs.slice(-5).map((r) => `specs ${r.story} ${r.status}: ${money(r.dollars)}, ${r.minutes} min (${Object.entries(r.roles).map(([k, v]) => `${k} ${money(v)}`).join(', ')})`),
      ...without,
    ]
  },
  compactions: (t, cfg) =>
    t.compacted.length
      ? t.compacted.map((b) => `compacted ${b.story} (${money(b.dollars)}): ${b.compactions.map((c) => `at ${c.step}, ${grouped(c.pre_tokens ?? 0)} tokens to ${grouped(c.context_after ?? 0)}, ${c.requests_after} requests and ${grouped(c.cache_read_after)} cache reads after, ${c.findings_after ?? 0} findings recorded after`).join('; ')}`)
      : ['compactions: no counted build recorded one'],
  carry: (t, cfg) => {
    if (!t.carry.builds) return ['carry: no build recorded it yet']
    const top = (o) => Object.entries(o).sort((a, b) => b[1].dollars - a[1].dollars).slice(0, 6).map(([k, v]) => `${k} ${money(v.dollars)} (${v.calls} calls, ${grouped(v.tokens)} tokens carried ${grouped(v.carried)})`).join(', ')
    return [`carry over ${t.carry.builds} build${t.carry.builds === 1 ? '' : 's'}: ${money(t.carry.dollars)} to write the builder's tool results and read them again in every later request`, `carry by tool: ${top(t.carry.by_tool)}`, `carry by step: ${top(t.carry.by_step)}`]
  },
  steps: (t) => {
    const sizes = Object.entries(t.steps.by_size)
    const missing = t.steps.not_measured.length ? [`steps: ${t.steps.not_measured.length} build${t.steps.not_measured.length === 1 ? '' : 's'} not measured (a report with no steps: from before they were recorded, or a run with no transcript; or one written while its builder's model had no price): ${t.steps.not_measured.join(', ')}`] : []
    if (!sizes.length) return t.steps.not_measured.length ? missing : ['steps: no build recorded them yet']
    return [
      ...sizes.map(
        ([size, v]) =>
          `steps ${size} (${v.builds} build${v.builds === 1 ? '' : 's'}): ${Object.entries(v.steps)
            .map(([name, x]) => `${name} ${grouped(x.requests)} requests ${money(x.dollars)} (${KINDS.map((k) => `${k.replace('_', ' ')} ${money(x.by_kind[k])}`).join(', ')}), mean context ${grouped(x.context_mean ?? 0)}, ${x.findings} findings answered`)
            .join('; ')}`,
      ),
      ...missing,
    ]
  },
  rounds: ({ rounds: x }) => [
    x.builds
      ? `rounds: ${x.rounds} over ${x.builds} ${x.builds === 1 ? 'build' : 'builds'}; rounds after the second: ${x.later}${x.later ? `, by cause: ${Object.entries(x.causes).map(([cause, n]) => `${cause} ${n}`).join(', ')}` : ''}`
      : 'rounds: no build recorded them yet',
  ],
  now_and_then: ({ now_and_then: xs }) => (xs.length ? xs.map((x) => `fails now and then: ${x.test}, in ${x.builds.join(', ')}`) : ['fails now and then: no test, in the builds that kept it']),
  long_files: (t) => longFilesText(t.long_files),
  reads: (t) => {
    const told = (x) => (x.reads ? `${x.reads} reads, ${money(x.dollars)}, ${SEVERITIES.filter((k) => x.severities[k]).map((k) => `${x.severities[k]} ${k}`).join(', ') || 'no finding'}` : 'none')
    const f = t.reads.full_checks
    return [
      ...t.reads.reviewers.map((r) => `reads ${r.kind}: first ${told(r.first)}; later ${told(r.later)}`),
      ...(t.reads.not_measured.length ? [`reads: not measured in ${t.reads.not_measured.join(', ')} (a report from before they were kept)`] : []),
      f.builds ? `checks: ${f.minutes} of ${f.of} build min over ${f.builds} build${f.builds === 1 ? '' : 's'}, ${Math.round(f.share * 100)}%` : 'checks: no build recorded their minutes yet',
    ]
  },
  proposals: (t, cfg) => [`proposals: ${t.states.open} open, ${t.states.accepted} accepted, ${t.states.dropped} dropped (${t.retro.proposals})`],
}
// The keys the tally can print, which the loop's tests hold to the config, so a measure printed with no decision is
// refused there: derived from what prints, never a copy of it.
export const PRINTED = Object.keys(LINES)
const linesOf = (t, cfg) => Object.fromEntries(PRINTED.map((key) => [key, LINES[key](t, cfg)]))

// Each measure the config declares, with whether it is past the point at which it retires (its `retires.rule`): the
// a measure set to retire at a retro once one is held after the story it names landed.
const measuresOf = (cfg, { retros, every }) =>
  (cfg.measures?.list || []).map((m) => {
    const r = m.retires || null
    const after = r?.after ? every.find((b) => b.story === r.after) : null
    const due = !r
      ? false
      : r.rule === 'retro'
        ? Boolean(after) && retros.some((x) => Date.parse(x.at) > landedAt(after))
        : false
    return { key: m.key, measure: m.measure, decision: m.decision, retires: r?.when || null, due, from: m.from || null }
  })

// The measures of the loop that runs this, each its lines over the reports given (a landed build's own, as its report
// runs them): a story that adds a measure shows it on its own build once it has landed.
export const measuresOver = (root, cfg, found) => linesOf(tallyOf(root, cfg, found.map((r) => reportToday(cfg.prices, r) || r)), cfg)

export const tally = async () => {
  const root = top()
  const cfg = config()
  const shared = readRecords(root, cfg)
  const t = { ...tallyOf(root, cfg), records: shared.data }
  const lines = linesOf(t, cfg)
  // Each decision once, in the order the config first names it, its measures' lines under it; then what no entry
  // declares a decision for.
  const decisions = [...new Set(t.measures.map((m) => m.decision))]
  const text = [
    ...decisions.flatMap((decision) => {
      const body = t.measures
        .filter((m) => m.decision === decision)
        .flatMap((m) => [...(lines[m.key] || []), ...(m.due ? [`due for deletion: ${m.measure}, past its retirement (${m.retires})`] : [])])
      return body.length ? [`== ${decision}`, ...body] : []
    }),
    ...(t.undeclared.some((k) => (lines[k] || []).length) ? ['== no decision declared', ...t.undeclared.flatMap((k) => lines[k] || [])] : []),
    ...(shared.text ? [shared.text] : []),
  ].join('\n')
  return { data: t, text }
}

// A build's CI, as the tally sets it beside its dollars and minutes.
const ciBuildText = (b) =>
  `CI ${b.story}: run ${b.run} s${b.cold ? ' (cold cache)' : ''}${b.longest ? `, longest ${b.longest.name} ${b.longest.seconds} s` : ''}; jobs: ${b.jobs.map((j) => `${j.name} ${j.seconds} s`).join(', ') || 'none'}`

// The builds kept apart, each with its split.
const apartText = (apart, cfg) =>
  `kept apart, off the builder's configured model (${cfg.models.builder.model}) and counted in no declared trial: ${apart.map((a) => `${a.story} (${splitText(a.split)})`).join('; ')}`

// The reports in a shape the tally no longer reads, each named with why (EP16's AC109).
const passedOverText = (t) => (t.passed_over.length ? [`passed over, in a shape from before: ${t.passed_over.map((p) => `${p.file} (${p.why})`).join('; ')}`] : [])

export const health = async () => {
  const root = top()
  const shared = readRecords(root, config())
  const t = tallyOf(root, config())
  const open = openByWorth(t.proposals)
  const text = [
    t.line,
    ...unpricedText(t),
    ...idleText(t),
    ...t.baselines.map((b) => b.text),
    t.ci.line,
    t.ci.baseline_text,
    t.speed.line,
    ...t.model_trials.filter((m) => m.beside && !m.decided).flatMap(pairText),
    ...open.map(openText),
    ...(t.retro.due ? [`retro due (${t.retro.why}): run /pinax:retro; its proposals go into ${t.retro.proposals}`] : []),
    ...(shared.text ? [shared.text] : []),
  ].join('\n')
  const { builds: _, ...ci } = t.ci
  const { costliest: _c, added: _a, ...speed } = t.speed
  return { data: { line: t.line, baselines: t.baselines, crossed: t.crossed, ci, speed, apart: t.apart, model_trials: t.model_trials, open_proposals: open, retro: t.retro, records: shared.data }, text }
}

// What is wrong with a proposal's assessment: the files it would touch, its expectations in the tally's own units (a
// size, a measure, a change per build) and its advice, obvious or design with a one-line reason.
// A proposal's routes: built as stated, or designed first.
const ROUTES = ['obvious', 'design']
// The questions every retro answers beside its proposals, each by one of them or by the figures that say why none: a
// block that leaves one unanswered is not recorded.
const QUESTIONS = {
  test_speed: "the test suites' speed",
  dollars: 'what costs most for what it buys, in dollars',
  minutes: 'what costs most for what it buys, in minutes',
  product: 'what in the product costs more to keep than to replace or drop',
}
// What the retro's proposer answers, as the JSON Schema Claude Code holds its run's output to (D-035): generated from
// what retro record checks (assessmentOf, and the answer to each question).
export const proposalsSchema = (cfg, asked = []) => {
  const text = TEXT
  const expectation = {
    type: 'object',
    properties: { size: { type: 'string', enum: Object.keys(cfg.health.baseline) }, measure: { type: 'string', enum: Object.keys(MEASURES) }, change: { type: 'number' } },
    required: ['size', 'measure', 'change'],
  }
  const proposal = {
    type: 'object',
    properties: {
      kind: { type: 'string' },
      title: text,
      why: { type: 'string' },
      arithmetic: { type: 'string' },
      files: { type: 'array', items: text, minItems: 1 },
      expectations: { type: 'array', items: expectation, minItems: 1 },
      advice: { type: 'object', properties: { route: { type: 'string', enum: ROUTES }, why: text }, required: ['route', 'why'] },
    },
    required: ['title', 'files', 'expectations', 'advice'],
  }
  // One of the two answers, as the record asks: a proposal's title, or the figures that say why none.
  const answer = { type: 'object', properties: { proposal: text, none: text }, anyOf: [{ required: ['proposal'] }, { required: ['none'] }] }
  const long = asked.length ? { long_files: longFilesSchema(asked, text) } : {}
  return { type: 'object', properties: { proposals: { type: 'array', items: proposal }, ...Object.fromEntries(Object.keys(QUESTIONS).map((k) => [k, answer])), ...long }, required: ['proposals', ...Object.keys(QUESTIONS), ...Object.keys(long)] }
}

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
  if (!a || !ROUTES.includes(a.route) || !String(a.why || '').trim()) why.push(`no advice: ${ROUTES.join(' or ')}, with a one-line reason`)
  return why
}

// Where the product's question starts: each file whose code cites the record of what the outside programs make it do (the
// config's retro.product.outside), and each decision record amended on the base that many times or more since it was
// written (retro.product.amended).
const productLines = (root, cfg) => {
  const { outside, amended = 2 } = cfg.retro.product || {}
  const cites = outside ? (git(['grep', '-c', '-E', `^[[:space:]]*// ${outside}\\b`, '--', '*.rs'], { cwd: root, allow: true }) || '').split('\n').filter(Boolean).map((l) => l.split(/:(?=\d+$)/)) : []
  const log = git(['log', '--first-parent', '-m', '--name-only', '--format=', cfg.base, '--', 'docs/design/decisions'], { cwd: root, allow: true }) || ''
  const times = new Map()
  for (const f of log.split('\n').filter((p) => /\/d-\d+[^/]*\.md$/.test(p))) times.set(f, (times.get(f) || 0) + 1)
  const again = [...times].map(([f, n]) => [f, n - 1]).filter(([, n]) => n >= amended).sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
  return [
    `- Code that cites ${outside}, what an outside program makes it do, with how many times: ${cites.map(([f, n]) => `\`${f}\` ${n}`).join(', ') || 'none'}.`,
    `- Decision records amended ${amended} times or more since they were written: ${again.map(([f, n]) => `\`${path.basename(f)}\` ${n}`).join(', ') || 'none'}.`,
  ]
}

// The proposer's brief: the tally it reads, written beside it, the loop's files with the guarantees each enforces, and
// what each proposal must carry. The facts come first, from this script, so the proposer judges only what it cannot.
const proposerBrief = (root, cfg) => {
  const dir = path.join(root, cfg.records, 'retro')
  fs.mkdirSync(dir, { recursive: true })
  const tallyFile = path.join(dir, 'tally.json')
  const shared = readRecords(root, cfg)
  const t = tallyOf(root, cfg)
  writeJson(tallyFile, { ...t, records: shared.data })
  const facts = factsOf(cfg, (git(['ls-files'], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)).filter((f) => f.loop)
  const guarded = Object.keys(cfg.retro.guarantees || {}).map((g) => `- ${g}: ${facts.filter((f) => f.guarantees.includes(g)).map((f) => `\`${f.path}\``).join(', ') || 'no file of this checkout'}`)
  const sizes = Object.keys(cfg.health.baseline)
  const unsteady = notPutRight(root, cfg, t.now_and_then)
  const lines = [
    "# The retro's proposals",
    '',
    `You propose the build loop's next changes for David. Read the tally, \`${tallyFile}\`, the rules, \`${path.join(root, 'AGENTS.md')}\`, and the loop's README, \`${path.join(root, '.claude/skills/pinax/README.md')}\`.`,
    "The tally's `proposals` hold every past proposal with its state: never propose again one David dropped (its `reason` says why) or one he accepted.",
    "Its `changes` judge each landed loop change against the builds before it, its quality (findings by severity, CI runs red on the pushed head, defects found later) beside its cost and time, and its proposals' expectations; a change that shares its window of builds with others is judged as that set. Its `misses` name the declared sizes and risks the general reviewers keep re-rating lower or higher from the code. Weigh them before you expect anything again.",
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
    "## The test suites' speed",
    '',
    "Every retro answers for the test suites' speed, a measure every change answers to (David's decision of 2026-12-21). The tally's `speed` gives it: each suite's CPU as measured, its critical path, the browser its tests share and its tests' CPU, set only against the same machine's median in the same power state (a run whose state is not known against nothing); a noisy run (a load past its machine's cores) set against nothing; counts and shares across machines; `costliest`, the costliest tests and loop test files by local CPU and by CI's wall on each runner kind; and `added`, the tests each build added with their cost.",
    'Answer it in the block, as `"test_speed"`: either `{"proposal": "<the title of a proposal in this block>"}`, a proposal that makes the suites cheaper with its arithmetic from this measure (the CPU seconds or the wall it saves, on which machine or runner kind), or `{"none": "<reason>"}`, the measure\'s reason none is needed (its figures: no suite, critical path or test grown, and the costliest left as they are and why). A block that answers neither is not recorded.',
    '',
    '## The tests that fail now and then',
    '',
    ...(unsteady.length
      ? ['Each failed and then passed on the same code, in the builds named, and says today what it said then. Ask of each what puts it right, and propose it, or say why it is left. One mended in the harness or in the code it checks is still here: the builds since that it did not fail in say so:', '', ...unsteady.map((x) => `- \`${x.test}\`: ${x.builds.join(', ')}, ${x.since} ${x.since === 1 ? 'build' : 'builds'} since`)]
      : ['None is left as it was when it last failed.']),
    '',
    '## What the closing reviewers noted',
    '',
    ...(t.noted.length
      ? ['Low findings that asked for no answer, of the builds since the last retro. Look at them again: one that comes back, or that several say, may be worth a proposal:', '', ...t.noted.map((f) => `- ${f.story} ${f.id} ${f.title} at ${f.where}: ${String(f.why || '').replace(/\s+/g, ' ')}`)]
      : ['Nothing, in the builds since the last retro.']),
    '',
    '## What costs most for what it buys',
    '',
    "Every retro asks what costs most for what it buys, once in dollars and once in minutes: of the loop's steps, reviewers and checks, of the test suites, of CI. The tally's `roles`, `steps`, `carry`, `reads` (each reviewer's first read and its later ones, with what they raised, and the whole suites' share of the minutes), `speed` and `ci` give both sides. Answer in the block as `\"dollars\"` and `\"minutes\"`, each `{\"proposal\": \"<a title>\"}` or `{\"none\": \"<the figures that say why none>\"}`.",
    ...(t.crossed.length
      ? ["A rise past health's threshold is accounted for in the answer of its measure, by what made it:", '', ...t.crossed.map((c) => `- ${c.size} ${c.measure}: ${round(c.value)} against ${c.baseline}, past ${Math.round(c.threshold * 100)}%`)]
      : ["No window is past health's threshold."]),
    '',
    '## What in the product costs more to keep than to replace or drop',
    '',
    `Every retro asks what in the product costs more to keep than to replace or drop, starting from the code that works around an outside program and from the decisions amended again and again. Answer in the block as \`"product"\`, in the same two forms.`,
    '',
    ...productLines(root, cfg),
    '',
    'Any rule, reviewer, check, dependency or feature may be proposed for removal, and ending a thing is weighed before trimming it.',
    '',
    ...longFilesBrief(t.long_files.asked),
    '## What each proposal carries',
    '',
    '- `files`: the paths it would change.',
    `- \`expectations\`: the effect it should have, in the tally's own units: each \`{"size": "M", "measure": "dollars", "change": -1.5}\`, its size one of ${sizes.join(', ')}, its measure ${Object.keys(MEASURES).join(' or ')} (the median per build), its change a number per build.`,
    `- \`advice\`: \`{"route": ${ROUTES.map((r) => `"${r}"`).join(' | ')}, "why": "<one line>"}\`: whether it can be built as stated or needs design first, and why, weighing the guarantees it touches; advice alone, since David decides every proposal.`,
    '',
    'End with one fenced JSON block:',
    '',
    '```json',
    `{"proposals": [{"kind": "...", "title": "...", "why": "...", "arithmetic": "...", "files": ["..."], "expectations": [{"size": "M", "measure": "dollars", "change": -1.5}], "advice": {"route": "${ROUTES[ROUTES.length - 1]}", "why": "..."}}], ${Object.keys(QUESTIONS).map((k) => `"${k}": {"none": "..."}`).join(', ')}${t.long_files.asked.length ? ', "long_files": [{"path": "...", "whole": "..."}]' : ''}}`,
    '```',
  ]
  const file = path.join(dir, 'brief.md')
  fs.writeFileSync(file, `${lines.join('\n')}\n`)
  return {
    data: { path: file, tally: tallyFile, facts, long: longOf(root, cfg, t) },
    text: `the proposer's brief: ${file}; retro run starts the proposer on it and records its proposals${shared.text ? `\n${shared.text}` : ''}`,
  }
}

const factsText = (facts) => facts.map((f) => `${f.path}: ${f.loop ? 'in the loop' : 'not in the loop'}; ${f.guarantees.length ? `enforces ${f.guarantees.join(', ')}` : 'enforces no guarantee'}`).join('\n')

const record = (root, cfg, rest) => {
  const [agentId, ...more] = rest
  if (!agentId) refuse('usage: retro record <agent id> [--session <id>]')
  const { opts } = options(more)
  const agent = agentOf(root, sessionId(opts.session), agentId)
  const { data } = finalJson(agent.transcript)
  return recordProposals(root, cfg, agent, data)
}

const longOf = (root, cfg, t) => ({ asked: t.long_files.asked, open: mergedList(root, cfg).proposals.filter((p) => p.state === 'open') })

// The proposer's answer recorded into the project's list, or why none of it is.
// Why the record refuses a proposer's answer, or null: what retro record checks, which a run the loop started is held to
// before it is recorded (D-035). `long` are the long files its brief asked about, with
// the open proposals, one of which may split one.
const proposalsRefused = (cfg, data, long) => {
  if (!data || !Array.isArray(data.proposals)) return 'it ended with no proposals block (a fenced JSON {"proposals": [...]})'
  // Each proposal carries the files it would touch, its expectations and its advice, or none of the block is recorded.
  const wrong = data.proposals.flatMap((p, i) => assessmentOf(cfg, p).map((why) => `proposal ${i + 1} (${String(p?.title || 'untitled')}): ${why}`))
  if (wrong.length) return `it left proposals unassessed, so none is recorded:\n  ${wrong.join('\n  ')}`
  const titles = data.proposals.map((p) => String(p?.title || ''))
  const unanswered = Object.entries(QUESTIONS).flatMap(([key, asks]) => {
    const said = data[key]
    if (typeof said?.proposal === 'string' && titles.includes(said.proposal)) return []
    // The test suites' speed takes the measure's reason, whose figures the tally prints; the others name theirs.
    if (typeof said?.none === 'string' && (key === 'test_speed' ? said.none.trim() : /\d/.test(said.none))) return []
    return [`"${key}" (${asks}), {"proposal": "<a title of its proposals>"} or {"none": "<the figures that say why none>"}${said?.proposal ? `; no proposal of the block is titled ${JSON.stringify(said.proposal)}` : said?.none ? '; its reason names no figures' : ''}`]
  })
  const { missing } = longFilesAnswered(long.asked, data.long_files, { open: long.open, added: data.proposals })
  if (missing.length) unanswered.push(`"long_files" (each file past its limit), {"path": "<the file>", "proposal": "<a title of its proposals>"} or {"path": "<the file>", "whole": "<why it stands whole>"} for each, with none that holds for ${missing.join(', ')}`)
  return unanswered.length ? `it left a question unanswered, so nothing is recorded: its block needs ${unanswered.join('; and ')}` : null
}

const recordProposals = (root, cfg, agent, data, briefed = null) => {
  const shared = readRecords(root, cfg)
  const t = tallyOf(root, cfg)
  // The files its brief asked about, whatever landed since: with no brief at hand, those a brief would ask about now.
  const long = briefed || longOf(root, cfg, t)
  const refused = proposalsRefused(cfg, data, long)
  if (refused) return { status: 1, text: `the proposer ${agent.id}: ${refused}` }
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
    // The table its dollars are expected at.
    prices: cfg.prices.read,
    state: 'open',
  }))
  const titles = data.proposals.map((p) => String(p?.title || ''))
  const answers = Object.fromEntries(Object.keys(QUESTIONS).map((key) => [key, titles.includes(data[key].proposal) ? { proposal: added[titles.indexOf(data[key].proposal)].id } : { none: data[key].none.trim() }]))
  if (long.asked.length) answers.long_files = longFilesAnswered(long.asked, data.long_files, { open: long.open, added }).answers
  const { record: entry } = cleanRecord(whoOf(root, cfg), { at, landed: t.landed, crossed: t.crossed.map((c) => `${c.size} ${c.measure}`), proposals: added.map((p) => p.id), ...answers, agent: agent.id })
  // Written once nothing before it can fail: a step run again would add the proposals a second time.
  list.proposals.push(...added)
  writeJson(proposalsFile(root, cfg), list)
  keepRetro(root, entry)
  const share = shareRecords(root, cfg)
  return {
    data: entry,
    text:
      `${added.length} proposals (${added.map((p) => p.id).join(', ')}) wait for David in ${cfg.proposals}, whatever their advice: ` +
      ['nothing in the loop is built or lands without him; commit the list and send it through the spec path', share.why && shared.text, shareText(cfg, share)].filter(Boolean).join('\n'),
  }
}

// `retro run`: the proposer's brief written, the proposer started by the loop as the pinax-reader agent through Claude
// Code's non-interactive mode (on opus, at its agent's effort, its answer held to the proposals schema), and its answer
// recorded (D-035); a run that fails or ends without its answer is started again once, then reported.
const runProposer = async (root, cfg) => {
  const made = proposerBrief(root, cfg)
  const { long } = made.data
  const [r] = await readerRuns(root, [{ brief: made.data.path, model: 'opus', effort: readerEffort(root) || 'high', schema: proposalsSchema(cfg, long.asked), check: (data) => proposalsRefused(cfg, data, long) }])
  if (!r.ok) return { status: 1, text: `the proposer gave no answer, nothing recorded: its first run ${r.why[0]}; started again, ${r.why[1]}` }
  const out = recordProposals(root, cfg, { id: r.session }, r.data, long)
  return { ...out, text: `${r.failed ? `the proposer was started again: its first run ${r.failed[0]}\n` : ''}${out.text}` }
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
  if (opts.accept) Object.assign(p, { state: 'accepted', story: opts.accept })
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
  if (sub === 'run') return runProposer(root, cfg)
  if (sub === 'decide') return decide(root, cfg, rest)
  return refuse('usage: retro run | retro brief | retro facts <path>... | retro record <agent id> [--session <id>] | retro decide <id> --accept <story> | --drop <reason>')
}
