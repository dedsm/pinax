// brief.mjs: the brief of an epic, the one next step from the branch's state, and each reviewer's brief. A script, so
// the builder and the reviewers get their facts first and the same facts every time (AC24), and a new session resumes
// at the step the branch names (AC27).
import fs from 'node:fs'
import path from 'node:path'
import {
  LEVELS,
  base,
  byTime,
  commits,
  config,
  currentEpic,
  domains,
  estimateOf,
  files,
  git,
  head,
  higher,
  isSpec,
  landed,
  landedPush,
  launch,
  lineCount,
  loopInfo,
  matches,
  now,
  options,
  readJson,
  recordsOf,
  refuse,
  riskNow,
  riskOf,
  specChange,
  testsCommitOf,
  testsOnly,
  top,
  touchedAll,
  writeJson,
} from './lib.mjs'
import { reports } from './tally.mjs'

const ENTRY = `node ${config().home}/loop.mjs`

// What a story reader without Touches or epic_criteria gives, made the shape the loop reads (Pinax's reader): each
// path of the epic's Files a Touches entry naming it in a code span, so the domain it is in is found by its path;
// and the criteria naming the epic by the ids their text opens with, "(E01, E38) …" (the config's story.criteria).
const touchesOf = (cfg, epic) => {
  if (!epic || epic.touches || !cfg.story?.touches) return epic
  return { ...epic, touches: (epic[cfg.story.touches] || []).map((p) => `\`${p}\``) }
}
const criteriaOf = (cfg, out, epic) => {
  const all = out.criteria || []
  if (out.epic_criteria || !cfg.story?.criteria || !epic) return all.filter((c) => (out.epic_criteria || []).includes(c.label))
  const re = new RegExp(cfg.story.criteria)
  return all.filter((c) => {
    const m = String(c.text || '').match(re)
    return Boolean(m) && m[1].split(/[,\s]+/).includes(epic.id)
  })
}

// The story's epic, through the launcher's story reader: the epic, the story's criteria, and why it is not ready.
const story = (root, cfg, ref, epicId) => {
  const done = launch(root, cfg, ['story', ref, ...(epicId ? ['--epic', epicId] : [])])
  let out
  try {
    out = JSON.parse(done.stdout)
  } catch {
    refuse(`the story reader gave no JSON for ${ref}: ${(done.stderr || done.stdout).trim().slice(-500)}`)
  }
  return out
}

// The commands of a done check the gate runs: each code span in the launcher's form, read from the story's own
// Markdown (the story reader gives the done check as text, its code spans' marks gone).
export const doneCommands = (root, cfg, storyPath, epicId) => {
  const form = new RegExp(cfg.doneCommand)
  // As the base commit has the story, so a branch never drops a command from its own gate; a story the branch adds
  // is read as the branch has it.
  const rel = path.relative(root, path.resolve(root, storyPath))
  let text = git(['show', `${base(root, cfg, epicId)}:${rel}`], { cwd: root, allow: true }) || ''
  if (!text) {
    try {
      text = fs.readFileSync(path.resolve(root, storyPath), 'utf8')
    } catch {
      return []
    }
  }
  const id = epicId.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const at = text.search(new RegExp(`^### ${id}:`, 'm'))
  if (at < 0) return []
  const section = text.slice(at).split(/\n### /)[0]
  const done = (section.split(/^- \*\*Done when\*\*:/m)[1] || '').split(/^- \*\*/m)[0]
  // A code span may join commands with && (`scripts/dev test a.rs && scripts/dev check`): each is a command of its own.
  const found = [...done.replace(/\n\s+/g, ' ').matchAll(/`([^`]+)`/g)]
    .flatMap((m) => m[1].split(/\s+&&\s+/))
    .map((c) => c.trim())
    .filter((c) => form.test(c))
  return [...new Set(found)]
}

// The risk a spec names in its done check ("Risk: high."), which may raise the paths' risk and never lower it.
const specRisk = (doneWhen) => {
  const m = String(doneWhen).match(/\bRisk:\s*(low|medium|high)\b/)
  return m ? m[1] : null
}

// A domain's facts: where it lives, its size, its seams, its tests, the domains that depend on it, and what past
// epics in it measured.
const facts = (root, cfg, map, list, domain, past) => {
  const mine = list.filter((f) => matches(domain.paths, f))
  const tests = new RegExp(cfg.measure.tests)
  const skip = new RegExp(cfg.measure.skip)
  const lines = { code: 0, tests: 0 }
  for (const f of mine) {
    if (skip.test(f)) continue
    lines[tests.test(f) ? 'tests' : 'code'] += lineCount(root, f)
  }
  const testFile = new RegExp(cfg.red.tests)
  const code = (f) => /\.(rs|py|mjs|js|sh|toml|ya?ml|nix)$/.test(f) || !path.basename(f).includes('.')
  const dependents = []
  if (domain.refs.length) {
    for (const other of map) {
      if (other.name === domain.name) continue
      const theirs = list.filter((f) => matches(other.paths, f) && !matches(domain.paths, f) && code(f))
      const uses = theirs.some((f) => {
        try {
          const text = fs.readFileSync(path.join(root, f), 'utf8')
          return domain.refs.some((r) => text.includes(r))
        } catch {
          return false
        }
      })
      if (uses) dependents.push(other.name)
    }
  }
  return {
    name: domain.name,
    paths: domain.paths,
    files: mine.length,
    lines,
    seams: mine.filter((f) => matches(cfg.domains.seams || [], f) && !new RegExp(cfg.testPaths).test(f)),
    tests: mine.filter((f) => testFile.test(f)),
    dependents,
    past: past
      .filter((r) => (r.domains || []).includes(domain.name))
      .map((r) => ({
        epic: r.epic,
        size: r.size || null,
        dollars: r.usage?.dollars ?? null,
        minutes: r.usage?.minutes ?? null,
      })),
  }
}

// What the brief flags in the spec, and still briefs: a done check long enough to prescribe its proofs
// (sdlc.slim-specs), and one that runs more than the black-box tests and the full check (the story format's
// "Slicing", S16's AC11). No line count flags an epic: its size is what it risks and holds (AC9).
const flagsOf = (cfg, epic, commands) => {
  const flags = []
  const words = String(epic.done_when || '').split(/\s+/).filter(Boolean).length
  const most = cfg.specs?.doneWords
  if (most && words > most) {
    flags.push(
      `the done check runs to ${words} words, past ${most}: long enough to prescribe its proofs; state the outcomes and their seams (sdlc.slim-specs)`,
    )
  }
  const beyond = commands.filter((c) => !blackBox(cfg, c))
  if (beyond.length) {
    flags.push(
      `the done check runs ${beyond.map((c) => `\`${c}\``).join(', ')}, beyond the black-box tests and the full check: an epic is a vertical slice seen through the binary, its done check the black-box tests that show it and never a crate's own tests (docs/design/stories/index.md, "Slicing")`,
    )
  }
  return flags
}

// Whether a done check's command is the full check or runs black-box tests alone: the launcher's check, or its test
// step on paths the config's blackBox.tests names (the harness's tests, and the loop's own, its black box).
const blackBox = (cfg, command) => {
  const rules = cfg.blackBox
  if (!rules) return true
  if (new RegExp(rules.check).test(command)) return true
  const [launcher, step, ...paths] = command.split(/\s+/)
  const tests = new RegExp(rules.tests)
  return launcher === cfg.launcher && step === cfg.commands.test[0] && paths.length > 0 && paths.every((p) => tests.test(p))
}

// The contexts of the architecture declaration (the config's `declaration`) the paths reach, by name, in the
// declaration's order. Read with a reader of its own for the two keys it needs, each `[[context]]` table's `name` and
// `paths` (basic strings, an array over one line or several): the loop runs on the host's node with no packages, and
// a full TOML parser vendored for two keys would be more code than this (AGENTS.md rule 10, D-003). Empty when the
// declaration cannot be read.
export const contextsOf = (root, cfg, paths) => {
  if (!cfg.declaration || !paths.length) return []
  let text = ''
  try {
    text = fs.readFileSync(path.join(root, cfg.declaration), 'utf8')
  } catch {
    return []
  }
  const strings = (s) => [...s.matchAll(/"((?:[^"\\]|\\.)*)"/g)].map((m) => JSON.parse(`"${m[1]}"`))
  const reached = []
  for (const table of text.split(/^\[\[context\]\][ \t]*(?:#.*)?$/m).slice(1)) {
    const body = table.split(/^\[/m)[0].replace(/^\s*#.*$/gm, '')
    const name = body.match(/^name\s*=\s*("(?:[^"\\]|\\.)*")/m)
    const list = body.match(/^paths\s*=\s*\[([^\]]*)\]/m)
    if (!name || !list) continue
    const globs = strings(list[1].replace(/#.*$/gm, ''))
    if (paths.some((p) => matches(globs, p))) reached.push(JSON.parse(name[1]))
  }
  return reached
}

// A change to the published language whose Files leave out the glossary (AGENTS.md rule 7, the first retro's P3): the
// rows of the config's published table the Files hit, named with their paths, when the glossary is not listed; null
// when it is, when no row is hit, or when the story's Touches are not paths.
const glossaryGap = (cfg, listed) => {
  const table = cfg.published
  if (!table || !listed.length || listed.includes(table.glossary)) return null
  const hits = (table.paths || [])
    .map((row) => ({ what: row.what, paths: listed.filter((p) => matches(row.paths, p)) }))
    .filter((h) => h.paths.length)
  if (!hits.length) return null
  return (
    `the Files change the published language (${hits.map((h) => `${h.what}: ${h.paths.join(', ')}`).join('; ')}) ` +
    `and do not list ${table.glossary}: list it, and say there what changes (AGENTS.md rule 7)`
  )
}

// The reviewers a risk calls for, each with its model: the general one and the docs part at every risk, and at high
// risk one on the triggered paths (security) and one on the tests before the build.
const reviewersFor = (cfg, level) => {
  const kinds = ['general', 'docs', ...(level === 'high' ? ['security', 'tests'] : [])]
  return kinds.map((kind) => ({ kind, model: cfg.models.reviewers[kind] }))
}

// The builder's model and effort: the risk's effort, but an epic of a size in the effort trial runs at the trial's
// effort whatever its risk, while fewer of the trial's builds than it counts have their reports (an epic briefed in
// the trial stays in it when briefed again).
const builderFor = (cfg, level, epic, past, saved) => {
  const builder = { model: cfg.models.builder.model, effort: cfg.models.builder.effort[level] }
  const trial = cfg.models.builder.trial
  if (!trial || !(trial.sizes || []).includes(epic.size)) return builder
  const ran = past.filter((r) => r.models?.builder?.trial).length
  if (ran >= trial.builds && !saved?.models?.builder?.trial) return builder
  return { ...builder, effort: trial.effort, trial: true }
}

export const brief = async (args) => {
  const [ref, epicArg] = args
  if (!ref) refuse('usage: brief <story> [<epic>]')
  const root = top()
  const cfg = config()
  const out = story(root, cfg, ref, epicArg)
  const saved = epicArg ? readJson(path.join(recordsOf(root, cfg, epicArg), 'brief.json')) : null
  let epic = touchesOf(cfg, out.epic)
  let criteria = criteriaOf(cfg, out, epic)
  if (!epic) {
    // An epic the branch has marked done keeps the brief it was built from.
    const onlyDone = (out.not_ready || []).every((r) => new RegExp(cfg.story?.done || ' is already done$').test(r))
    if (!(saved && onlyDone)) {
      return { status: 1, text: `not ready:\n${(out.not_ready || []).map((r) => `  - ${r}`).join('\n')}` }
    }
    epic = saved.epic
    criteria = saved.criteria
  }
  const list = files(root, cfg)
  // The paths an epic's Files names (a story whose Touches are paths) count for the map too, so a crate the epic
  // creates is a domain already, with no files yet.
  const listed = cfg.story?.touches ? (out.epic?.[cfg.story.touches] || saved?.epic?.[cfg.story.touches] || []) : []
  const map = domains(cfg, [...new Set([...list, ...listed])])
  const past = reports(root, cfg).filter((r) => r.epic !== epic.id)
  const named = []
  const gaps = []
  for (const entry of epic.touches || []) {
    const found = touchedAll(map, entry)
    for (const d of found) if (!named.includes(d)) named.push(d)
    if (!found.length) gaps.push(entry)
  }
  // An estimate the loop cannot set against what it measures: lines of code and of tests added. A project whose
  // stories state no estimate (the config's story.estimates false) has no such gap.
  const estimateGap = cfg.story?.estimates === false || estimateOf(epic.estimate)
    ? null
    : `the estimate "${String(epic.estimate || '').replace(/\s+/g, ' ').trim()}" states no lines of code and of tests added, as the gate measures them`
  if (estimateGap) gaps.push(estimateGap)
  const glossary = glossaryGap(cfg, listed)
  if (glossary) gaps.push(glossary)
  const sheet = named.map((d) => facts(root, cfg, map, list, d, past))
  const contexts = contextsOf(root, cfg, listed.length ? listed : list.filter((f) => named.some((d) => matches(d.paths, f))))

  // From the paths Touches names: the domains' every path, or, for a story whose Touches are paths, those paths alone
  // (a domain as wide as the command line would make every epic that adds a command as risky as its riskiest file).
  const fromTouches = riskOf(cfg, listed.length ? listed : list.filter((f) => named.some((d) => matches(d.paths, f))))
  // The epic's own base: right after another epic landed, before this one has a brief, that epic's diff is not this one's.
  const from = base(root, cfg, epic.id)
  const changed = commits(root, from).flatMap((c) => c.files)
  const deleted = [...new Set(changed.filter((f) => f.status === 'D').map((f) => f.path))]
  const fromDiff = riskOf(cfg, [...new Set(changed.map((f) => f.path))], deleted)
  const spec = specRisk(epic.done_when)
  const level = [fromTouches.level, fromDiff.level, spec || 'low'].reduce(higher, 'low')
  const triggers = [...fromDiff.triggers, ...fromTouches.triggers.filter((t) => !fromDiff.triggers.some((d) => d.trigger === t.trigger))]

  const record = {
    story: out.story,
    story_path: out.path ? path.relative(root, path.resolve(root, out.path)) : saved?.story_path || null,
    epic,
    criteria: criteria.map((c) => ({ label: c.label, tag: c.tag || c.code, text: c.text })),
    done_commands: saved && !out.epic ? saved.done_commands : doneCommands(root, cfg, out.path, epic.id),
    contexts,
    domains: sheet,
    gaps,
    risk: { level, touches: fromTouches.level, diff: fromDiff.level, spec, triggers },
    models: {
      builder: builderFor(cfg, level, epic, past, saved),
      reviewers: reviewersFor(cfg, level),
    },
    loop: loopInfo(),
    at: now(),
  }
  record.flags = flagsOf(cfg, epic, record.done_commands)
  writeJson(path.join(recordsOf(root, cfg, epic.id), 'brief.json'), record)
  record.next = state(root, cfg, epic.id)
  writeJson(path.join(recordsOf(root, cfg, epic.id), 'brief.json'), record)
  const text = [
    `${epic.id}: ${epic.title} (${epic.size}, risk ${level}${spec ? `, the spec says ${spec}` : ''}; contexts: ${contexts.join(', ') || 'none the declaration names'})`,
    `criteria: ${record.criteria.map((c) => c.label).join(', ') || 'none'}`,
    `done check: ${record.done_commands.join('; ') || 'no commands'}`,
    ...sheet.map(
      (d) =>
        `domain ${d.name}: ${d.files} files, ${d.lines.code} lines of code and ${d.lines.tests} of tests; seams ${d.seams.join(', ') || 'none'}; depended on by ${d.dependents.join(', ') || 'none'}; ${d.past.length} past epics`,
    ),
    ...gaps.map((g) => (g === estimateGap || g === glossary ? `gap: ${g}` : `gap: Touches names no domain in "${g}"`)),
    ...record.flags.map((f) => `flag: ${f}`),
    ...triggers.map((t) => `trigger: ${t.trigger} (${t.level}): ${t.paths.slice(0, 5).join(', ')}${t.paths.length > 5 ? ', …' : ''}`),
    `builder: ${record.models.builder.model} at effort ${record.models.builder.effort}${record.models.builder.trial ? ` (the effort trial on ${cfg.models.builder.trial.sizes.join(' and ')} builds)` : ''}; reviewers: ${record.models.reviewers.map((r) => `${r.kind} (${r.model})`).join(', ')}`,
    `loop: ${record.loop.source} ${record.loop.commit || ''} ${record.loop.digest.slice(0, 12)}`,
    `next: ${record.next.step}: ${record.next.why}`,
  ].join('\n')
  return { data: record, text, epic: epic.id, fields: { risk: level } }
}

// The epic's review records, oldest first: each round of reviewers at one commit, with their findings and answers.
export const reviewRecords = (root, cfg, epic) => {
  const dir = recordsOf(root, cfg, epic)
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
  } catch {
    return []
  }
  return names
    .map((n) => ({ file: n, ...readJson(path.join(dir, n), {}) }))
    .sort(byTime)
}
export const findingsOf = (records) => records.flatMap((r) => (r.reviews || []).flatMap((v) => v.findings || []))
export const SEVERE = new Set(['critical', 'high'])

// Whether the change touches the docs, so the docs part of the review is due.
const touchesDocs = (cfg, paths) => paths.some((p) => matches(cfg.docsPaths || [], p) && !matches(cfg.docsSkip || [], p))

const go = (step, why, run = null) => ({ step, why, run: run || (step === 'stop' ? null : `${ENTRY} ${step === 'review-fix' || step === 'review-tests' ? `review brief ${step.slice(7)}` : step}`) })

// The last steps, an epic's and a spec change's alike: the ready record, the push to the base's branch (Pinax has no
// pull requests: HEAD goes to main, and only with its ready record), CI on the pushed HEAD, the report. Whether HEAD
// landed is asked of the base, fetched first, and CI of its runs, never of anyone's word.
const outgoing = (root, cfg, dir, epic, tip) => {
  const report = readJson(path.join(dir, 'report.json'))
  if (report && report.status === 'landed' && report.head === tip) return go('done', `${epic} landed`, `${ENTRY} health`)
  if (!fs.existsSync(path.join(dir, `ready-${tip}.json`))) return go('push', 'the change is gated and reviewed: run ready, then push', `${ENTRY} ready`)
  const pushed = readJson(path.join(dir, 'push.json'))
  if (!pushed || pushed.head !== tip || !landed(root, cfg, tip)) return go('push', 'ready: push HEAD', `${ENTRY} push`)
  const ci = readJson(path.join(dir, 'ci.json'))
  if (cfg.ci && (!ci || ci.head !== tip)) return go('ci', `pushed: follow its CI runs (ci returns within ${cfg.ci.timeout || 240} s; run it again while they go on)`, `${ENTRY} ci`)
  if (cfg.ci && ci.running && ci.ok !== false) return go('ci', `CI is still running at ${tip.slice(0, 12)}: run ci again`, `${ENTRY} ci`)
  if (cfg.ci && !ci.ok) return go('stop', `CI failed at ${tip.slice(0, 12)}: ${(ci.why || []).join('; ')}: fix it in a commit of its own before the next epic`)
  return go('report', `${epic} landed: write the run's report`, `${ENTRY} report --status landed`)
}

// A change to the specs alone: the gate, one spec reviewer, every finding answered, then out as a build goes.
const specState = (root, cfg, epic) => {
  const spec = specChange(root, cfg)
  if (!spec || spec.id !== epic) return go('stop', `the branch is no longer the change to the specs ${epic}`)
  if (spec.others.length) return go('stop', `${epic} touches more than the specs: ${spec.others.join(', ')}`)
  const dir = recordsOf(root, cfg, epic)
  const tip = head(root)
  const gated = readJson(path.join(dir, `gate-${tip}.json`))
  if (!gated) return go('gate', `no gate record for HEAD ${tip.slice(0, 12)}`)
  if (!gated.ok) return go('fix', `the gate failed at HEAD: ${(gated.why || []).join('; ')}`, 'git commit')
  const records = reviewRecords(root, cfg, epic)
  const all = findingsOf(records)
  const stopped = all.filter((f) => f.answer?.stopped).map((f) => f.id)
  if (stopped.length) return go('stop', `a rejected critical or high finding (${stopped.join(', ')}) waits for David`)
  if (!records.length) return go('review', 'no review yet by spec', `${ENTRY} review brief spec`)
  const open = all.filter((f) => !f.answer)
  if (open.length) return go('fix', `findings open: ${open.map((f) => f.id).join(', ')}: fix each in a commit or answer it in writing`, `${ENTRY} review answer <id>`)
  const latest = records[records.length - 1]
  const severeFixed = (latest.reviews || []).some((v) => (v.findings || []).some((f) => SEVERE.has(f.severity) && f.answer?.fixed))
  if (latest.head !== tip && severeFixed) return go('review', 'a critical or high finding was fixed: a spec reviewer reads the change again', `${ENTRY} review brief spec`)
  return outgoing(root, cfg, dir, epic, tip)
}

// The one next step, from the branch's state and the scripts' records, never from anyone's word.
export const state = (root, cfg, epic) => {
  if (isSpec(epic)) return specState(root, cfg, epic)
  const dir = recordsOf(root, cfg, epic)
  const said = readJson(path.join(dir, 'brief.json'))
  if (!said) return go('brief', `no brief of ${epic} yet`, `${ENTRY} brief <story> ${epic}`)
  const from = base(root, cfg)
  const mine = commits(root, from).filter((c) => c.epic === epic)
  const tip = head(root)
  if (!mine.length) {
    // Its push is in the base and the base has moved past it: the epic landed. Its CI and its report are still asked
    // for, at the pushed head, and a red run still stops the next epic; then the next one is the story reader's.
    const pushed = landedPush(root, cfg, epic)
    if (pushed) {
      const at = pushed.head.slice(0, 12)
      const ci = readJson(path.join(dir, 'ci.json'))
      if (cfg.ci && (!ci || ci.head !== pushed.head || (ci.running && ci.ok !== false))) {
        return go('ci', `${epic} landed at ${at}, its CI not yet seen to its end: run ci (it follows the pushed head)`, `${ENTRY} ci`)
      }
      if (cfg.ci && !ci.ok) return go('stop', `CI failed at ${at}: ${(ci.why || []).join('; ')}: fix it in a commit of its own before the next epic`)
      const report = readJson(path.join(dir, 'report.json'))
      if (!report || report.status !== 'landed') return go('report', `${epic} landed at ${at}: write the run's report`, `${ENTRY} report --status landed`)
      return go('done', `${epic} landed at ${at}: build the next ready epic`, `${cfg.launcher} story next`)
    }
    return go('tests', `no commit of ${epic} yet: commit its tests alone, with the Epic: trailer`, 'git commit')
  }
  const testsCommit = testsCommitOf(cfg, mine, dir)
  const testPaths = new RegExp(cfg.testPaths)
  const strays = testsCommit.files.filter((f) => !testPaths.test(f.path)).map((f) => f.path)
  if (strays.length) return go('stop', `the first commit of ${epic}, ${testsCommit.sha.slice(0, 12)}, holds more than tests: ${strays.join(', ')}`)
  // An epic that reshapes the tests alone has no red: it goes on to its gate.
  const only = testsOnly(cfg, mine, said.story_path)
  const red = only ? null : testsCommit.red
  // Only before red has run: a tests commit red found passing is fixed by another tests commit, never by this way.
  const tail =
    !red && mine.length === testsCommit.count
      ? ' (only an epic that changes no behaviour and reshapes the tests alone has none: mark it done in its story, commit, then gate)'
      : ''
  if (!only && (!red || !red.ok)) return go('red', `${red ? `the tests commit is not red: ${red.why}` : 'the tests commit is not proven red yet'}${tail}`)
  const level = riskNow(root, cfg, said, mine).level
  const records = reviewRecords(root, cfg, epic)
  const kinds = (rs) => new Set(rs.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  if (level === 'high' && !only && !kinds(records.filter((r) => r.head === testsCommit.sha)).has('tests')) {
    return go('review-tests', 'at high risk a reviewer reads the tests commit before the build')
  }
  if (mine.length === testsCommit.count) return go('build', 'the tests are red: build the code, and commit it with the Epic: trailer', 'git commit')
  const gated = readJson(path.join(dir, `gate-${tip}.json`))
  if (!gated) return go('gate', `no gate record for HEAD ${tip.slice(0, 12)}`)
  if (!gated.ok) return go('build', `the gate failed at HEAD: ${(gated.why || []).join('; ')}`, 'git commit')
  const after = records.filter((r) => r.head !== testsCommit.sha)
  // Every finding waits for its answer, the tests reviewer's too.
  const all = findingsOf(records)
  if (all.some((f) => f.answer?.stopped)) {
    const ids = all.filter((f) => f.answer?.stopped).map((f) => f.id)
    return go('stop', `a ${ids.length > 1 ? 'rejected critical or high findings' : 'rejected critical or high finding'} (${ids.join(', ')}) waits for David`)
  }
  const changed = mine.flatMap((c) => c.files.map((f) => f.path))
  const due = ['general', ...(touchesDocs(cfg, changed) ? ['docs'] : []), ...(level === 'high' ? ['security'] : [])]
  const missing = due.filter((k) => !kinds(after).has(k))
  if (missing.length) return go('review', `no review yet by ${missing.join(', ')}`, `${ENTRY} review brief ${missing[0]}`)
  const open = all.filter((f) => !f.answer)
  if (open.length) return go('fix', `findings open: ${open.map((f) => f.id).join(', ')}: fix each in a commit or answer it in writing`, `${ENTRY} review answer <id>`)
  const latest = after[after.length - 1]
  const severeFixed = (latest.reviews || []).some((v) => (v.findings || []).some((f) => SEVERE.has(f.severity) && f.answer?.fixed))
  if (latest.head !== tip && (level === 'high' || severeFixed)) {
    return go('review-fix', level === 'high' ? 'at high risk a reviewer reads the fixes' : 'a critical or high finding was fixed: a reviewer reads the fix')
  }
  return outgoing(root, cfg, dir, epic, tip)
}

export const next = async (args) => {
  const root = top()
  const cfg = config()
  const { positional, opts } = options(args)
  const epic = currentEpic(root, cfg, opts.epic || positional[0])
  const s = state(root, cfg, epic)
  return { data: { epic, ...s }, text: `${epic}: ${s.step}: ${s.why}${s.run ? `\nrun: ${s.run}` : ''}` }
}

// A reviewer's brief, written by the script from the epic, its criteria, the records and the diff, never by the
// builder: the agent is told to read it and nothing else of the builder's.
const FOCUS = {
  general:
    'Correctness, acceptance, architecture and docs. Read the changed tests first: every test file changed since the red commit is listed below, and a test changed after it needs a reason in its commit. Then map each clause of each criterion below (its given, its when, its then and each and) to the assertion that proves it, by file and line, or mark it unproven. Then the code: wrong behaviour, missed cases, broken error paths, tests that pass without proving the criterion. Then the architecture: AGENTS.md and the rules it imports, layers and adapters, one purpose per change, ready-made tools before our own code. Then the docs: every behaviour, command or file the change adds or alters is described where the docs keep it, and nothing documented is now false.',
  docs: 'Docs alone: every behaviour, command or file the change adds or alters is described where the docs keep it (AGENTS.md, the glossary for the published language, the store manual), every link resolves, and nothing documented is now false. Do not judge the code.',
  security:
    'Security, on the triggered paths below alone, by their kind: secrets, keys or store content printed, logged or passed where they should not be; commands built from untrusted input; files read or written outside the store or the sandbox; a real store, home or GnuPG agent reachable from a test; file, process, network or environment calls outside the adapter crates the declaration names; plaintext that could reach git where git-crypt should have encrypted it; anything that would let a branch change what judges it, or let a change land without its gate and review.',
  tests:
    'The tests commit alone, before any code is written: does each test observe the seam the criterion names, and would each criterion below be proven once these tests pass? Map each clause to a test, or mark it unproven.',
  fix: 'The fixes alone: the diff since the last review, against the findings and the answers listed below. Is each fixed finding fixed, without breaking anything else?',
  spec: 'The specs alone: the stories and docs this change touches, judged by the story format (docs/design/stories/index.md) and AGENTS.md. Each story, epic and done check states outcomes, criteria and the seam where each is observed, never internals (function names, schema fields, prompt text, file layout) nor the tests to write; each `test` criterion can be proven by a test at a seam (a command, a check, a public API, a report), and each `person` criterion says what David checks; each epic is one outcome within size M, a size being what it risks and holds, never its lines, its dependencies and open decisions stated, and a constraint David decided is kept. Judge slicing by the story format\'s "Slicing": each epic a vertical slice, ending with something run through `pinax` and seen (a command, its output, its exit code, a store file, a contract, a hook), its done check the black-box tests that show it and `scripts/dev check`, never a crate\'s own tests; no epic of plumbing alone; each of its tests specifies behaviour through the harness and names no crate\'s internals (the build loop\'s own epics, whose black box is the loop\'s scripts, are the one exception). Each docs page it changes is true of the code as it stands, and its links resolve. The change holds no code: do not judge any.',
}

// What a reviewer of an epic that reshapes the tests alone judges besides its focus: it had no red to prove anything.
const RESHAPE =
  'This epic reshapes the tests alone and changes no behaviour, so it had no red. Judge, for each criterion its tests proved before the change (read them at the base), that it is still proven after it, by file and line, or name the criterion no test proves any more; and that no assertion was weakened to pass.'

// The words every reviewer's brief ends with: the one answer the script reads from its transcript.
const ANSWER = [
  `## Your answer`,
  '',
  'Say what you checked, briefly. End your last message with one fenced JSON block and nothing after it:',
  '',
  '```json',
  '{"findings": [{"severity": "critical|high|medium|low", "title": "one line", "where": "path:line", "why": "what is wrong and what would show it"}]}',
  '```',
  '',
  'An empty list when you find nothing. Report only what you can show in the code.',
]

// One brief per kind and commit, its record beside it: the review it gets is that commit's, whatever is committed or
// briefed again while it runs.
const writeBrief = (cfg, dir, kind, of, range, lines) => {
  const name = `review-brief-${kind}-${of.slice(0, 12)}`
  const file = path.join(dir, `${name}.md`)
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(file, `${lines.join('\n')}\n`)
  writeJson(path.join(dir, `${name}.json`), { kind, head: of, range, at: now() })
  return { file, model: cfg.models.reviewers[kind], range }
}

// The spec reviewer's brief: the change's commits and paths, its gate, the findings so far.
const specBrief = (root, cfg, epic, kind) => {
  if (kind !== 'spec') refuse(`${epic} is a change to the specs alone: its one reviewer is spec, not ${kind}`)
  const spec = specChange(root, cfg)
  if (!spec || spec.id !== epic || spec.others.length) refuse(`the branch is not the change to the specs ${epic}`)
  const dir = recordsOf(root, cfg, epic)
  const from = base(root, cfg)
  const tip = head(root)
  const range = `${from}..${tip}`
  const gate = readJson(path.join(dir, `gate-${tip}.json`))
  const findings = findingsOf(reviewRecords(root, cfg, epic))
  const lines = [
    `# Review of ${epic}: a change to the specs alone (spec)`,
    '',
    `You are a reviewer the builder did not brief: this file, written by the build loop's script, is all you are told. Work read-only in ${root}; change no file. Run git and read the specs as you need: \`git diff ${range}\`, \`git log ${range}\`, \`git show <commit>\`.`,
    '',
    `## Your focus`,
    '',
    FOCUS.spec,
    '',
    `## The facts`,
    '',
    `- The commits: ${spec.commits.map((c) => `${c.sha.slice(0, 12)} ${c.subject}`).join('; ')}.`,
    `- The paths it changes: ${spec.paths.join(', ')}.`,
    `- Gate at HEAD ${tip.slice(0, 12)}: ${gate ? (gate.ok ? 'passed' : 'failed') : 'not run'}.`,
    ...(findings.length ? ['', '## Findings so far, with their answers', '', ...findings.map((f) => `- ${f.id} (${f.severity}) ${f.title} at ${f.where}: ${f.answer ? (f.answer.fixed ? `fixed in ${f.answer.fixed}` : `answered: ${f.answer.rejected}`) : 'open'}`)] : []),
    '',
    ...ANSWER,
  ]
  return writeBrief(cfg, dir, kind, tip, range, lines)
}

export const reviewBrief = (root, cfg, epic, kind) => {
  if (!FOCUS[kind]) refuse(`no reviewer ${kind}: one of ${Object.keys(FOCUS).join(', ')}`)
  if (isSpec(epic)) return specBrief(root, cfg, epic, kind)
  if (kind === 'spec') refuse(`the spec reviewer reads a change to the specs alone, and ${epic} is an epic's build`)
  const dir = recordsOf(root, cfg, epic)
  const said = readJson(path.join(dir, 'brief.json'))
  if (!said) refuse(`no brief of ${epic}: run brief first`)
  const from = base(root, cfg)
  const mine = commits(root, from).filter((c) => c.epic === epic)
  if (!mine.length) refuse(`no commit of ${epic} to review`)
  const tip = head(root)
  const proven = testsCommitOf(cfg, mine, dir)
  const testsCommit = proven.sha
  const risk = riskNow(root, cfg, said, mine)
  const records = reviewRecords(root, cfg, epic)
  const last = records.filter((r) => r.head !== testsCommit).pop()
  const range =
    kind === 'tests' ? `${from}..${testsCommit}` : kind === 'fix' && last ? `${last.head}..${tip}` : `${from}..${tip}`
  const only = testsOnly(cfg, mine, said.story_path)
  const red = only ? null : proven.red
  const gate = readJson(path.join(dir, `gate-${tip}.json`))
  const triggers = risk.triggers || []
  const findings = findingsOf(records)
  const lines = [
    `# Review of ${epic}: ${said.epic.title} (${kind})`,
    '',
    `You are a reviewer the builder did not brief: this file, written by the build loop's script, is all you are told. Work read-only in ${root}; change no file. Run git and read the code as you need: \`git diff ${range}\`, \`git log ${range}\`, \`git show <commit>\`.`,
    '',
    `## Your focus`,
    '',
    FOCUS[kind],
    ...(only ? ['', RESHAPE] : []),
    '',
    `## The epic`,
    '',
    `${said.epic.id}, size ${said.epic.size}, risk ${risk.level} (from Touches ${risk.touches}, from the diff ${risk.diff}${risk.spec ? `, the spec ${risk.spec}` : ''}); the declaration's contexts its Files reach: ${(said.contexts || []).join(', ') || 'none'}.`,
    '',
    `Done when: ${said.epic.done_when}`,
    '',
    `The epic's whole section, its done check's every clause included, is \`### ${said.epic.id}\` in ${said.story_path || `the story ${said.story}`}: read it there.`,
    '',
    'Touches:',
    ...(said.epic.touches || []).map((t) => `- ${t}`),
    '',
    `## The criteria naming it`,
    '',
    ...said.criteria.map((c) => `- **${c.label}** \`${c.tag}\`: ${c.text}`),
    '',
    `## The facts`,
    '',
    `- The commits: ${mine.map((c) => `${c.sha.slice(0, 12)} ${c.subject}`).join('; ')}. The tests commit is ${testsCommit.slice(0, 12)}.`,
    `- Red: ${only ? 'none: the epic changes the tests alone, its story aside, so no test should fail' : red ? `${red.ok ? 'red' : 'not red'} at ${testsCommit.slice(0, 12)}: failed on an assertion ${red.failed.filter((f) => f.assertion).map((f) => f.test).join(', ') || 'none'}; already passing ${red.passed.length}` : 'not run'}.`,
    `- Gate at HEAD ${tip.slice(0, 12)}: ${gate ? `${gate.ok ? 'passed' : 'failed'}; size ${gate.size.lines ?? gate.size.code + gate.size.tests} lines, code and tests together (${gate.size.deleted} deleted); test files changed since the red commit: ${gate.tests_changed.join(', ') || 'none'}` : 'not run'}.`,
    ...triggers.map((t) => `- Risk trigger: ${t.trigger} (${t.level}): ${t.paths.join(', ')}`),
    ...(said.domains || []).map((d) => `- Domain ${d.name}: ${d.paths.join(', ')}; seams ${d.seams.join(', ') || 'none'}; depended on by ${d.dependents.join(', ') || 'none'}.`),
    ...(findings.length ? ['', '## Findings so far, with their answers', '', ...findings.map((f) => `- ${f.id} (${f.severity}) ${f.title} at ${f.where}: ${f.answer ? (f.answer.fixed ? `fixed in ${f.answer.fixed}` : `answered: ${f.answer.rejected}`) : 'open'}`)] : []),
    '',
    ...ANSWER,
  ]
  return writeBrief(cfg, dir, kind, kind === 'tests' ? testsCommit : tip, range, lines)
}

export { LEVELS, git }
