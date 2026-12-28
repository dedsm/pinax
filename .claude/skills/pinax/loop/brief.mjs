// brief.mjs: the brief of a story, the one next step from the branch's state, and each reviewer's brief. A script, so
// the builder and the reviewers get their facts first and the same facts every time (AC24), and a new session resumes
// at the step the branch names (AC27).
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { REPEAT, repeatsAt } from './now-and-then.mjs'
import { againstLines, designLine, drawBoth, drawnOf, pictureLines } from './design.mjs'
import {
  LEVELS,
  readerEffort,
  SEVERE,
  SEVERITIES,
  SIZES,
  base,
  blobAt,
  builderEffort,
  byTime,
  changeOf,
  classAt,
  commitPatch,
  correctedWhy,
  commits,
  config,
  declarationTable,
  currentStory,
  fetchBase,
  fixNow,
  git,
  head,
  higher,
  isSpec,
  landed,
  landedAs,
  landing,
  launch,
  loopInfo,
  matches,
  namedFor,
  now,
  offText,
  options,
  mergedOutside,
  projectDir,
  readJson,
  readLines,
  recordAt,
  recordsOf,
  rebasedFrom,
  redHeadIn,
  reviewing,
  refuse,
  requestsOf,
  riskNow,
  riskOf,
  run,
  sameChange,
  storyCommits,
  specChange,
  splitOf,
  strayPaths,
  takesRisk,
  trialEffort,
  testsCommitOf,
  testsOnly,
  top,
  treeOf,
  unprovenFixes,
  unprovenOf,
  unprovenWhy,
  writeJson,
} from './lib.mjs'
import { mapOf } from './map.mjs'
import { briefsOf, fetchRecords } from './records.mjs'
import { addedTimeOf, builds, modelTrialBuilds, pairOf, regressionsOf, reports, turnOf } from './tally.mjs'

const ENTRY = `node ${config().home}/loop.mjs`

// The criteria naming the story, by the ids their text opens with, "(ST01, ST38) …" (the config's epic.criteria).
const criteriaOf = (cfg, out, story) => {
  const re = new RegExp(cfg.epic.criteria)
  return (out.criteria || []).filter((c) => {
    const m = String(c.text || '').match(re)
    return Boolean(m) && m[1].split(/[,\s]+/).includes(story.id)
  })
}

// The epic's story, through the launcher's epic reader, the one reader of the epics (EP16's AC112): the story, the
// epic's criteria, and why it is not ready, as the tree has them, or, given `at`, as that commit holds them. A story
// named that is not ready comes with why, beside it.
const epic = (root, cfg, ref, storyId, at = null) => {
  const done = launch(root, cfg, ['epic', ref, ...(storyId ? ['--story', storyId] : []), ...(at ? ['--at', at] : [])])
  try {
    return JSON.parse(done.stdout)
  } catch {
    refuse(`the epic reader gave no JSON for ${ref}: ${(done.stderr || done.stdout).trim().slice(-500)}`)
  }
}

// The size and the risk the agent that wrote the story declared, each with its reason, as the epic reader gives them
// (D-007): the size and its reason; the risk, low, medium or high, and its reason. What refuses the brief is named in
// `missing` (no risk, a level that is none of the three, a risk with no reason); a size with no reason is a gap the
// brief names, since the epics index asks for one only when a story shows a sign.
export const declaredOf = (id, story) => {
  const words = (x) => (typeof x === 'string' && /\w/.test(x) ? x.trim() : null)
  const out = { size: words(story.size), size_reason: words(story.size_reason), risk: words(story.risk), risk_reason: words(story.risk_reason) }
  const line = '`- **Risk**: <low, medium or high>: <why, in a sentence>` after its Size, in a change to the specs that lands before the build (docs/design/epics/index.md, Format; D-007)'
  const missing = !out.risk
    ? [`${id} declares no risk: declare it, ${line}`]
    : !LEVELS.includes(out.risk)
      ? [`${id} declares its risk as "${out.risk}", not low, medium or high: ${line}`]
      : !out.risk_reason
        ? [`${id} declares its risk ${out.risk} with no reason: ${line}`]
        : []
  // A reason is asked of an M story alone (P25): the largest size is where a story holding too much shows.
  const gap = out.size_reason || out.size !== SIZES[SIZES.length - 1]
    ? null
    : `the size ${out.size || 'nowhere'} is declared with no reason: a story that shows a sign of holding too much says why it stays whole on its line, \`- **Size**: ${out.size || '<XS, S or M>'}: <why, in a sentence>\` (docs/design/epics/index.md, Format)`
  return { ...out, missing, gap }
}

// What the brief flags in the spec, and still briefs: a done check long enough to prescribe its proofs
// (sdlc.slim-specs), and one that runs more than the black-box tests and the full check (the epic format's
// "Slicing", EP16's AC11). No line count flags a story: its size is what it risks and holds (AC9).
const flagsOf = (cfg, story, commands) => {
  const flags = []
  const words = String(story.done_when || '').split(/\s+/).filter(Boolean).length
  const most = cfg.specs?.doneWords
  if (most && words > most) {
    flags.push(
      `the done check runs to ${words} words, past ${most}: long enough to prescribe its proofs; state the outcomes and their seams (sdlc.slim-specs)`,
    )
  }
  const beyond = commands.filter((c) => !blackBox(cfg, c))
  if (beyond.length) {
    flags.push(
      `the done check runs ${beyond.map((c) => `\`${c}\``).join(', ')}, beyond the black-box tests and the full check: a story is a vertical slice seen through the binary, its done check the black-box tests that show it and never a crate's own tests (docs/design/epics/index.md, "Slicing")`,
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

// The contexts of the declaration the paths reach, by name, in the declaration's order.
export const contextsOf = (table, paths) =>
  (table?.contexts || []).filter((c) => paths.some((p) => matches(c.paths || [], p))).map((c) => c.name)

// The glossary gap, on the diff (AGENTS.md rule 7, D-010): each changed path in a published part of a context of the
// table, with the part's words and the context's name, when the change leaves the glossary unchanged; none when it
// changes the glossary. A fact for the reviewer, never a refusal: a refactor inside a published file changes no
// published word.
export const glossaryGap = (table, paths) => {
  if (!table?.glossary || paths.includes(table.glossary)) return []
  return paths.flatMap((p) =>
    (table.contexts || []).flatMap((c) =>
      (c.published || []).filter((row) => matches(row.paths || [], p)).map((row) => ({ path: p, what: row.what, context: c.name })),
    ),
  )
}
// The gap in words, each path with its part and context.
export const gapText = (gap) => gap.map((g) => `${g.path} (${g.what}, ${g.context})`).join(', ')

// The reviewers the paths call whatever the risk: each risk row that names a reviewer (the architecture reviewer, on
// the declaration and its check, P14) when a path matches it. Matched on the paths alone, a docs page among them (the
// declaration is one), where the risk leaves the docs out.
export const calledBy = (cfg, paths) => [
  ...new Set((cfg.risk || []).filter((row) => row.reviewer && paths.some((p) => matches(row.paths, p))).map((row) => row.reviewer)),
]

// The reviewers a risk calls for, each with its model: the general one and the docs part at every risk, one on the
// tests before the build for every story with a red (a refactor's tests pass on the code as it is, so it has none
// unless one fails: D-028), at high risk one on the triggered paths (security), and those the paths call.
const reviewersFor = (cfg, level, paths, story = {}) => {
  // The tests reviewer reads every story whose tests commit red proves red, a refactor's too when one fails (D-028).
  const kinds = ['general', 'docs', 'tests', ...(level === 'high' ? ['security'] : []), ...(drawnOf(cfg, paths).length ? ['design'] : []), ...calledBy(cfg, paths), 'closing']
  return kinds.map((kind) => ({ kind, model: reviewerModel(cfg, kind, story) }))
}
// A reviewer's model: the config's for its kind, or a declared trial's that names the story (models.trials, its role
// `reviewer:<kind>`).
export const reviewerModel = (cfg, kind, story = {}) =>
  (cfg.models?.trials || []).find((t) => t.role === `reviewer:${kind}` && t.model && Array.isArray(t.stories) && t.stories.includes(story.id))?.model || cfg.models.reviewers[kind]

// The contexts a story declares, in the declaration's order (D-010).
const storyContexts = (cfg, story, table = declarationTable()) => (table?.contexts || []).filter((c) => (story[cfg.epic?.contexts || 'contexts'] || []).includes(c.name))

// The builder's model and effort: the configured model at its risk's and size's effort, or a declared model trial's
// model, at its effort for the risk when it sets one.
const builderFor = (root, cfg, level, story, past, saved) => {
  const builder = { model: cfg.models.builder.model, effort: builderEffort(cfg, level, story.size) }
  const declared = modelTrialFor(root, cfg, 'builder', story, past, saved, level)
  if (declared) return { model: declared.model, effort: trialEffort(declared.trial, level) || builder.effort, model_trial: declared.trial.name }
  return builder
}

const pairModel = (root, cfg, t, story, past, saved) => {
  const was = briefsOf(root, cfg).find((b) => b.story === story.id)
  const had = (was?.said.models?.trials || []).includes(t.name) ? was.said.models.builder.model : null
  if (had && !was.over) return had
  if (t.ended) return null
  if (saved && was && !was.over) return null
  const pair = pairOf(root, cfg, t, builds(root, cfg, past).landed, { story: story.id })
  if (pair.ended) return null
  return had || turnOf(t, pair, { size: story.size, contexts: storyContexts(cfg, story).map((c) => c.name) })
}

// The declared model trial a role of this story runs in (the config's models.trials, D-030): never one that does not
// take the story's risk; else one that names the story, or one of its size that has counted fewer builds than it asks,
// as the tally counts them (briefed into it, run on its model), and has not ended as a regression. A story briefed into
// a trial stays in it when briefed again at a risk it takes; briefed again at one it does not (its diff raised it), it
// leaves it, and a session still on the trial's model is kept apart as off its brief: the trial never counts a build of
// a risk it does not take. A trial of two models (`beside`) gives the story one of them (tally.mjs turnOf); a story
// briefed again keeps the model it had, in whichever checkout of the clone it was briefed, unless its run is over and
// the trial has ended, and one being built here outside the trial stays outside it. One a decision ended (`ended`)
// takes no story. The trial with the model it gives; null when none.
export const modelTrialFor = (root, cfg, role, story, past, saved, level) => {
  for (const t of cfg.models?.trials || []) {
    if (t.role !== role || !t.name || !t.model || !takesRisk(t, level)) continue
    if (t.beside) {
      const model = pairModel(root, cfg, t, story, past, saved)
      if (model) return { trial: t, model }
      continue
    }
    const given = { trial: t, model: t.model }
    if (t.ended) continue
    if ((saved?.models?.trials || []).includes(t.name)) return given
    if (Array.isArray(t.stories)) {
      if (t.stories.includes(story.id)) return given
      continue
    }
    if (t.sizes && !t.sizes.includes(story.size)) continue
    if (!Number.isFinite(t.builds)) continue
    const theirs = modelTrialBuilds(cfg, t, builds(root, cfg, past).landed)
    if (theirs.length < t.builds && !regressionsOf(root, cfg, theirs).length) return given
  }
  return null
}

// The diff each reviewer reads, bounded so it stays one read (P16): a file's diff is given whole up to the config's
// bounds.file bytes, cut at a line's end past it, and none past bounds.total in all, each one past it named with its
// size and line count alone.
const boundsOf = (cfg) => ({ file: cfg.bounds?.file ?? 32768, total: cfg.bounds?.total ?? 98304, used: 0 })

// The first lines of a text that fit what is left of the bounds: all of them, the first few (cut), or none (shown
// null), with its size in bytes and its line count. A text is bounded by its own bytes; the whole, by what is printed,
// each line costing `extra` bytes more (its number). Written here, since no library bounds a text by bytes at a line.
const take = (bounds, text, extra = 0) => {
  const all = text === '' ? [] : text.replace(/\n$/, '').split('\n')
  const bytes = Buffer.byteLength(text)
  // Room kept for what is printed around a text: its heading, its fences, a diff's opening lines.
  const left = bounds.total - bounds.used - 512
  if (bytes <= bounds.file && bytes + extra * all.length <= left) {
    bounds.used += bytes + extra * all.length
    return { bytes, lines: all.length, shown: all, cut: false }
  }
  let n = 0
  let size = 0
  let cost = 0
  for (const line of all) {
    const more = Buffer.byteLength(line) + 1
    if (size + more > bounds.file || cost + more + extra > left) break
    size += more
    cost += more + extra
    n += 1
  }
  if (!n) {
    // Nothing of it fits: its first line alone passes a file's bound, or the whole has reached its own, and then every
    // text after it is left out too, however small.
    const long = all.length > 0 && Buffer.byteLength(all[0]) + 1 > bounds.file
    if (!long) bounds.used = bounds.total
    return { bytes, lines: all.length, shown: null, cut: false, long }
  }
  bounds.used += cost
  return { bytes, lines: all.length, shown: all.slice(0, n), cut: true }
}

// A fence longer than any run of backticks in what it holds, so a Markdown file or a diff of one stays inside it.
const fenceFor = (lines) => '`'.repeat(Math.max(3, ...lines.flatMap((l) => [...l.matchAll(/`+/g)].map((m) => m[0].length + 1))))
const linesOf = (n) => `${n} ${n === 1 ? 'line' : 'lines'}`
const fenced = (lines, info = '') => {
  const f = fenceFor(lines)
  return [`${f}${info}`, ...lines, f]
}

// The story's own section of its epic, as the checkout has it, at the lines the epic reader gives (its heading to its
// last line): its first line's number and its text; empty when the reader gives none or the file cannot be read.
const sectionOf = (root, record) => {
  const at = record.story.section
  let text = ''
  try {
    text = fs.readFileSync(path.resolve(root, record.epic_path || ''), 'utf8')
  } catch {
    return { from: 0, text: '' }
  }
  if (!at?.start || !at?.end) return { from: 0, text: '' }
  return { from: at.start, text: text.split('\n').slice(at.start - 1, at.end).join('\n') }
}

// The diff of a reviewer's range, inlined under the config's bounds: each file's diff whole, cut at
// a line's end, or left out, each one cut or left out named with the git diff that shows the rest; the brief's text
// before it counts toward the whole. The paths the gate
// does not measure (lock files, generated files, the docs) come after the code and the tests.
const diffOf = (root, cfg, range, before = []) => {
  const bounds = boundsOf(cfg)
  // The whole is the brief: what it says before the diff counts.
  bounds.used = Buffer.byteLength(before.join('\n'))
  const names = (git(['diff', '--no-renames', '--name-only', '-z', range], { cwd: root, allow: true }) || '').split('\0').filter(Boolean)
  const skip = new RegExp(cfg.measure.skip)
  const ordered = [...names.filter((n) => !skip.test(n)), ...names.filter((n) => skip.test(n))]
  const shown = []
  const named = []
  const quote = (p) => (/^[\w./@+-]+$/.test(p) ? p : `'${p.replace(/'/g, `'\\''`)}'`)
  for (const name of ordered) {
    const command = `\`git diff ${range} -- ${quote(name)}\``
    const text = git(['diff', '--no-renames', range, '--', name], { cwd: root, allow: true })
    if (text === null) {
      named.push(`- \`${name}\`: its diff could not be read here: ${command}`)
      continue
    }
    const got = take(bounds, `${text}\n`)
    if (got.long) named.push(`- \`${name}\`: left out, ${got.bytes} bytes, ${linesOf(got.lines)} of diff, its first line alone past ${bounds.file} bytes: ${command} shows it`)
    else if (!got.shown) named.push(`- \`${name}\`: left out, ${got.bytes} bytes, ${linesOf(got.lines)} of diff, past ${bounds.total} bytes in all: ${command} shows it`)
    else {
      shown.push(...got.shown)
      if (got.cut) named.push(`- \`${name}\`: cut at line ${got.shown.length} of its ${got.lines} lines of diff (${got.bytes} bytes), its first ${bounds.file} bytes at most: ${command} shows the rest`)
    }
  }
  return [
    `## The diff`,
    '',
    `\`git diff ${range}\`, ${names.length} files, inlined: each file's diff whole up to ${bounds.file} bytes, cut at a line's end past it, and none past ${bounds.total} bytes in all; the code and the tests first.${named.length ? ' Each file cut or left out is named after it, with the command that shows the rest.' : ''}`,
    '',
    ...(shown.length ? fenced(shown, 'diff') : ['No change in the range.']),
    ...(named.length ? ['', ...named] : []),
  ]
}

// The story as the base declares it, whether it is ready, its risk at its floors and the builder's model and effort:
// what the brief records and what `start` sets the session at, computed once for both. Writes nothing. The epic reader
// says whether the story is ready, as the checkout has it, and gives its size, its risk, each with its reason, and its
// done check as the base holds them (`--at`), so no builder sizes or rates its own story by changing its epic in the
// checkout (D-007); a story the checkout has marked done keeps the brief it was built from.
const planOf = (root, cfg, args, usage) => {
  const [ref, storyArg] = args
  if (!ref) refuse(usage)
  const out = epic(root, cfg, ref, storyArg)
  const saved = storyArg ? readJson(path.join(recordsOf(root, cfg, storyArg), 'brief.json')) : null
  const doneHere = out.story?.status === 'done'
  if (out.not_ready && !(doneHere && saved)) {
    return { status: 1, text: `not ready:\n${out.not_ready.map((r) => `  - ${r}`).join('\n')}` }
  }
  if (doneHere) return planFrom(root, cfg, out, saved.story, saved.criteria, saved, { ...saved.declared, missing: [], gap: null }, saved.risk?.spec || null, saved.done_commands)
  const at = base(root, cfg, out.story.id)
  const based = epic(root, cfg, out.epic || ref, out.story.id, at)
  if (!based.story) {
    // The reader says why it gives no story at the base (the epic's own problems among them); the remedy follows.
    const why = [...(based.not_ready || []), `${out.story.id} is in no epic on the base as the reader gives it: a change to the specs lands a story, its size and its risk before its build`]
    return { status: 1, text: `not ready:\n${why.map((r) => `  - ${r}`).join('\n')}` }
  }
  const declared = declaredOf(out.story.id, based.story)
  if (declared.missing.length) return { status: 1, text: `not ready:\n${declared.missing.map((r) => `  - ${r}`).join('\n')}` }
  const floor = contextFloor(root, cfg, based.story, at)
  if (floor && LEVELS.indexOf(declared.risk) < LEVELS.indexOf(floor.level)) {
    return { status: 1, text: `not ready:\n  - ${out.story.id} declares its risk ${declared.risk}, but ${floor.why}, which sets its floor at ${floor.level}: declare ${floor.level} at least, with its reason, in a change to the specs that lands before the build (docs/design/epics/index.md, Format; ${floor.cite})` }
  }
  const story = { ...out.story, size: declared.size || out.story.size }
  return planFrom(root, cfg, out, story, criteriaOf(cfg, out, story), saved, declared, based.story.spec_risk || null, based.story.done_commands || [])
}

// The floor a story's Contexts line already shows. A story's Contexts are its own declaration, which a floor may read
// (D-010, P61); no list of paths predicts a trigger before the code. Two floors: a context whose crate a high row of
// the risk table holds whole sets high, held by the base or not; and (P39) a context whose crate the base does not hold
// is a crate the story creates, with its generated clippy.toml, which the risk table's row of the declaration and its
// check raises to its level. Null when none does.
const contextFloor = (root, cfg, story, at) => {
  const names = story[cfg.epic?.contexts || 'contexts'] || []
  const declared = (declarationTable()?.contexts || []).filter((c) => names.includes(c.name) && c.crate)
  // A path no row names narrower than a crate: `<crate>/**` matches it, a row of a file or a folder of the crate does not.
  const whole = declared.flatMap((c) => riskOf(cfg, [`${c.crate}/Cargo.toml`]).triggers.filter((t) => t.level === 'high').map((t) => ({ c, row: t.trigger })))
  if (whole.length) {
    return { level: 'high', cite: 'D-010', why: `its Contexts name ${whole.map(({ c, row }) => `${c.name} (${c.crate}), which the risk table's row "${row}" holds whole`).join(', ')}` }
  }
  const created = declared.filter((c) => !git(['ls-tree', '-d', '--name-only', at, '--', c.crate], { cwd: root, allow: true }))
  if (!created.length) return null
  const raised = riskOf(cfg, created.map((c) => `${c.crate}/clippy.toml`))
  if (raised.level === 'low') return null
  return { level: raised.level, cite: 'P39', why: `its Contexts name ${created.map((c) => `${c.name} (${c.crate})`).join(', ')}, whose crate the base does not hold, so its diff creates ${created.length > 1 ? 'them' : 'it'} and ${created.length > 1 ? 'their' : 'its'} generated clippy.toml (${raised.triggers.map((t) => t.trigger).join('; ')})` }
}

// The rest of the plan, from the story and its calls: its risk at its floors; the builder.
const planFrom = (root, cfg, out, story, criteria, saved, declared, spec, doneCommands) => {
  const at = base(root, cfg, story.id)
  // The risk the story declares, raised by its floors (what the diff already triggers, a spec's own Risk: as the base
  // has it), and never by a list of paths: before the code the declared call is the prediction (D-007, D-010).
  // The story's own base: right after another story landed, before this one has a brief, that story's diff is not this one's.
  const changed = changeOf(root, cfg, at).flatMap((c) => c.files)
  const deleted = [...new Set(changed.filter((f) => f.status === 'D').map((f) => f.path))]
  const fromDiff = riskOf(cfg, [...new Set(changed.map((f) => f.path))], deleted)
  const level = [declared.risk || 'low', fromDiff.level, spec || 'low'].reduce(higher, 'low')
  const past = reports(root, cfg).filter((r) => r.story !== story.id)
  const builder = builderFor(root, cfg, level, story, past, saved)
  return { out, saved, story, criteria, declared, doneCommands, at, changed, fromDiff, spec, level, past, builder }
}

export const brief = async (args) => {
  const root = top()
  const cfg = config()
  // A model trial's builds are counted over every machine's: with origin out of reach, as this clone last fetched them.
  const { why: behind } = fetchRecords(root, cfg)
  const plan = planOf(root, cfg, args, 'usage: brief <epic> [<story>]')
  if (plan.status) return plan
  const { out, saved, story, criteria, declared, doneCommands, changed, fromDiff, spec, level } = plan
  const table = declarationTable()
  const declaredContexts = storyContexts(cfg, story, table)
  const contexts = declaredContexts.map((c) => c.name)
  const gaps = declared.gap ? [declared.gap] : []
  const triggers = fromDiff.triggers

  const record = {
    epic: out.epic,
    epic_path: out.path ? path.relative(root, path.resolve(root, out.path)) : saved?.epic_path || null,
    story,
    criteria: criteria.map((c) => ({ label: c.label, tag: c.tag, text: c.text })),
    // Each command of the done check the reader gives that the gate may run (the config's doneCommand form).
    done_commands: [...new Set(doneCommands.filter((c) => new RegExp(cfg.doneCommand).test(c)))],
    contexts,
    gaps,
    declared: { size: declared.size, size_reason: declared.size_reason, risk: declared.risk, risk_reason: declared.risk_reason },
    risk: { level, declared: declared.risk, reason: declared.risk_reason, diff: fromDiff.level, spec, triggers },
    models: {
      builder: plan.builder,
      // The reviewers paths call, from the diff's paths alone.
      reviewers: reviewersFor(cfg, level, [...new Set(changed.map((f) => f.path))], story),
      // The declared model trials the story runs in, by name (D-030): the tally counts it in them, not apart.
      trials: [
        ...(plan.builder.model_trial ? [plan.builder.model_trial] : []),
        ...(cfg.models?.trials || []).filter((t) => String(t.role).startsWith('reviewer:') && Array.isArray(t.stories) && t.stories.includes(story.id)).map((t) => t.name),
      ],
    },
    loop: loopInfo(),
    at: now(),
  }
  record.flags = flagsOf(cfg, story, record.done_commands)
  // A story of an epic that is one of the loop's own files changes the loop: its builder is given the loop's map, which
  // map.mjs generates from the code, to read the lines it needs (D-034, reversing D-024 for the loop's own stories).
  const map = path.join(cfg.home, 'map.md')
  if (record.epic_path && matches(cfg.loopPaths || [], record.epic_path) && fs.existsSync(path.join(root, map))) {
    record.map = map
    // A map the checkout's loop no longer gives is named stale, never handed over as the code's.
    record.map_fresh = fs.readFileSync(path.join(root, map), 'utf8') === mapOf(path.join(root, cfg.home))
  }
  const section = sectionOf(root, record)
  writeJson(path.join(recordsOf(root, cfg, story.id), 'brief.json'), record)
  record.next = state(root, cfg, story.id)
  writeJson(path.join(recordsOf(root, cfg, story.id), 'brief.json'), record)
  const text = [
    `${story.id}: ${story.title} (${story.size}, risk ${level}${spec ? `, the spec says ${spec}` : ''}; contexts: ${contexts.join(', ') || 'none the declaration names'})`,
    `size ${declared.size}, ${declared.size_reason ? `as declared: ${declared.size_reason}` : 'declared with no reason'}`,
    `risk ${declared.risk}, as declared: ${declared.risk_reason}`,
    ...(story.refactor ? [`refactor: ${story.refactor}: it changes no behaviour, so its tests, when it has any, pass on the code as it is and it has no red; the gate refuses an edit to a black-box test or a golden it did not add, a test file it only adds lines to named for the reviewer`] : []),
    `criteria: ${record.criteria.map((c) => c.label).join(', ') || 'none'}`,
    `done check: ${record.done_commands.join('; ') || 'no commands'}`,
    ...(story.design ? [designLine(cfg, story.design)] : []),
    ...gaps.map((g) => `gap: ${g}`),
    ...record.flags.map((f) => `flag: ${f}`),
    ...triggers.map((t) => `trigger: ${t.trigger} (${t.level}): ${t.paths.slice(0, 5).join(', ')}${t.paths.length > 5 ? ', …' : ''}`),
    `builder: ${record.models.builder.model} at effort ${record.models.builder.effort}${record.models.builder.model_trial ? ` (the model trial ${record.models.builder.model_trial})` : ''}; reviewers: ${record.models.reviewers.map((r) => `${r.kind} (${r.model})`).join(', ')}`,
    ...(behind ? [`records: origin could not be reached (${behind}): a model trial's builds are counted from what the clone has, and may be behind`] : []),
    ...(record.map
      ? [
          record.map_fresh
            ? `map: ${record.map}: each file of the loop, what it does, and its exported functions with their lines`
            : `map: ${record.map} is stale: the loop's code has changed since it was written (node ${path.join(cfg.home, 'map.mjs')} --write)`,
        ]
      : []),
    `loop: ${record.loop.source} ${record.loop.commit || ''} ${record.loop.digest.slice(0, 12)}`,
    '',
    ...(section.text
      ? [`section: ${record.epic_path}, lines ${section.from}–${section.from + section.text.split('\n').length - 1}`, '', section.text]
      : [`section: not found in ${record.epic_path || `the epic ${record.epic}`}`]),
  ].join('\n')
  return { data: record, text, story: story.id, fields: { risk: level } }
}

// The command line that starts a story's build session (EP16's AC91, P36): `claude` at the model and the effort its
// brief sets the builder, `/pinax:feat <epic> <story>` its first message. Nothing inside a session changes its effort,
// so the brief's effort holds only when the session starts at it. It refuses a story the brief
// would, and writes nothing: the session briefs the story itself.
const quoted = (word) => (/^[A-Za-z0-9_./:=@%+-]+$/.test(word) ? word : `'${word.replace(/'/g, `'\\''`)}'`)
export const start = async (args) => {
  if (!args[1]) refuse('usage: start <epic> <story>')
  const root = top()
  const cfg = config()
  // Its output is a command line and nothing more: the session's own brief says when the count may be behind.
  fetchRecords(root, cfg)
  const plan = planOf(root, cfg, args, 'usage: start <epic> <story>')
  if (plan.status) return plan
  const { builder } = plan
  const argv = ['claude', '--model', builder.model, '--effort', builder.effort, `/pinax:feat ${plan.out.epic} ${plan.story.id}`]
  // The installed SessionStart hook is silent with SKIP_PINAX_HOOK set: a build session never needs it (D-040).
  const env = { SKIP_PINAX_HOOK: '1' }
  const line = [...Object.entries(env).map(([k, v]) => `${k}=${v}`), ...argv.map(quoted)].join(' ')
  return {
    data: { epic: plan.out.epic, story: plan.story.id, model: builder.model, effort: builder.effort, ...(builder.model_trial ? { model_trial: builder.model_trial } : {}), env, argv, line },
    text: line,
  }
}

// The story's review records, oldest first: each round of reviewers at one commit, with their findings and answers.
export const reviewRecords = (root, cfg, story) => {
  const dir = recordsOf(root, cfg, story)
  let names = []
  try {
    // Named by the tree reviewed (D-030), or by the commit, as records written before were.
    names = fs.readdirSync(dir).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
  } catch {
    return []
  }
  return names
    .map((n) => ({ file: n, ...readJson(path.join(dir, n), {}) }))
    .sort(byTime)
}
export const findingsOf = (records) => records.flatMap((r) => (r.reviews || []).flatMap((v) => v.findings || []))
// The low findings of the closing reviewer that nothing answered: noted, asking for no answer and holding nothing (D-062).
export const notedOf = (records) => findingsOf(records.map((r) => ({ reviews: (r.reviews || []).filter((v) => v.kind === 'closing') }))).filter((f) => f.severity === 'low' && !f.answer)
// Those that wait for an answer.
export const openOf = (records) => {
  const noted = new Set(notedOf(records))
  return findingsOf(records).filter((f) => !f.answer && !noted.has(f))
}
// The general reviewers' re-rating of the size and the risk from the code, as review recorded it; null before. Of
// several, the one that rates the risk highest (the latest among equals), so a general review briefed again never
// takes away what an earlier one made due (D-007).
export const reratingOf = (records) =>
  records
    .flatMap((r) => (r.reviews || []).filter((v) => v.kind === 'general' && v.rerating))
    .sort((a, b) => LEVELS.indexOf(a.rerating.risk) - LEVELS.indexOf(b.rerating.risk) || byTime(a, b))
    .map((v) => v.rerating)
    .pop() || null
// What the tests reviewer found.
export const testsFindings = (records) => findingsOf(records.map((x) => ({ reviews: (x.reviews || []).filter((v) => v.kind === 'tests') })))

// The commits of a change made after a review record's: those after the commit it was made at, found by its head or,
// through a rebase that left the change as it was, by its patch-id; the whole change when neither finds it, so a
// rebase that altered it asks again rather than less.
// A review made at the change's last commit is found, past a rebase onto a base another lane moved, by that commit's
// own patch-id too: the range from the base then holds the other lane's commits, which no review read (AC93).
const sinceReview = (root, from, list, record) => {
  let at = list.findIndex((c) => c.sha === record.head || (c.stands_for && c.stands_for === record.head))
  // A review kept by its tree (D-030) is of the commit with that tree: its own, or the squash push made of it.
  if (at < 0 && record.tree) at = list.findLastIndex((c) => c.tree === record.tree)
  if (at < 0) at = list.findIndex((c) => sameChange(root, from, record, c.sha))
  if (at < 0 && record.head) {
    const own = commitPatch(root, record.head)
    if (own) at = list.findIndex((c) => commitPatch(root, c.sha) === own)
  }
  return at < 0 ? list : list.slice(at + 1)
}
// Whether a finding `which` takes in was fixed by a commit after `record` (a review; with none, any fixed one is): the
// commit that holds its fix now (fixNow), among the commits after the review.
const fixedSince = (root, from, list, records, record, which) => {
  const fixes = findingsOf(records).filter((f) => which(f) && f.answer?.fixed).map((f) => fixNow(root, list, f.answer)).filter(Boolean)
  if (!fixes.length) return false
  if (!record) return true
  const after = new Set(sinceReview(root, from, list, record).map((c) => c.sha))
  return fixes.some((sha) => after.has(sha))
}
const lastWith = (records, kind) => [...records].reverse().find((r) => (r.reviews || []).some((v) => v.kind === kind))

// The reviewers a fix calls again (P27): each one a risk row names whose latest review is followed by a commit that
// touches the row's paths (the architecture reviewer, on the declaration, its check or a decision record), with the
// paths and the head of that review. A commit `spared` takes in calls none.
export const calledAgain = (root, cfg, from, list, records, spared = () => false) => {
  const out = []
  for (const row of (cfg.risk || []).filter((r) => r.reviewer)) {
    if (out.some((a) => a.kind === row.reviewer)) continue
    const last = lastWith(records, row.reviewer)
    if (!last) continue
    const paths = [...new Set(sinceReview(root, from, list, last).filter((c) => !spared(c, row)).flatMap((c) => c.files.map((f) => f.path)))].filter((p) => matches(row.paths, p))
    if (paths.length) out.push({ kind: row.reviewer, head: last.head, paths })
  }
  return out
}

// In a change to the specs alone, the commits that call no reviewer again (AC124g): one that answers low findings and no
// other, whoever made them, and changes none of the paths the reviewer's risk row names as always read again (its
// `always`: the declaration). A commit that answers no finding is read, as a fix of a medium or higher finding is.
const lowFixes = (root, list, records) => {
  const answers = new Map()
  for (const f of findingsOf(records)) {
    const sha = f.answer?.fixed ? fixNow(root, list, f.answer) : null
    if (sha) answers.set(sha, [...(answers.get(sha) || []), f.severity])
  }
  return (c, row) => (answers.get(c.sha) || ['none']).every((s) => s === 'low') && !c.files.some((f) => matches(row.always || [], f.path))
}

// A kind's latest review, with the record it is in; null before any.
const latest = (records, kind) =>
  records
    .flatMap((record) => (record.reviews || []).filter((v) => v.kind === kind).map((review) => ({ record, review })))
    .sort((a, b) => byTime(a.review, b.review))
    .pop() || null
// A commit of the change as the branch holds it: itself, or the squash whose conflict a rebase had settled by hand, read
// as a commit of its own (lib.mjs unsquash).
const heldAs = (c) => (c.hand ? c.settled : c.sha)
const filesOf = (c) => (c.hand || c.files).map((f) => f.path)
// The commits a brief gives its reviewer, by id: kept with its review, so a later step knows what no reviewer read.
const commitIds = (list) => list.flatMap((c) => [c.sha, ...[c.stands_for, c.settled].filter(Boolean)])
// The commits of the change a review did not read: those neither in the commits it was given nor, after a rebase, one of
// them with its patch, each it was given and the branch no longer holds standing for one commit that does: a patch it read
// that comes back after its revert is a commit it did not read. A review of the same tree read all up to it (a squash or a reword, D-030); one recorded before the
// commits were kept is placed by its head.
const unreadOf = (root, from, list, { record, review }) => {
  if (!Array.isArray(review.commits)) return sinceReview(root, from, list, record)
  const at = record.tree ? list.findLastIndex((c) => !c.hand && c.tree === record.tree) : -1
  const ids = new Set(review.commits)
  const rest = list.slice(at + 1).filter((c) => !ids.has(c.stands_for) && !ids.has(c.settled) && (c.hand || !ids.has(c.sha)))
  if (!rest.length) return rest
  const held = new Set(commitIds(list))
  const gone = review.commits.filter((sha) => !held.has(sha)).map((sha) => commitPatch(root, sha))
  return rest.filter((c) => {
    const at = gone.indexOf(commitPatch(root, heldAs(c)) || undefined)
    if (at >= 0) gone.splice(at, 1)
    return at < 0
  })
}

// The commits a rebase made of ones a reviewer was given, the tests reviewer too, or an answer names, each by the commit it
// was: no reviewer's work again but the closing one's, which reads what the rebase made of each (D-069).
const rebasesOf = (root, list, records) => {
  const given = [...new Set([...records.flatMap((x) => (x.reviews || []).flatMap((v) => v.commits || (v.kind === 'tests' ? [x.head] : []))), ...findingsOf(records).map((f) => f.answer?.fixed).filter(Boolean)])]
  const held = new Set(commitIds(list))
  const gone = given.filter((sha) => !held.has(sha))
  return new Map(
    list.flatMap((c) => {
      if (c.hand) return c.was ? [[c.sha, c.was]] : []
      const was = gone.filter((sha) => rebasedFrom(root, sha, c.sha)).pop()
      return was && commitPatch(root, was) !== commitPatch(root, c.sha) ? [[c.sha, was]] : []
    }),
  )
}

// The commits made after a review: those it did not read, but for what a rebase made of one it did.
const laterThan = (root, from, list, x, rebased) => unreadOf(root, from, list, x).filter((c) => !(x.review.commits || []).includes(rebased.get(c.sha)) && !(c.hand && rebased.has(c.sha)))

// The one round of a build's reviews: the commits a reviewer read once every reviewer those call had read, and the
// change's risk as they and the general reviewer's re-rating make it. A fix after it calls no reviewer the round had none
// of but on the declaration (readsOwed): the closing reviewer asks what that one would have. Until then the round is the whole change, so code written
// after a reviewer run early calls the reviewers its paths name.
const roundOf = (root, cfg, said, from, mine, after, rebased) => {
  const reviews = after
    .flatMap((record) => (record.reviews || []).filter((v) => !['tests', 'closing'].includes(v.kind)).map((review) => ({ record, review })))
    .sort((a, b) => byTime(a.review, b.review))
  const ran = new Set()
  for (const x of reviews) {
    ran.add(x.review.kind)
    const later = new Set(laterThan(root, from, mine, x, rebased))
    const read = mine.filter((c) => !later.has(c))
    const round = read.length ? calledFor(root, cfg, said, read, after) : null
    if (round?.kinds.every((k) => ran.has(k))) return round
  }
  return calledFor(root, cfg, said, mine, after)
}
// The reviewers a round of these commits calls, and their risk.
const calledFor = (root, cfg, said, commits, after) => {
  const paths = commits.flatMap(filesOf)
  const level = riskNow(root, cfg, said, commits, reratingOf(after)).level
  return {
    commits,
    level,
    // The security reviewer starts beside the general one when the risk is high before any re-rating (as declared, or at a
    // floor the diff's paths or the spec set, which no re-rating lowers); where the general reviewer's re-rating alone
    // makes it high, the level is high only once that review is in, and security comes after it (AC124b).
    kinds: [
      'general',
      ...(touchesDocs(cfg, paths) ? ['docs'] : []),
      ...(level === 'high' ? ['security'] : []),
      // What the browser draws, or the words it is given: a reviewer looks at the screens (D-047).
      ...(drawnOf(cfg, paths).length ? ['design'] : []),
      ...calledBy(cfg, paths),
    ],
  }
}

// What a build still owes a reader once its round's findings are answered (D-062): the closing read, once, of every commit
// some reviewer of the round did not read; after it, of the commits that are neither a fix of its own medium and low
// findings nor a change of documents alone, or that fix a critical or high finding of its own, or that a rebase changed;
// and, of the commits it is
// not given, a reviewer a risk row names for those that touch the row's paths (the declaration, its check, a decision
// record). A commit that changes what such a row says is always read again (its `always`: the declaration) is that
// reviewer's before any closing read, whatever it answers (`before`); one a rebase made of a commit it read is not.
const documentsAlone = (cfg, c) => {
  const tests = new RegExp(cfg.testPaths)
  return filesOf(c).every((p) => !tests.test(p) && (matches(cfg.docsPaths || [], p) || matches(cfg.documents || [], p)))
}
const readsOwed = (root, cfg, from, mine, after, round, rebased) => {
  const closing = latest(after, 'closing')
  const touches = (c, paths) => filesOf(c).some((p) => matches(paths || [], p))
  // Each reviewer a row names, on the commits that change its `always`, beside those `owes` takes in that touch its paths;
  // none the round still waits for, whose first read is of the whole change.
  const calledOn = (owes) =>
    (cfg.risk || []).filter((row) => row.reviewer).flatMap((row) => {
      const last = latest(after, row.reviewer)
      if (!last && round.kinds.includes(row.reviewer)) return []
      const always = new Set((last ? laterThan(root, from, mine, last, rebased) : mine).filter((c) => touches(c, row.always)))
      const unread = new Set(last ? unreadOf(root, from, mine, last) : mine)
      const commits = mine.filter((c) => always.has(c) || (unread.has(c) && owes(c) && touches(c, row.paths)))
      return commits.length ? [{ kind: row.reviewer, commits, before: always.size > 0, paths: [...new Set(commits.flatMap(filesOf))].filter((p) => matches(row.paths, p)) }] : []
    })
  if (!closing) {
    const read = round.kinds.map((kind) => latest(after, kind)).filter(Boolean)
    const unread = new Set(read.length ? read.flatMap((x) => unreadOf(root, from, mine, x)) : mine)
    return { first: true, commits: mine.filter((c) => unread.has(c) || rebased.has(c.sha)), spared: [], called: calledOn(() => false) }
  }
  const answers = new Map()
  for (const v of after.flatMap((x) => x.reviews || [])) {
    for (const f of v.findings || []) {
      const sha = f.answer?.fixed ? fixNow(root, mine, f.answer) : null
      if (sha) answers.set(sha, [...(answers.get(sha) || []), { own: v.kind === 'closing', severe: SEVERE.has(f.severity) }])
    }
  }
  const spared = (c) => {
    if (rebased.has(c.sha)) return false
    const fixes = answers.get(c.sha) || []
    if (fixes.some((f) => f.own && f.severe)) return false
    return documentsAlone(cfg, c) || (fixes.length > 0 && !c.hand && fixes.every((f) => f.own))
  }
  const since = unreadOf(root, from, mine, closing)
  const commits = since.filter((c) => !spared(c))
  const given = after.flatMap((x) => (x.reviews || []).filter((v) => v.kind === 'closing').flatMap((v) => v.read || []))
  const asked = new Set(unreadOf(root, from, mine, { record: {}, review: { commits: given } }))
  return { first: false, commits, spared: since.filter((c) => !commits.includes(c)), called: calledOn((c) => asked.has(c) && !commits.includes(c)) }
}

// The answers whose fix the branch holds no more (dropped, or amended where it stood; one a rebase changed is held):
// stale, answered again before ready (AC95), a change to the specs alone's as a story's. Null when none is.
const staleOf = (root, list, all) => {
  const stale = all.filter((f) => f.answer?.fixed && !fixNow(root, list, f.answer))
  if (!stale.length) return null
  return go(
    'fix',
    `stale ${stale.length > 1 ? 'answers' : 'answer'}: ${stale.map((f) => `${f.id}'s fix ${f.answer.fixed.slice(0, 12)}`).join(', ')}, which the branch no longer holds: answer ${stale.length > 1 ? 'each' : 'it'} again with the commit that fixes it now, or in writing`,
    `${ENTRY} review answer ${stale[0].id} --fixed <commit>`,
  )
}

// Whether the change touches the docs, so the docs part of the review is due.
// The specs are skipped.
const touchesDocs = (cfg, paths) =>
  paths.some((p) => matches(cfg.docsPaths || [], p) && !matches(cfg.docsSkip || [], p))

// A step that starts reviewers names their kinds too (`kinds`, in the order they are started), each a brief the next step
// writes beforehand: the gate writes them all, as `review brief` does.
const go = (step, why, run = null, kinds = null) => {
  const out = { step, why, run: run || (step === 'stop' ? null : `${ENTRY} ${step === 'review-tests' ? 'review run' : step}`) }
  const named = kinds || (step === 'review-tests' ? ['tests'] : null)
  return named?.length ? { ...out, kinds: named } : out
}
// From a passed gate on, one command does what is owed until something comes back to the build (send.mjs, D-069): each
// step it takes is still named, so a build sees where its change is.
const SEND = `${ENTRY} send`
// The reviewers owed, each kind passed by the site that calls it.
const reviewGo = (why, kinds) => go('review', why, SEND, kinds)

// Whether HEAD is what the story's pull request was made from, as its push recorded it; null otherwise.
export const sentAt = (dir, tip) => {
  const pushed = readJson(path.join(dir, 'push.json'))
  return pushed?.pr && !pushed.pending && pushed.head === tip ? pushed : null
}
// CI's record of the very head the pull request holds; null before it is looked at.
export const ciAt = (dir, pushed) => {
  const ci = readJson(path.join(dir, 'ci.json'))
  return ci && ci.head === pushed.head && ci.checked === pushed.pr_head ? ci : null
}
// The jobs that failed in a CI record's runs, a run still going among them; none of a run that ended badly only for jobs that never ran.
export const failedJobs = (ci) => (ci?.runs || []).flatMap((r) => (r.starved ? [] : (r.jobs || []).filter((j) => j.failed)))
// A failed job as a line says it: its name, and its failed tests.
export const jobText = (j) => `${j.name} failed${j.failed?.length ? `: ${j.failed.join(', ')}` : ''}`
// What of a done check's `--nix` CI does not run (the launcher's macPaths command), and its record at a head, kept by the
// head's tree: null when the story asks none.
export const macPathsDue = (cfg, said) => (said?.done_commands || []).includes(`${cfg.launcher} ${[...cfg.commands.check, ...cfg.commands.nix].join(' ')}`)
export const MAC_PATHS = 'mac-paths'
const macPathsAt = (root, dir, sha) => recordAt(dir, MAC_PATHS, root, sha)
// What came back of the head that was sent, beside its reviewers' findings: a CI run that failed, and what of `--nix` runs
// here; the jobs that failed so far in a run that has not answered; and which of the two has not answered.
export const answersAt = (root, cfg, dir, story, tip, said) => {
  const pushed = sentAt(dir, tip)
  if (!pushed) return { failed: [], sofar: [], open: [] }
  const ci = cfg.ci ? ciAt(dir, pushed) : null
  const mac = macPathsDue(cfg, said) ? macPathsAt(root, dir, pushed.pr_head) : null
  const repeats = repeatsAt(root, cfg, dir, story, tip)
  const where = String(pushed.pr_head).slice(0, 12)
  return {
    failed: [
      ...(ci?.ok === false ? [`CI failed at ${where}: ${(ci.why || []).join('; ')}`] : []),
      ...(mac && !mac.ok ? [`${cfg.launcher} ${cfg.commands.macPaths.join(' ')} failed at ${where}: ${mac.tail.at(-1) || `exit ${mac.exit}`}`] : []),
      ...repeats.failed,
    ],
    sofar: ci?.ok === null ? failedJobs(ci).map((j) => `CI at ${where}: ${jobText(j)}`) : [],
    open: [...(cfg.ci && (!ci || (ci.ok === null && !ci.update)) ? ['CI'] : []), ...(macPathsDue(cfg, said) && !mac ? [MAC_PATHS] : []), ...(repeats.owed.length ? [REPEAT] : [])],
  }
}
// The step that mends what came back, one list: the open findings and what failed; null with nothing. The round is over
// once its reviewers have answered with a finding open, whatever CI still runs (D-069); with none open, send goes on until CI
// has answered.
const mend = (root, cfg, story, dir, tip, said, open) => {
  const { failed, sofar, open: going } = answersAt(root, cfg, dir, story, tip, said)
  if (!open.length && !failed.length) return null
  const why = [
    ...(open.length ? [`findings open: ${open.map((f) => f.id).join(', ')}: fix each in a commit or answer it in writing`] : []),
    ...[...failed, ...(open.length ? sofar : [])].map((f) => `${f}: fix it in a commit of its own${isSpec(story) ? '' : ` with the Story: ${story} trailer`}`),
  ].join('; ')
  if (going.length && !open.length) return go('ci', `${going.join(' and ')} ${going.length > 1 ? 'have' : 'has'} not answered yet; so far, ${why}`, SEND)
  return go('fix', `${why}; then gate, and send`, open.length ? `${ENTRY} review answer <id>` : 'git commit')
}
// A change not sent yet whose base moved is brought onto it before anyone reads it, so nobody reads it twice;
// one the base already holds by its patches, pushed by hand, has nothing to send.
export const behind = (root, cfg, dir, tip) =>
  sentAt(dir, tip) || run(['git', 'merge-base', '--is-ancestor', cfg.base, tip], { cwd: root }).status === 0 || !/^\+/m.test(run(['git', 'cherry', cfg.base, tip], { cwd: root }).stdout)
    ? null
    : go('rebase', `${cfg.base} has moved past where HEAD left it: rebase onto it, then gate, and send`, `git rebase ${cfg.base}`)

// The gate, once the base was asked where it is: one that moved is named before a check runs on a tree that cannot be sent.
const gateGo = (root, cfg, dir, tip, why) => {
  fetchBase(root, cfg)
  return behind(root, cfg, dir, tip) || go('gate', why)
}

// Why a reviewer is called again: the paths a fix after its review touched.
const againWhy = (a) =>
  `a fix since the ${a.kind} review at ${a.head.slice(0, 12)} changes ${a.paths.join(', ')}: the ${a.kind} reviewer reads the fixes since`

// Whether CI's record leaves the verdict open: a run still going, or one rerun for a job that never ran; why, or null.
const ciOpen = (ci) => (ci.ok === null || (ci.running && ci.ok !== false) ? ci.open || 'still running' : null)

// A red CI run of a head the base holds (pushed there by hand): its fix is one of landed code, a commit of its own carrying
// the story's trailer and Fixes-story:, as the tally counts one, then built as the story is (AC93). A change to the specs
// alone stops for David. A pull request's red run is ordinary news, mended with the findings (D-069).
const redCi = (story, where, ci) => {
  const failed = `CI failed at ${where}: ${(ci.why || []).join('; ')}`
  if (isSpec(story)) return go('stop', `${failed}: fix it in a commit of its own before the next story`)
  return go(
    'fix',
    `${failed}: fix it in a commit of its own carrying Story: ${story} and Fixes-story: ${story} (git commit -m … -m "Story: ${story}" --trailer "Fixes-story: ${story}"); then gate, and send`,
    'git commit',
  )
}

// Where the fix of a red head begins: the red head itself when the base HEAD left (its merge-base with the base) is
// under it, as a pull request's red head always is (D-026); else that base, which holds the red head (pushed to the base
// before D-026, or by hand) and, after a rebase onto a base another lane moved, that lane's commits too, so the fix's
// range and its size are its own commits alone (AC93).
export const fixBase = (root, cfg, redAt = null) => {
  const left = git(['merge-base', 'HEAD', cfg.base], { cwd: root, allow: true })
  if (redAt && left && run(['git', 'merge-base', '--is-ancestor', left, redAt], { cwd: root }).status === 0) return redAt
  return left
}

// The last steps, a story's and a spec change's alike (D-026, D-069): the push (the story squashed into one commit on the
// base's tip, its pull request opened as a draft), CI's checks on the pull request's head, what of `--nix` runs here, the
// merge (land), the report. Whether the checks passed is asked of GitHub's runs, never of anyone's word. A pull request
// GitHub rebased (its branch behind the base) has a new head, whose checks are followed before it merges. A change pushed
// to the base by hand, as it is or as the same patches, has landed all the same: its CI and its report are still asked
// for (P11).
const outgoing = (root, cfg, dir, story, tip) => {
  const report = readJson(path.join(dir, 'report.json'))
  if (report && report.status === 'landed' && report.head === tip) return go('done', `${story} landed`, `${ENTRY} health`)
  const pushed = readJson(path.join(dir, 'push.json'))
  const sent = sentAt(dir, tip)
  if (sent) {
    const ci = ciAt(dir, sent)
    const pr = `pull request #${sent.pr.number}`
    const where = String(sent.pr_head).slice(0, 12)
    if (cfg.ci && !ci) return go('ci', `sent as ${pr} (${sent.pr.url}), its head ${where}: its checks are followed`, SEND)
    if (cfg.ci && ci.update && ci.ok === null) return go('land', `CI on ${pr} at ${where}: ${ci.open}`, SEND)
    if (cfg.ci && ciOpen(ci)) return go('ci', `CI on ${pr} at ${where}: ${ciOpen(ci)}`, SEND)
    const { open } = answersAt(root, cfg, dir, story, tip, readJson(path.join(dir, 'brief.json')))
    if (open.length) return go('nix', `the checks of ${pr} passed at ${where}: ${open.join(' and ')} has not answered yet`, SEND)
    return go('land', `the checks of ${pr} passed at ${where}: merge it`, SEND)
  }
  let at = null
  if (pushed?.head === tip && !pushed.pending) at = landed(root, cfg, tip) ? tip : null
  else {
    fetchBase(root, cfg)
    at = landedAs(root, cfg, tip)
  }
  if (!at) {
    // The push refuses a HEAD the base has moved past, and what it asks is a rebase, whose tree no gate has seen.
    if (run(['git', 'merge-base', '--is-ancestor', cfg.base, tip], { cwd: root }).status !== 0) {
      return behind(root, cfg, dir, tip)
    }
    return go('push', 'the change is gated and nothing is owed a reader: send it', SEND)
  }
  const ci = readJson(path.join(dir, 'ci.json'))
  const where = at.slice(0, 12)
  if (cfg.ci && (!ci || ci.head !== at)) return go('ci', 'pushed: follow its CI runs', `${ENTRY} ci`)
  if (cfg.ci && ciOpen(ci)) return go('ci', `CI at ${where}: ${ciOpen(ci)}`, `${ENTRY} ci`)
  if (cfg.ci && !ci.ok) return redCi(story, where, ci)
  return go('report', `${story} landed: write the run's report`, `${ENTRY} report --status landed`)
}

// A change none of whose commits are left since the base: landed, by the loop's push or by hand (lib.mjs landing), or
// null. Its CI and its report are still asked for, at the head that landed, and a red run still stops the next story;
// then the next one is the epic reader's.
// `known`, given, is where it landed already found (a merge outside the loop), not looked up again.
const landedState = (root, cfg, dir, story, known = null) => {
  const pushed = known || landing(root, cfg, story)
  if (!pushed) return null
  // The commit the base holds: the pull request's head as it merged, which GitHub may have rebased since the push.
  const at = ((pushed.merge && pushed.squash) || pushed.head).slice(0, 12)
  // Merged through its pull request: said so, the merge named.
  const how = pushed.merge ? ` (pull request #${pushed.pr?.number}, merged ${pushed.by === 'outside the loop' ? 'outside the loop ' : ''}as ${pushed.merge.slice(0, 12)})` : ''
  const ci = readJson(path.join(dir, 'ci.json'))
  // Merged outside the loop: its CI asked of the head the base holds, GitHub's rebase of the pushed one when it was.
  const merged = pushed.by === 'outside the loop' && ci?.checked && ci.checked !== pushed.squash
  if (cfg.ci && (!ci || ci.head !== pushed.head || merged)) {
    return go('ci', `${story} landed at ${at}${how}, its CI not yet seen to its end: run ci (it follows the pushed head)`, `${ENTRY} ci`)
  }
  if (cfg.ci && ciOpen(ci)) return go('ci', `${story} landed at ${at}${how}; CI: ${ciOpen(ci)}`, `${ENTRY} ci`)
  if (cfg.ci && !ci.ok) {
    // A fix pushed by hand with no gate: the base holds commits of the story past the red head that no gate saw, and
    // the loop follows only what it gated; it is built again on the red head, gated and reviewed, and found in the base
    // by its patches.
    const later = storyCommits(root, story, `${pushed.head}..${cfg.base}`)
    if (later.length) {
      const oldest = later[later.length - 1].slice(0, 12)
      return go(
        'fix',
        `CI failed at ${at}, and ${cfg.base} holds ${later.length > 1 ? `${later.length} commits` : 'a commit'} of ${story} past it no gate saw (${later.map((c) => c.slice(0, 12)).join(', ')}), pushed by hand: build ${later.length > 1 ? 'them' : 'it'} again on the red head (git reset --hard ${at} && git cherry-pick ${later.length > 1 ? `${oldest}^..${later[0].slice(0, 12)}` : oldest}), then gate, the closing reviewer, and next; the landing finds ${later.length > 1 ? 'them' : 'it'} in the base by ${later.length > 1 ? 'their' : 'its'} patches`,
        `git reset --hard ${at}`,
      )
    }
    return redCi(story, at, ci)
  }
  const report = readJson(path.join(dir, 'report.json'))
  if (!report || report.status !== 'landed') return go('report', `${story} landed at ${at}${how}: write the run's report`, `${ENTRY} report --status landed`)
  return go('done', `${story} landed at ${at}${how}: build the next ready story`, `${cfg.launcher} epic next`)
}

// Every story of the epics as a commit holds them, by its id, as the epic reader gives them (`scripts/dev epic stories`):
// its file, the lines of its section and what it says, its section's words and the epic's criteria that name it. Read
// once a commit.
const storiesAt = (root, cfg) => {
  const known = new Map()
  return (at) => {
    const rev = git(['rev-parse', at], { cwd: root })
    if (!known.has(rev)) known.set(rev, heldStories(root, cfg, rev))
    return known.get(rev)
  }
}
const heldStories = (root, cfg, rev) => {
  const done = launch(root, cfg, ['epic', 'stories', '--at', rev])
  let epics = null
  try {
    epics = JSON.parse(done.stdout).epics
  } catch {}
  if (!Array.isArray(epics)) refuse(`the epic reader gave no list of the epics' stories at ${rev.slice(0, 12)} (exit ${done.status}): ${(done.stderr || done.stdout).trim().slice(-500)}`)
  return new Map(
    epics.flatMap((e) => {
      const lines = blobAt(root, rev, e.path)?.toString('utf8').split('\n') || []
      return e.stories.map((s) => {
        const criteria = criteriaOf(cfg, e, s)
        return [s.id, { path: e.path, ...s.section, labels: criteria.map((c) => c.label), text: JSON.stringify([lines.slice(s.section.start - 1, s.section.end), criteria]) }]
      })
    }),
  )
}
// The stories a finding is about: those its title or its place names, and the one whose section holds the line it names,
// in the epic as its reviewer read it, or, of a criterion above the stories, those the criterion names.
const aboutOf = (root, stories, at, f) => {
  const [, file, line] = /^\`?([^\s:`]+\.md):(\d+)/.exec(f.where || '') || []
  const named = `${f.title} ${f.where}`.match(/\bST\d+[a-z]?\b/g) || []
  if (!file) return named
  const all = [...stories(at)].filter(([, x]) => x.path === file)
  const held = all.filter(([, x]) => x.start <= Number(line) && Number(line) <= x.end)
  const words = held.length ? '' : blobAt(root, at, file)?.toString('utf8').split('\n')[Number(line) - 1] || ''
  const above = all.filter(([, x]) => x.labels.some((l) => words.includes(`**${l}**`)))
  return [...named, ...[...held, ...above].map(([id]) => id)]
}
// The commits of a change to the specs made since the spec reviewer's last brief that go past what its findings asked:
// one that answers no finding, that adds or removes a story, or that changes the text of a story none of the findings it
// answers is about; each with why and the stories it touches.
const pastFindings = (root, cfg, from, list, records) => {
  const last = latest(records, 'spec')
  if (!last) return []
  const at = storiesAt(root, cfg)
  const rebased = rebasesOf(root, list, records)
  const answered = records.flatMap((record) => findingsOf([record]).filter((f) => f.answer?.fixed).map((f) => ({ f, at: record.head, sha: fixNow(root, list, f.answer) })))
  return unreadOf(root, from, list, last).flatMap((c) => {
    const sha = heldAs(c)
    const [was, is] = [at(`${sha}^`), at(sha)]
    const moved = [...new Set([...was.keys(), ...is.keys()])].filter((id) => was.get(id)?.text !== is.get(id)?.text)
    const stories = moved.map((id) => ({ id, state: !was.has(id) ? 'added' : !is.has(id) ? 'removed' : 'changed' }))
    const fixes = c.hand ? [] : answered.filter((x) => x.sha === c.sha)
    const about = new Set(fixes.flatMap((x) => aboutOf(root, at, x.at, x.f)))
    const whole = stories.filter((x) => x.state !== 'changed')
    const other = stories.filter((x) => x.state === 'changed' && !about.has(x.id))
    const why = rebased.has(c.sha)
      ? 'was changed by a rebase'
      : !fixes.length
      ? 'answers no finding'
      : whole.length
        ? `${whole.map((x) => `${x.state === 'added' ? 'adds' : 'removes'} ${x.id}`).join(' and ')}`
        : other.length
          ? `changes ${other.map((x) => x.id).join(' and ')}, which no finding it answers is about`
          : null
    return why ? [{ sha, commit: c, why, stories }] : []
  })
}

// A change to the specs alone: the gate, one spec reviewer (and the architecture reviewer when it touches the
// declaration), every finding answered, then out as a build goes.
const specState = (root, cfg, story) => {
  const spec = specChange(root, cfg)
  if (!spec || spec.id !== story) return landedState(root, cfg, recordsOf(root, cfg, story), story) || go('stop', `the branch is no longer the change to the specs ${story}`)
  if (spec.others.length) return go('stop', `${story} touches more than the specs: ${spec.others.join(', ')}`)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  const gated = recordAt(dir, 'gate', root, tip)
  if (!gated) return gateGo(root, cfg, dir, tip, `no gate record for HEAD ${tip.slice(0, 12)}`)
  if (!gated.ok) return go('fix', `the gate failed at HEAD: ${(gated.why || []).join('; ')}`, 'git commit')
  const records = reviewRecords(root, cfg, story)
  const all = findingsOf(records)
  const stopped = all.filter((f) => f.answer?.stopped).map((f) => f.id)
  if (stopped.length) return go('stop', `a rejected critical or high finding (${stopped.join(', ')}) waits for David`)
  const done = new Set(records.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  const missing = ['spec', ...calledBy(cfg, spec.paths)].filter((k) => !done.has(k))
  if (missing.length) return behind(root, cfg, dir, tip) || reviewGo(`no review yet by ${missing.join(', ')}`, missing)
  const from = base(root, cfg)
  const back = mend(root, cfg, story, dir, tip, null, openOf(records))
  if (back) return back
  const stale = staleOf(root, spec.commits, all)
  if (stale) return stale
  // Once the round of fixes is answered, a reviewer the paths call reads it again, one re-read per round; none for a
  // round that answers low findings alone.
  const again = calledAgain(root, cfg, from, spec.commits, records, lowFixes(root, spec.commits, records))
  // A critical or high finding fixed, in any record: a spec reviewer reads the change again, an architecture review
  // made since standing in for nothing.
  // The re-read is owed once: a spec review made after the last commit that fixed a critical or high finding settles
  // it, and later rounds of lower fixes call no other. Due with a reviewer called again, both start in one run.
  const reread = fixedSince(root, from, spec.commits, records, lastWith(records, 'spec'), (f) => SEVERE.has(f.severity))
  const past = reread ? [] : pastFindings(root, cfg, from, spec.commits, records)
  if (again.length || reread || past.length) {
    const why = [
      ...again.map(againWhy),
      ...(reread ? ['a critical or high finding was fixed: a spec reviewer reads the change again'] : []),
      ...past.map((x) => `${x.sha.slice(0, 12)} ${x.why}: the spec reviewer reads it`),
    ]
    return behind(root, cfg, dir, tip) || reviewGo(why.join('; '), [...again.map((a) => a.kind), ...(reread || past.length ? ['spec'] : [])])
  }
  // What the low findings' fixes changed of the paths a reviewer is called by, which it did not read: said, never hidden.
  const unread = calledAgain(root, cfg, from, spec.commits, records)
  const spared = unread.map((a) => `the ${a.kind} reviewer was not called again by the fixes of low findings since ${a.head.slice(0, 12)}, which change ${a.paths.join(', ')}`).join('; ')
  const out = outgoing(root, cfg, dir, story, tip)
  return spared && ['push', 'ci', 'land'].includes(out.step) ? { ...out, why: `${out.why}; ${spared}`, spared } : out
}

// The one next step, from the branch's state and the scripts' records, never from anyone's word.
export const state = (root, cfg, story) => {
  if (isSpec(story)) return specState(root, cfg, story)
  const dir = recordsOf(root, cfg, story)
  const said = readJson(path.join(dir, 'brief.json'))
  if (!said) return go('brief', `no brief of ${story} yet`, `${ENTRY} brief <epic> ${story}`)
  // Its pull request merged outside the loop (on GitHub, by hand) has landed, whatever the branch holds now: its CI and
  // its report are what is left.
  const pushed = readJson(path.join(dir, 'push.json'))
  const outside = pushed?.pr && !fs.existsSync(path.join(dir, 'land.json')) ? mergedOutside(root, cfg, pushed) : null
  if (outside) return landedState(root, cfg, dir, story, outside)
  const from = base(root, cfg)
  const mine = changeOf(root, cfg, from, story)
  const tip = head(root)
  // A refactor (its Refactor field) changes no behaviour: its tests commit, when it has one, holds tests that pass on the
  // code as it is, and it has no red unless one fails (index.md, Refactor).
  const refactor = said.story?.refactor || null
  if (!mine.length) {
    // Its push is in the base and the base has moved past it, or it was pushed by hand: the story landed.
    return (
      landedState(root, cfg, dir, story) ||
      go(
        'tests',
        refactor
          ? `no commit of ${story} yet: a refactor: commit the tests that pin what it keeps alone, with the Story: trailer, or, with none to add, its code`
          : `no commit of ${story} yet: commit its tests alone, with the Story: trailer`,
        'git commit',
      )
    )
  }
  // A red proof and a review stand for the change they were made of, through a rebase that leaves it as it was (P11).
  const same = (r, sha) => sameChange(root, from, r, sha)
  const testsCommit = testsCommitOf(cfg, mine, dir, same)
  const testPaths = new RegExp(cfg.testPaths)
  // A refactor with no tests commit opens with its code.
  const untested = Boolean(refactor) && !testsCommit.tests
  const strays = untested ? [] : strayPaths(cfg, testsCommit)
  if (strays.length) return go('stop', `the first commit of ${story}, ${testsCommit.sha.slice(0, 12)}, holds more than tests: ${strays.join(', ')}`)
  // A story that reshapes the tests alone has no red: it goes on to its gate; so does a refactor with no tests commit, or
  // whose tests red found passing on the code as it is.
  const only = testsOnly(cfg, mine, said.epic_path)
  const noRed = untested || (Boolean(refactor) && Boolean(testsCommit.red?.refactor))
  const red = only || untested ? null : testsCommit.red
  // Only before red has run: a tests commit red found passing is fixed by another tests commit, never by this way.
  const tail =
    !red && mine.length === testsCommit.count
      ? ' (only a story that changes no behaviour and reshapes the tests alone has none: mark it done in its epic, commit, then gate)'
      : ''
  if (!only && !noRed && (!red || !red.ok)) return go('red', `${red ? `the tests commit is not red: ${red.why}` : 'the tests commit is not proven red yet'}${tail}`)
  const records = reviewRecords(root, cfg, story)
  const unproven = only || noRed ? null : unprovenOf(mine, testsCommit)
  const kinds = (rs) => new Set(rs.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  // The commits the story opens with that hold tests alone: a review made at one of them is of the tests, before the
  // code.
  const leading = untested ? [] : mine.slice(0, testsCommit.count)
  const ofTests = (r) => leading.some((c) => same(r, c.sha))
  // Every story with a red has its tests read, whatever its risk (D-028), while its code is written (D-069): what the
  // reviewer finds is answered before the change is gated and sent.
  const tested = records.filter((r) => ofTests(r) && (r.reviews || []).some((v) => v.kind === 'tests'))
  const proves = !only && !noRed
  const begun = mine.length > testsCommit.count
  const reading = proves && !tested.length && reviewing(dir).includes('tests')
  if (proves && !tested.length && !reading) return go('review-tests', 'the tests are red: a reviewer reads them while the code is written: start it in the background, and build')
  const ofTest = testsFindings(tested)
  if (proves) {
    const stopped = ofTest.filter((f) => f.answer?.stopped).map((f) => f.id)
    if (stopped.length) return go('stop', `a rejected critical or high finding of the tests review (${stopped.join(', ')}) waits for David`)
    const open = ofTest.filter((f) => !f.answer).map((f) => f.id)
    if (open.length) {
      return go(
        'fix',
        `the tests review's findings open: ${open.join(', ')}: answer each before the change is gated and sent: fix it in a tests-only commit with the Story: trailer and answer it --fixed (red proves again a test changed before the code, or for a critical or high finding), or answer it in writing`,
        `${ENTRY} review answer ${open[0]} --fixed <commit> | --reject "<why>"`,
      )
    }
  }
  // Code committed over it takes nothing away: a test corrected before the first code commit is still owed its red.
  if (unproven) return go('red', unprovenWhy(unproven, testsCommit))
  const corrected = proves ? unprovenFixes(root, cfg, dir, mine, testsCommit, ofTest) : []
  if (corrected.length) return go('red', correctedWhy(corrected))
  if (!untested && !begun) {
    return go('build', noRed ? 'a refactor with no red: its tests pass on the code as it is: build the swap, keeping them, and commit it with the Story: trailer' : `the tests are red${reading ? ', and a reviewer reads them' : ''}: build the code, and commit it with the Story: trailer`, 'git commit')
  }
  // After a red CI run on a head of the story the base holds, the commits since it fix landed code, each carrying
  // Fixes-story: beside its Story: trailer (AC93); one without it is named before it is gated.
  const redAt = redHeadIn(dir, mine, tip, root)
  const onBase = redAt && run(['git', 'merge-base', '--is-ancestor', redAt, cfg.base], { cwd: root }).status === 0
  const unmarked = onBase ? sinceReview(root, from, mine, { head: redAt, tree: treeOf(root, redAt) }).filter((c) => !c.fixes.includes(story)) : []
  if (unmarked.length) {
    return go(
      'fix',
      `${unmarked.map((c) => c.sha.slice(0, 12)).join(', ')} ${unmarked.length > 1 ? 'fix' : 'fixes'} the red CI run at ${redAt.slice(0, 12)} with no Fixes-story: ${story} trailer: amend ${unmarked.length > 1 ? 'each' : 'it'} to carry it beside its Story: ${story}`,
      'git commit --amend',
    )
  }
  const gated = recordAt(dir, 'gate', root, tip)
  if (!gated) return gateGo(root, cfg, dir, tip, `no gate record for HEAD ${tip.slice(0, 12)}`)
  if (!gated.ok && gated.owed_red?.length && gated.why.every((w) => gated.owed_red.includes(w))) return gateGo(root, cfg, dir, tip, 'red has proved since what the gate at HEAD found unproven')
  if (!gated.ok) return go('build', `the gate failed at HEAD: ${(gated.why || []).join('; ')}`, 'git commit')
  if (reading) return go('review-tests', 'the tests reviewer still reads the tests: what it finds is answered before the change is sent', SEND, [])
  // The reviews after the tests commits; a refactor with no tests commit opens with its code, whose reviews are all after.
  const after = untested ? records : records.filter((r) => !ofTests(r))
  // Every finding waits for its answer, the tests reviewer's too, but the closing reviewer's low ones.
  const all = findingsOf(records)
  if (all.some((f) => f.answer?.stopped)) {
    const ids = all.filter((f) => f.answer?.stopped).map((f) => f.id)
    return go('stop', `a ${ids.length > 1 ? 'rejected critical or high findings' : 'rejected critical or high finding'} (${ids.join(', ')}) waits for David`)
  }
  const rebased = rebasesOf(root, mine, records)
  const round = roundOf(root, cfg, said, from, mine, after, rebased)
  const missing = round.kinds.filter((k) => !kinds(after).has(k))
  if (missing.length) return behind(root, cfg, dir, tip) || reviewGo(`no review yet by ${missing.join(', ')}`, missing)
  const back = mend(root, cfg, story, dir, tip, said, openOf(records))
  if (back) return back
  // An answer names its fix by commit; one the branch no longer holds is stale, and is answered again before the change
  // is sent (AC95).
  const stale = staleOf(root, mine, all)
  if (stale) return stale
  const owed = readsOwed(root, cfg, from, mine, after, round, rebased)
  if (owed.first || owed.commits.length || owed.called.length) {
    const before = owed.called.filter((a) => a.before)
    const closes = !before.length && (owed.first || owed.commits.length > 0)
    const short = (cs) => cs.map((c) => heldAs(c).slice(0, 12)).join(', ')
    const why = [
      ...owed.called.map((a) => `${short(a.commits)}${owed.first ? '' : ', after the closing read,'} ${a.commits.length > 1 ? 'change' : 'changes'} ${a.paths.join(', ')}: the ${a.kind} reviewer reads ${a.commits.length > 1 ? 'them' : 'it'}${a.before ? ' before the closing read' : ''}`),
      ...(closes && owed.first ? [`the round's findings are answered: one closing reviewer reads ${owed.commits.length ? `the commits since it (${short(owed.commits)}) and ` : ''}the builder's trail`] : []),
      ...(closes && !owed.first ? [`${short(owed.commits)} came after the closing read${redAt ? `, CI having failed at ${redAt.slice(0, 12)}` : ''}: the closing reviewer reads ${owed.commits.length > 1 ? 'them' : 'it'}`] : []),
    ]
    return behind(root, cfg, dir, tip) || reviewGo(why.join('; '), [...owed.called.map((a) => a.kind), ...(closes ? ['closing'] : [])])
  }
  return outgoing(root, cfg, dir, story, tip)
}

// The builder's requests in this session since the story was first briefed, by model and effort, beside the brief's,
// when they ran off it: nothing in the loop sets a session's effort, so `next` says so while the build goes on
// (EP16's AC33). Null with no session, no transcript, or a builder that ran as briefed.
const offBrief = (root, cfg, story, session) => {
  const said = readJson(path.join(recordsOf(root, cfg, story), 'brief.json'))
  const briefed = said?.models?.builder
  if (!briefed || !session) return null
  const briefs = readLines(path.join(recordsOf(root, cfg, story), 'events.jsonl')).filter((e) => e.step === 'brief' && e.exit === 0)
  const since = Date.parse(briefs[0]?.at || said.at)
  const split = splitOf(requestsOf(path.join(projectDir(root, session), `${session}.jsonl`), since))
  return split.length ? offText(briefed, split) : null
}

// The jobs of the older head's run that send named instead of pushing HEAD (D-069): mended before HEAD is sent, though send,
// run again, pushes it as it is.
export const TAKEN_UP = 'taken-up.json'
const takenUp = (root, cfg, story, s) => {
  const dir = recordsOf(root, cfg, story)
  const { head: at, jobs } = readJson(path.join(dir, TAKEN_UP), {})
  if (!['review', 'push'].includes(s.step) || at !== head(root) || sentAt(dir, at)) return s
  const mended = go('fix', `${jobs.join('; ')}: fix each in a commit of its own${isSpec(story) ? '' : ` with the Story: ${story} trailer`}, then gate, and send; or send again, which pushes HEAD as it is`, 'git commit')
  return { ...mended, taken_up: true }
}

// What `next` prints, and what each step ends with: the story, the step, why and the command, with the fixes the branch
// holds and the note on a build off its brief.
export const nextOf = (root, cfg, story, session = process.env.CLAUDE_CODE_SESSION_ID) => {
  const s = takenUp(root, cfg, story, state(root, cfg, story))
  const off = isSpec(story) ? null : offBrief(root, cfg, story, session)
  const fixes = fixesNow(root, cfg, story)
  const said = fixes.map((f) => `${f.id} in ${f.commit ? f.commit.slice(0, 12) : 'none the branch holds'}${f.commit !== f.was ? ` (was ${f.was.slice(0, 12)})` : ''}`)
  return {
    data: { story, ...s, ...(off ? { off_brief: off } : {}), ...(fixes.length ? { fixes } : {}) },
    text: `${story}: ${s.step}: ${s.why}${s.run ? `\nrun: ${s.run}` : ''}${said.length ? `\nfixes: ${said.join(', ')}` : ''}${off ? `\nnote: ${off}; the brief only says the effort, the session sets it` : ''}`,
  }
}

export const next = async (args) => {
  const root = top()
  const cfg = config()
  const { positional, opts } = options(args)
  const story = currentStory(root, cfg, opts.story || positional[0])
  return nextOf(root, cfg, story, opts.session || process.env.CLAUDE_CODE_SESSION_ID)
}

// Each finding answered by a fix, by the commit that holds it now on the branch (by patch identity, through a
// rebase), beside the one its answer named; null where the branch holds it neither way (AC95). Empty once the change
// has left the branch.
const fixesNow = (root, cfg, story) => {
  const records = reviewRecords(root, cfg, story)
  const fixed = findingsOf(records).filter((f) => f.answer?.fixed)
  if (!fixed.length) return []
  const list = isSpec(story) ? specChange(root, cfg)?.commits || [] : changeOf(root, cfg, base(root, cfg), story)
  if (!list.length) return []
  return fixed.map((f) => ({ id: f.id, commit: fixNow(root, list, f.answer), was: f.answer.fixed }))
}
// A finding as a brief lists it: its answer's fix named by the commit that holds it now (AC95).
const findingLine = (root, list, f, noted) =>
  `- ${f.id} (${f.severity}) ${f.title} at ${f.where}${f.picture ? `, seen in ${f.picture}` : ''}: ${f.answer ? (f.answer.fixed ? `fixed in ${fixNow(root, list, f.answer) || `${f.answer.fixed}, which the branch no longer holds (stale)`}` : `answered: ${f.answer.rejected}`) : noted.includes(f) ? 'noted' : 'open'}`

// A reviewer's brief, written by the script from the story, its criteria, the records and the diff, never by the
// builder: the agent is told to read it and nothing else of the builder's.
// The general reviewer maps the criteria's clauses to their assertions only when no tests reviewer did (a refactor with no
// red, a change before D-028): MAPPED in its focus becomes UNMAPPED.
const MAPPED =
  '; the tests reviewer judged the tests red proved against the criteria, so judge that each test changed since still proves its criterion, by file and line, or name the criterion it no longer proves.'
const UNMAPPED =
  '. Then map each clause of each criterion below (its given, its when, its then and each and) to the assertion that proves it, by file and line, or mark it unproven.'
// What the spec and the general reviewers are both asked of what is built where a tool does the job, and of what is
// built for a case nobody meets (AGENTS.md rule 10 and "Who it is for").
const OWN_CODE =
  "A tool, a library or a feature of either turned down for a rare case passes only with a person's answer that names the case, dated, in the decision record. Without it, it is a high finding. A record written with the change is not that answer (AGENTS.md rule 10). Then ask what is there only for a case the use does not meet (AGENTS.md, \"Who it is for\"): each such thing is a finding."
const FOCUS = {
  general:
    `Correctness, acceptance, architecture and docs. Read the changed tests first: every test path changed since the red commit is listed below, a fixture and the harness among them, and a test changed after it needs a reason in its commit; the tests reviewer judged the tests red proved against the criteria, so judge that each test changed since still proves its criterion, by file and line, or name the criterion it no longer proves. Then the code: wrong behaviour, missed cases, broken error paths, tests that pass without proving the criterion. Then the architecture: AGENTS.md and the rules it imports, layers and adapters, one purpose per change. Then ask: what here does a tool, the standard library or a maintained crate already do? Code the diff adds that git, git-crypt, gpg, dstask, the standard library, a crate the workspace has or a maintained crate already does is a finding, unless the decision record cited where it is written says why none does the job: a rare case is no such reason without a person's answer (AGENTS.md rule 10). ${OWN_CODE} Name in \`own\` each thing the change adds of our own for a job a tool, a library or a feature of one does, with that tool and the reason it was not taken, whether a decision record says it or not, a finding or not. A second mechanism beside one the context already has for the same job (a second source, provider, parser, id scheme or date routine where the crate or its context has one) is a finding (AGENTS.md rule 4). Of each check, guard and fallback the change adds or touches, ask who meets its case and what it costs each command that does not: one whose case nobody meets, or that costs the others more than it saves, is a finding. Each dependency the change adds, as the gate lists them below, is judged: one whose job a crate the workspace already has does is a finding (AGENTS.md rule 10). Then the docs: every behaviour, command or file the change adds or alters is described where the docs keep it, and nothing documented is now false. Then the site: read the pages under site/src/content/docs/ that name what the change alters for a person, the ones it leaves alone too, and ask whether a page now says something untrue. No check can see that: each such sentence is a finding. Then the release (AGENTS.md, "Commits"): a change of what a release holds, or of the root's manifest, lock file or flake that who uses Pinax meets, has its note in changelog.d/, of the right kind, true and in the words of who uses Pinax, and one marked \`internal\` is met by nobody who uses it; and a change that breaks a command, a file or a contract has a commit marked \`!\`. A note or a mark that is missing or wrong is a finding.`,
  docs: 'Docs alone: every behaviour, command or file the change adds or alters is described where the docs keep it (AGENTS.md, the glossary for the published language, the store manual), every link resolves, and nothing documented is now false. Do not judge the code.',
  security:
    'Security, on the triggered paths below alone (or, when none is triggered, or the risk is high by more than them, as declared, by the spec or by the general reviewer\'s re-rating, on the whole diff, by the reason the facts below give), by their kind: secrets, keys or store content printed, logged or passed where they should not be; commands built from untrusted input; files read or written outside the store or the sandbox; a real store, home or GnuPG agent reachable from a test; file, process, network or environment calls outside the adapter crates the declaration names; plaintext that could reach git where git-crypt should have encrypted it; anything that would let a branch change what judges it, or let a change land without its gate and review.',
  tests:
    "The tests commits alone, while their code is written: after the change the tests are the story's specification, so judge them as one. 1. Each `test` criterion naming the story is proven by a black-box test, named for it (`ac<n>_…`), that failed at red for the right reason: map each clause of each criterion (its given, its when, its then and each and) to the assertion that proves it, by file and line, or mark it unproven; the tests red found failing and already passing are named below. 2. No test is weaker than its criterion: for each criterion, name a wrong implementation that would pass these tests (one that skips a case, hard-codes an output, ignores a flag, or answers only the example), and make each one you find a finding. 3. The tests assert the published language alone: what a command prints, its exit and refusal codes, the store files it writes, its `--json`; an assertion that fixes a structure (a crate, a type, a file layout behind the published language) is a finding. 4. The glossary's cases: for each command on the story's Commands line, read the glossary's entry and the black-box tests it has, and name each case the criteria reach that no test covers; a contract's golden is an `insta` snapshot. 5. The text the tests assert matches the glossary's entries of the commands, or what the story says changes in them.",
  closing:
    'The commits below, which no reviewer has read, against the findings and the answers listed below. Is each fixed finding fixed, as its answer says, without breaking anything else? A commit among them that answers no finding is judged as new work: whether it is right, tested and within the story.',
  architecture:
    'The architecture alone, as the change touches the declaration (docs/design/architecture/architecture.toml), its check (tools/archcheck, the generated clippy.toml files) or a decision record (docs/design/decisions/). When this brief says you read a change again, judge the fixes since your last review, in the range below. Judge it by AGENTS.md rules 1 to 5: contexts own facts, read only through the owner\'s public API and the `reads` the declaration allows; the domain is pure, the outside world reached through ports and adapters alone; one adapter per outside program; every fact has one source, a generated file derived, never kept by hand; invalid states cannot be written. Then the declaration against the code as it stands: each context\'s paths, the facts it owns, what it reads, the outside systems it uses and the published parts it owns are true of the crates, their dependencies and the glossary, and nothing was weakened to make a change pass. Then the generated files: every clippy.toml and the loop\'s declaration.json regenerated from the declaration (`scripts/dev cargo run -q -p archcheck -- --write`) in the same change, none edited by hand. Then the decision record: a change to the map has one in docs/design/decisions/ in the same change, saying why, as rule 1 asks. Do not judge anything else.',
  design:
    "The screens alone, by looking at them: open the pictures listed below and judge what a person sees, never the code. Judge by the guide's checklist, each point of it on each screen that changed, against the approved pictures when the story has them and else against the base's. Look at a whole screen first and say what draws the eye and in what order; then at each part: whether its words, its place and its weight say what it is and what to do with it. A fault the base already had on a screen this change draws is a finding too, its why saying so: the screen is what lands. Each finding names the one picture it shows best in (`picture`, its file name as listed), says where on the screen, and in `where` the file that draws it when you can tell. high: a person would misread the screen or miss what matters most; medium: a point of the checklist broken, or a difference from an approved picture; low: polish.",
  spec: `The specs alone: the epics and docs this change touches, judged by the epic format (docs/design/epics/index.md) and AGENTS.md. Each epic, story and done check states outcomes, criteria and the seam where each is observed, never internals (function names, schema fields, prompt text, file layout) nor the tests to write; each \`test\` criterion can be proven by a test at a seam (a command, a check, a public API, a report), and each \`person\` criterion says what David checks; each story is one purpose within size M, split only as the loop's README says (.claude/skills/pinax/README.md, "What makes a story one or two"), a size being what it risks and holds, never its lines, its dependencies and open decisions stated, and a constraint David decided is kept. Judge slicing by the epic format's "Slicing": each story a vertical slice, ending with something run through \`pinax\` and seen (a command, its output, its exit code, a store file, a contract, a hook), its done check the black-box tests that show it and \`scripts/dev check\`, never a crate's own tests; no story of plumbing alone; each of its tests specifies behaviour through the harness and names no crate's internals (the build loop's own stories, whose black box is the loop's scripts, are the one exception). Each story it adds or changes declares its size and its risk, each with a reason: its size on its Size line, its reason after a colon when it shows a sign of holding too much, and its risk on its Risk line, the level, a colon, then the reason. Judge both calls and their reasons against the epics index (docs/design/epics/index.md, Format: the size's guidelines and the signs one reviewer may not hold a story, weighed, never counted; the risk table's triggers as known risk factors, and the logic of Gate, Encryption or Commits high): a call or a reason the index does not bear out is a finding. Each docs page it changes is true of the code as it stands, and its links resolve. Of each story ask: what here does a tool, the standard library or a maintained crate already do? A story that asks for code of our own where git, git-crypt, gpg, dstask, the standard library or a maintained crate does the job is a finding (AGENTS.md rule 10). ${OWN_CODE} Of each story ask which commands would have two ways to go (an option, a fallback or a mode is one), and who asked for the second: one with no person's answer, dated, in the story or its decision record is a finding (AGENTS.md rule 4). Ask of each story and decision record whether something simpler would do what was asked, and what in it nobody asked for: either is a finding, naming what to drop or what would do. The change holds no code: do not judge any.`,
}

// What the closing reviewer reads once, beside the commits: the builder's trail against the records.
const TRAIL =
  "Then the builder's trail: its words and the commands it ran, from its own transcript (below), against what the loop's records show, never the code's design. Look for four things, each a finding: verification claimed but never run (a test, a check, a command said to pass that the trail never ran, or ran and saw fail); a test changed after red (a test path changed since the red commit, below, whose change weakens what red proved: an assertion loosened, a case removed, an expected value moved to the code's answer); an answer whose fix does not do what the answer says (read each fixed finding's commit with `git show <commit>` against its finding); a check skipped or weakened (a lint allowed, a test ignored or deleted, a done command or a gate step worked around, a bound or a threshold moved to pass). Report only what the trail or the records show; a claim the trail does not reach (a command run before the story's first brief) is no finding."

// What a reviewer of a story that reshapes the tests alone judges besides its focus: it had no red to prove anything.
const RESHAPE =
  'This story reshapes the tests alone and changes no behaviour, so it had no red. Judge, for each criterion its tests proved before the change (read them at the base), that it is still proven after it, by file and line, or name the criterion no test proves any more; and that no assertion was weakened to pass.'

// What the general reviewer of a refactor judges besides its focus (index.md, Refactor): what its field says it keeps
// and deletes, checked against the diff.
const refactorLine = (field) =>
  `This story is a refactor: it changes no behaviour a person or an agent can see through \`pinax\`, and its Refactor field says what it keeps and what it deletes: "${field}". Check the deletion it names against the diff: the code it names is gone, a tool, the standard library or a maintained crate in its place, or for a structural change the code reshaped as the field says, and nothing else changed: nothing published (an output, a refusal, a store file, a contract) moved; it had no red unless a test of its tests commit failed (a fix the swap makes), and the gate refused any edit to a black-box test or a golden it did not add, naming a test file it only added lines to: judge that each such line tests the fix the swap makes and weakens nothing.`

// The files the change leaves in a context with published parts that no part of it names (P31): a file behind the
// published language that no part names is a drift the glossary gap cannot see, and naming it is rule 7's bookkeeping,
// fixed in the story whose finding asks for it (AGENTS.md rule 1, D-005). From the loop's table of the declaration.
const unnamedLine = (root, from, tip) => {
  const table = declarationTable()
  const paths = (git(['diff', '--no-renames', '--name-only', '--diff-filter=d', '-z', `${from}..${tip}`], { cwd: root, allow: true }) || '').split('\0').filter(Boolean)
  const unnamed = (table?.contexts || [])
    .filter((c) => (c.published || []).length)
    .flatMap((c) => paths.filter((p) => matches(c.paths || [], p) && !c.published.some((row) => matches(row.paths || [], p))).map((p) => `\`${p}\` (${c.name})`))
  return `- Changed files of a context with published parts that no part of it names: ${unnamed.join(', ') || 'none'}.${unnamed.length ? ' Each one that holds published language (a command, a message, text or JSON output, a store file, a contract) is a finding: naming it in its context\'s published part is rule 7\'s bookkeeping, done in this story (AGENTS.md rules 1 and 7, D-005).' : ''}`
}

// The glossary gap on the diff (AGENTS.md rule 7, D-010): each file the change touches in a published part while it
// leaves the glossary unchanged, a fact for the reviewer to judge, never a refusal.
const gapLine = (root, from, tip) => {
  const table = declarationTable()
  const paths = (git(['diff', '--no-renames', '--name-only', '-z', `${from}..${tip}`], { cwd: root, allow: true }) || '').split('\0').filter(Boolean)
  const gap = glossaryGap(table, paths)
  return `- Published files the change touches with the glossary (${table?.glossary || 'none named'}) unchanged: ${gap.map((g) => `\`${g.path}\` (${g.what}, ${g.context})`).join(', ') || 'none'}.${gap.length ? ' Each one whose change alters a published word (a command, flag, exit or refusal code, store file, contract, output, message or the hook protocol) is a finding: the glossary says what changes (AGENTS.md rule 7); a change behind the published words needs none.' : ''}`
}

// What the general reviewer is asked of the time a change adds: what the code alone shows, since the suites run in CI
// while it reads (D-069).
const TIME = [
  '## The time it adds',
  '',
  'Does the change add CI time that can be read in it: a dependency, a job or a step? A dependency is built again on every cold cache. Added time is a finding like any other, its severity by what it adds against what it buys. The time of its tests is no question of yours: the closing reviewer is given it, measured.',
]
// What the closing reviewer is asked of it (AC75): the tests the change adds and each job, from CI's first run of it, as
// far as that run had come when the fixes replaced it (D-069), and the unit costs the config records, each with what measured it.
export const CI_FIRST = 'ci-first.json'
const timeLines = (root, cfg, dir, mine) => {
  const first = readJson(path.join(dir, CI_FIRST))
  const { tests, jobs } = first ? addedTimeOf(cfg, builds(root, cfg).landed, first, classAt(root, cfg, first.head, mine)) : { tests: null, jobs: [] }
  const total = Math.round((tests || []).reduce((n, t) => n + t.seconds, 0) * 1000) / 1000
  const SHOWN = 20
  const left = (first?.runs || []).flatMap((r) => r.jobs || []).filter((j) => !Number.isFinite(j.wall_seconds) && j.conclusion !== 'skipped')
  return [
    '## The time it adds',
    '',
    'Say whether the change adds time to CI, by what its first run measured: the tests it adds, in all and the slowest, and each job against its median. Added time is a finding like any other, its severity by what it adds against what it buys.',
    '',
    ...(!first
      ? ["- CI's first run of the change: no job of it is known, so nothing is measured, and the time of its jobs is no question of yours: health sets it against its baseline once the story lands."]
      : [
          !tests
            ? '- The tests it adds: not known: that run kept no test, or no landed build did to tell a new one from.'
            : `- The tests it adds: ${tests.length ? `${tests.length} ${tests.length === 1 ? 'test' : 'tests'}, ${total} s in all${tests.length > SHOWN ? `, the ${SHOWN} slowest` : ''}:` : 'none.'}`,
          ...(tests || []).slice(0, SHOWN).map((t) => `  - ${t.name}: ${t.seconds} s`),
          `- Its jobs${left.length ? ' that had ended' : ''}:${jobs.length ? '' : ' none.'}`,
          ...jobs.map((j) => `  - ${j.name}: ${j.seconds} s${j.cache ? ` (cache ${j.cache})` : ''}${j.median === null ? ', no median yet' : `, its median over ${j.runs} warm ${j.runs === 1 ? 'run' : 'runs'} ${j.median} s`}`),
          ...(left.length ? [`- Its jobs that had not ended when the fixes replaced it: ${left.map((j) => j.name).join(', ')}. The time they add, their tests' too, is no question of yours: health sets it against its baseline once the story lands.`] : []),
        ]),
    ...(cfg.costs?.units || []).map((u) => `- A unit cost: ${u.what}: ${u.cost} (measured on ${u.platform}, ${u.at || 'undated'}${u.from ? `, by ${u.from}` : ''})`),
  ]
}

// What a rebase made of each commit the closing reviewer is given that a reviewer read as it was before (D-069): the
// commit as it was, what the base brought to the same files since, and so both sides of a conflict settled by hand; what
// it became is in the diff.
const rebasedLines = (root, cfg, commits, rebased) => {
  const moved = commits.filter((c) => rebased.has(c.sha))
  if (!moved.length) return []
  const bounds = boundsOf(cfg)
  const left = (sha) => git(['merge-base', cfg.base, sha], { cwd: root, allow: true })
  const shown = (args) => {
    const got = take(bounds, `${git(args, { cwd: root, allow: true }) || ''}\n`)
    return got.shown ? [...fenced(got.shown, 'diff'), ...(got.cut ? ['Cut at a line: the command above shows the rest.'] : [])] : ['Left out, past the bounds of this brief: the command above shows it.']
  }
  return [
    '## What the rebase made of them',
    '',
    'A rebase changed the patch of each commit below since a reviewer read it or an answer named it. Judge what it made of each: whether what the story meant and what the base brought both stand. Where a conflict was settled by hand, hold the result against both sides.',
    ...moved.flatMap((c) => {
      const [was, is] = [rebased.get(c.sha), heldAs(c)]
      const paths = filesOf(c)
      const [from, to] = [left(was), left(is)]
      return [
        '',
        `### ${is.slice(0, 12)} ${c.subject}, which was ${was.slice(0, 12)}`,
        '',
        `Its own side, as it was: \`git show ${was.slice(0, 12)}\``,
        '',
        ...shown(['show', '--no-renames', '--format=', was]),
        '',
        `The base's side, what it brought to the same files: \`git log -p ${from.slice(0, 12)}..${to.slice(0, 12)} -- ${paths.join(' ')}\``,
        '',
        ...shown(['log', '-p', '--no-renames', '--format=commit %h %s', `${from}..${to}`, '--', ...paths]),
      ]
    }),
  ]
}

// The words every reviewer's brief ends with: the one answer the script reads from its transcript; the general
// reviewer's holds its re-rating flat beside its findings (D-007), with no object nested to close (P29), and what the change
// adds of our own where a tool does the job.
const FINDINGS = `"findings": [{"severity": "${SEVERITIES.join('|')}", "title": "one line", "where": "path:line", "why": "what is wrong and what would show it"}]`
const RERATING = `"size": "${[...SIZES, `past ${SIZES[SIZES.length - 1]}`].join('|')}", "size_reason": "one sentence", "risk": "${LEVELS.join('|')}", "risk_reason": "one sentence"`
const OWN = `"own": [{"what": "what the change adds of our own", "tool": "what does that job", "why": "the reason it was not taken"}]`
const PICTURE = ', "picture": "the file name of the picture it is seen in"}]'
const LOOK = ' The fixes change what is drawn: open the pictures below, after the fix and before it, and judge by the guide whether each finding seen in a picture is mended there, and whether the fix left a screen worse.'
const answerFor = (kind, looks = kind === 'design') => [
  `## Your answer`,
  '',
  'Say what you checked, briefly. Your answer is held to a schema: give it as the structured output your run asks for (started by hand, end your last message with it as one fenced JSON block and nothing after it), in this shape:',
  '',
  '```json',
  `{${kind === 'design' ? FINDINGS.replace(/\}\]$/, PICTURE) : FINDINGS}${kind === 'general' ? `, ${OWN}, ${RERATING}` : ''}}`,
  '```',
  '',
  `An empty list when you find nothing. Report only what you can show in ${kind === 'design' ? 'a picture' : looks ? 'the code or a picture' : 'the code'}.${kind === 'general' ? ' The re-rating is always given, flat beside the findings, the same as the prediction or not, and so is `own`, where an empty list is your word that there is none: a review that lacks one of them is not recorded.' : ''}`,
]

// What the general reviewer re-rates the size and the risk by, once the code is in (D-007): the calls declared with
// their reasons, and the facts a script gives: the risk the diff's paths trigger and the spec's, its floors; the lines
// the gate measured; the contexts of the declaration the diff reaches.
const rerateLines = (cfg, said, mine, gate, risk) => {
  const declared = said.declared || {}
  const paths = [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))]
  const contexts = contextsOf(declarationTable(), paths)
  const lines = gate?.size ? (gate.size.lines ?? gate.size.code + gate.size.tests) : null
  const because = (reason) => (reason ? `because "${reason}"` : 'with no reason given')
  return [
    `## Re-rate its size and its risk`,
    '',
    `The size and the risk were declared when the story was written. Judge both again from the code, each with a reason in a sentence: how close the call came, and why. Weigh them by the epics index (docs/design/epics/index.md, Format): what the story holds and the signs it holds too much, its lines a guide that bounds nothing; the risk table's triggers as known risk factors, the logic of Gate, Encryption or Commits high. The re-rating may be lower or higher than the call; whatever it says, the script never lets the risk go below its floors.`,
    '',
    `- Declared: size ${declared.size || said.story.size}, ${because(declared.size_reason)}; risk ${declared.risk || said.risk?.level || 'low'}, ${because(declared.risk_reason)}.`,
    `- The floors: the diff's paths trigger ${risk.diff}${(risk.triggers || []).length ? ` (${risk.triggers.map((t) => `${t.trigger} (${t.level})`).join('; ')})` : ' (no trigger)'}; the spec says ${risk.spec || 'nothing'}.`,
    `- Measured: ${lines === null ? 'not yet: the gate has not run at HEAD' : `${lines} lines, code and tests together`}.`,
    `- The contexts the diff reaches: ${contexts.join(', ') || 'none the declaration names'}.`,
  ]
}

// Why the security reviewer reads a story (AC124b): what makes its risk high before any re-rating (declared so, a high
// row its diff's paths trigger, the spec's own word), and the general reviewer's re-rating when that says high.
const securityLine = (said, risk, rerating) => {
  const declared = risk.declared || said.risk?.level
  const why = [
    ...(declared === 'high' ? [`declared high${said.declared?.risk_reason ? `, because "${said.declared.risk_reason}"` : ''}`] : []),
    ...(risk.triggers || []).filter((t) => t.level === 'high').map((t) => `the diff's paths trigger high: ${t.trigger}: ${t.paths.join(', ')}`),
    ...(risk.spec === 'high' ? ['the spec says high'] : []),
    ...(rerating?.risk === 'high' ? [`re-rated high by the general reviewer, because "${rerating.risk_reason}"`] : []),
  ]
  return `- Why the security reviewer reads it: ${why.join('; ') || `asked for by hand, the risk ${risk.level}`}.`
}

// One brief per kind and commit, its record beside it: the review it gets is that commit's, whatever is committed or
// briefed again while it runs.
const writeBrief = (cfg, dir, kind, of, range, lines, story = {}, more = {}) => {
  const name = `review-brief-${kind}-${of.slice(0, 12)}`
  const file = path.join(dir, `${name}.md`)
  const text = `${lines.join('\n')}\n`
  fs.mkdirSync(dir, { recursive: true })
  // A brief already written with these very words stands: the gate wrote it, and the reviewer reads it as it was.
  const kept = fs.existsSync(file) && fs.readFileSync(file, 'utf8') === text && fs.existsSync(path.join(dir, `${name}.json`))
  if (!kept) {
    fs.writeFileSync(file, text)
    writeJson(path.join(dir, `${name}.json`), { kind, head: of, range, at: now(), ...more })
  }
  return { file, model: reviewerModel(cfg, kind, story), range }
}

// How a brief gives commits of the change: the last ones as one range to HEAD, what they leave of each other alone; any
// others each by itself, listed by name, since git reads several ranges as one set and leaves out all but the last.
const shownAs = (root, list, commits, tip) => {
  const at = list.indexOf(commits[0])
  const first = `${heldAs(commits[0])}^`
  const last = list.length - at === commits.length && git(['merge-base', '--is-ancestor', first, tip], { cwd: root, allow: true }) !== null
  const ranges = last ? [`${git(['rev-parse', first], { cwd: root })}..${tip}`] : commits.map((c) => `${git(['rev-parse', `${heldAs(c)}^`], { cwd: root })}..${heldAs(c)}`)
  return { range: ranges.join(' '), diffs: ranges, log: last ? `git log ${ranges[0]}` : `git log --no-walk ${commits.map((c) => heldAs(c).slice(0, 12)).join(' ')}` }
}

// The brief of a reviewer of a change to the specs alone: the spec reviewer, or one its paths call (the architecture
// reviewer, on the declaration): the change's commits and paths, its gate, the findings so far.
const specBrief = (root, cfg, story, kind) => {
  const spec = specChange(root, cfg)
  if (!spec || spec.id !== story || spec.others.length) refuse(`the branch is not the change to the specs ${story}`)
  const kinds = ['spec', ...calledBy(cfg, spec.paths)]
  if (!kinds.includes(kind)) refuse(`${story} is a change to the specs alone: its reviewers are ${kinds.join(', ')}, not ${kind}`)
  const dir = recordsOf(root, cfg, story)
  const from = base(root, cfg)
  const tip = head(root)
  const records = reviewRecords(root, cfg, story)
  // A reviewer the paths call again reads the fixes since its last review, while HEAD still holds it.
  const again = calledAgain(root, cfg, from, spec.commits, records, lowFixes(root, spec.commits, records)).find((a) => a.kind === kind)
  // The spec reviewer called by commits that go past its findings reads those alone; owed a fixed critical or high
  // finding's re-read too, the whole change.
  const past = kind === 'spec' && !fixedSince(root, from, spec.commits, records, lastWith(records, 'spec'), (f) => SEVERE.has(f.severity)) ? pastFindings(root, cfg, from, spec.commits, records) : []
  const given = past.length ? shownAs(root, spec.commits, past.map((x) => x.commit), tip) : null
  const range = given
    ? given.range
    : again && git(['merge-base', '--is-ancestor', again.head, tip], { cwd: root, allow: true }) !== null ? `${again.head}..${tip}` : `${from}..${tip}`
  const gate = recordAt(dir, 'gate', root, tip)
  const findings = findingsOf(records)
  const lines = [
    `# Review of ${story}: a change to the specs alone (${kind})`,
    '',
    `You are a reviewer the builder did not brief: this file, written by the build loop's script, is all you are told. Work read-only in ${root}; change no file. The change's diff is inlined below; run git and read the specs for what it does not hold: \`${given?.log || `git log ${range}`}\`, \`git show <commit>\`.`,
    '',
    `## Your focus`,
    '',
    FOCUS[kind],
    '',
    `## The facts`,
    '',
    `- The commits: ${spec.commits.map((c) => `${c.sha.slice(0, 12)} ${c.subject}`).join('; ')}.`,
    `- The paths it changes: ${spec.paths.join(', ')}.`,
    `- Gate at HEAD ${tip.slice(0, 12)}: ${gate ? (gate.ok ? 'passed' : 'failed') : 'not run'}.`,
    ...(again ? [`- Read again: the ${kind} reviewer read this change at ${again.head.slice(0, 12)}, and a fix since changes ${again.paths.join(', ')}: judge the fixes since, ${range}.`] : []),
    ...(past.length
      ? [
          `- Read again, these commits alone: ${past.map((x) => `${x.sha.slice(0, 12)} ${x.why}`).join('; ')}. The rest of the change was read.`,
          `- The stories they touch: ${[...new Set(past.flatMap((x) => x.stories.map((y) => `${y.id} (${y.state})`)))].join(', ') || 'none'}: read each whole in its epic.`,
        ]
      : []),
    ...(findings.length ? ['', '## Findings so far, with their answers', '', ...findings.map((f) => findingLine(root, spec.commits, f, notedOf(records)))] : []),
    '',
  ]
  for (const d of given?.diffs || [range]) lines.push(...diffOf(root, cfg, d, lines), '')
  lines.push(...answerFor(kind))
  return writeBrief(cfg, dir, kind, tip, range, lines, {}, { commits: commitIds(spec.commits) })
}

export { readerEffort }

// The line that starts a reviewer on a brief the script wrote, as `review brief` prints it and the gate prints it for each
// reviewer then due.
export const briefLine = (root, made, kind) => {
  const file = path.relative(root, made.file)
  const effort = readerEffort(root)
  return {
    file,
    effort,
    text: `the ${kind} reviewer's brief: ${file}, for pinax-reader on ${made.model}${effort ? ` at effort ${effort}` : ''}; review run starts it and records its answer`,
  }
}

// The briefs of the reviewers the next step starts, written when they are due (the gate's passing): each kind's lines to
// start it, in the order `next` names them. None for a step that starts no reviewer.
export const dueBriefs = (root, cfg, story) => {
  const s = state(root, cfg, story)
  if (!s.kinds || !['review-tests', 'review'].includes(s.step)) return []
  // A reviewer who looks at the screens is briefed once they are drawn, which the gate never does (D-047).
  return s.kinds.map((kind) => {
    const made = reviewBrief(root, cfg, story, kind, { draws: false })
    return made.undrawn ? `the ${kind} reviewer: review run draws the screens, then briefs and starts it` : briefLine(root, made, kind).text
  })
}

// `draws` false gives `undrawn` in place of a brief that needs the screens drawn.
export const reviewBrief = (root, cfg, story, kind, { draws = true } = {}) => {
  if (!FOCUS[kind]) refuse(`no reviewer ${kind}: one of ${Object.keys(FOCUS).join(', ')}`)
  if (isSpec(story)) return specBrief(root, cfg, story, kind)
  if (kind === 'spec') refuse(`the spec reviewer reads a change to the specs alone, and ${story} is a story's build`)
  const dir = recordsOf(root, cfg, story)
  const said = readJson(path.join(dir, 'brief.json'))
  if (!said) refuse(`no brief of ${story}: run brief first`)
  const from = base(root, cfg)
  const mine = changeOf(root, cfg, from, story)
  if (!mine.length) refuse(`no commit of ${story} to review`)
  const tip = head(root)
  const proven = testsCommitOf(cfg, mine, dir, (r, sha) => sameChange(root, from, r, sha))
  const testsCommit = proven.sha
  const records = reviewRecords(root, cfg, story)
  // A refactor with no tests commit opens with its code: every review of it is after (ST82's fault).
  const leading = proven.tests ? mine.slice(0, proven.count) : []
  const after = records.filter((r) => !leading.some((c) => sameChange(root, from, r, c.sha)))
  const rerating = reratingOf(after)
  const risk = riskNow(root, cfg, said, mine, rerating)
  const rebased = rebasesOf(root, mine, records)
  const round = roundOf(root, cfg, said, from, mine, after, rebased)
  const owed = kind === 'tests' ? null : readsOwed(root, cfg, from, mine, after, round, rebased)
  // The commits the closing reviewer is given, and those a reviewer the paths call after it is; any other reads the whole
  // change.
  const closing = kind === 'closing'
  // It reads the builder's trail once, so it reads last: after every reviewer of the round and every answer.
  if (closing) {
    const read = new Set(after.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
    const missing = [...round.kinds.filter((k) => !read.has(k)), ...owed.called.filter((a) => a.before).map((a) => `${a.kind}, of ${a.commits.map((c) => heldAs(c).slice(0, 12)).join(', ')}`)]
    if (missing.length) refuse(`the closing reviewer reads last: no review yet by ${missing.join(', ')}`)
    const open = openOf(records).map((f) => f.id)
    if (open.length) refuse(`the closing reviewer reads last: findings open: ${open.join(', ')}`)
  }
  const again = owed?.called.find((a) => a.kind === kind) || null
  const commits = closing ? owed.commits : again ? again.commits : null
  const given = commits?.length ? shownAs(root, mine, commits, tip) : null
  const range = kind === 'tests' ? `${from}..${testsCommit}` : given ? given.range : closing && owed ? `${tip}..${tip}` : `${from}..${tip}`
  const paths = [...new Set((commits || []).flatMap(filesOf))]
  // What the reviewers the round had none of would ask of these commits, and the architecture's question whenever they
  // touch what its reviewer guards (D-062).
  const done = new Set(after.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  const asks = closing && commits.length
    ? [
        ...(!done.has('docs') && touchesDocs(cfg, paths) ? ['docs'] : []),
        ...(!done.has('security') && risk.level === 'high' ? ['security'] : []),
        ...calledBy(cfg, paths),
      ]
    : []
  // The design reviewer looks at the change's screens beside the base's; the closing reviewer at a fix's beside those the
  // design reviewer saw, when it changes what is drawn (D-047).
  const looks = kind === 'design' || (closing && drawnOf(cfg, paths).length > 0)
  if (looks && !draws) return { undrawn: true }
  const drawn = looks ? drawBoth(root, cfg, story, { tip, base: from, before: closing ? lastWith(after, 'design')?.head : null }) : null
  const redAt = closing ? redHeadIn(dir, mine, tip, root) : null
  const only = testsOnly(cfg, mine, said.epic_path)
  const red = only ? null : proven.red
  const gate = recordAt(dir, 'gate', root, tip)
  const triggers = risk.triggers || []
  const findings = findingsOf(records)
  const lines = [
    `# Review of ${story}: ${said.story.title} (${kind})`,
    '',
    `You are a reviewer the builder did not brief: this file, written by the build loop's script, is all you are told. Work read-only in ${root}; change no file. The diff of the range you review is inlined below; run git and read the code for what it does not hold: \`${given?.log || `git log ${range}`}\`, \`git show <commit>\`, the files around it.`,
    '',
    `## Your focus`,
    '',
    kind === 'general' && !records.some((r) => (r.reviews || []).some((v) => v.kind === 'tests')) ? FOCUS.general.replace(MAPPED, UNMAPPED) : `${FOCUS[kind]}${looks && closing ? LOOK : ''}`,
    ...(closing && owed.first ? ['', TRAIL] : []),
    ...asks.flatMap((k) => ['', `Then, of these commits, what the ${k} reviewer asks. ${FOCUS[k]}`]),
    ...(only ? ['', RESHAPE] : []),
    ...(said.story.refactor && kind === 'general' ? ['', refactorLine(said.story.refactor)] : []),
    '',
    `## The story`,
    '',
    `${said.story.id}, size ${said.story.size}, risk ${risk.level} (${risk.declared ? `declared ${risk.declared}` : `briefed ${said.risk?.level || 'low'}`}${rerating ? `, re-rated ${rerating.risk}` : ''}, from the diff ${risk.diff}${risk.spec ? `, the spec ${risk.spec}` : ''}); the contexts it declares: ${(said.contexts || []).join(', ') || 'none'}.`,
    '',
    `Done when: ${said.story.done_when}`,
    '',
    `The story's whole section, its done check's every clause included, is \`### ${said.story.id}\` in ${said.epic_path || `the epic ${said.epic}`}: read it there.`,
    '',
    ...((said.story.commands || []).length ? [`Commands: ${said.story.commands.map((v) => `\`pinax ${v}\``).join(', ')}`, ''] : []),
    `## The criteria naming it`,
    '',
    ...said.criteria.map((c) => `- **${c.label}** \`${c.tag}\`: ${c.text}`),
    '',
    ...(drawn ? ['## The pictures', '', ...againstLines(cfg, said.story.design, drawn), '', ...pictureLines(root, drawn), ''] : []),
    `## The facts`,
    '',
    `- The commits: ${mine.map((c) => `${c.sha.slice(0, 12)} ${c.subject}`).join('; ')}. The tests commit is ${testsCommit.slice(0, 12)}.`,
    `- Red: ${only ? 'none: the story changes the tests alone, its epic aside, so no test should fail' : said.story.refactor && !proven.tests ? 'none: a refactor with no tests commit' : red?.refactor ? `none: a refactor whose tests passed on the code as it was at ${testsCommit.slice(0, 12)} (${red.passed.length})` : red ? `${red.ok ? 'red' : 'not red'} at ${testsCommit.slice(0, 12)}: failed on an assertion ${red.failed.filter((f) => f.assertion).map((f) => f.test).join(', ') || 'none'}; already passing ${red.passed.length ? `${red.passed.length} (${red.passed.join(', ')})` : 'none'}` : 'not run'}.`,
    `- Gate at HEAD ${tip.slice(0, 12)}: ${gate && !gate.size ? 'failed, nothing run' : gate ? `${gate.ok ? 'passed' : 'failed'}, the whole suites CI's; size ${gate.size.lines ?? gate.size.code + gate.size.tests} lines, code and tests together (${gate.size.deleted} deleted); test paths changed since the red commit: ${gate.tests_changed.join(', ') || 'none'}` : 'not run'}.`,
    ...triggers.map((t) => `- Risk trigger: ${t.trigger} (${t.level}): ${t.paths.join(', ')}`),
    ...(rerating ? [`- Re-rated by the general reviewer: size ${rerating.size}, because "${rerating.size_reason}"; risk ${rerating.risk}, because "${rerating.risk_reason}".`] : []),
    ...(commits ? [`- The commits you read: ${commits.map((c) => `${heldAs(c).slice(0, 12)} ${c.subject}`).join('; ') || 'none: no commit came after the round of reviews'}. The rest of the change was read.`] : []),
    ...(redAt ? [`- CI failed at ${redAt.slice(0, 12)}, the story's pushed head: ${(readJson(path.join(dir, 'ci.json'))?.why || []).join('; ') || 'its record names no run'}. Judge whether the commits since fix what failed.`] : []),
    ...(kind === 'general' ? [unnamedLine(root, from, tip), gapLine(root, from, tip), dependencyLine(gate)] : []),
    ...(kind === 'security' || asks.includes('security') ? [securityLine(said, risk, rerating)] : []),
    ...(kind === 'tests' ? testsLines(root, cfg, said, red) : []),
    ...(closing && owed.first ? trailLines(root, cfg, story, dir) : []),
    ...contextLines(root, cfg, said),
    ...(findings.length ? ['', '## Findings so far, with their answers', '', ...findings.map((f) => findingLine(root, mine, f, notedOf(records)))] : []),
    ...(kind === 'general' ? ['', ...TIME, '', ...rerateLines(cfg, said, mine, gate, risk)] : []),
    ...(closing && owed.first ? ['', ...timeLines(root, cfg, dir, mine)] : []),
    ...(closing ? ['', ...rebasedLines(root, cfg, commits, rebased)] : []),
    '',
  ]
  for (const d of given ? given.diffs : closing ? [] : [range]) lines.push(...diffOf(root, cfg, d, lines), '')
  lines.push(...answerFor(kind, looks))
  return writeBrief(cfg, dir, kind, kind === 'tests' ? testsCommit : tip, range, lines, said.story, {
    // A commit the closing read is spared is none it read: one no longer spared (its answer names another) is owed.
    commits: commitIds(kind === 'tests' ? leading : closing ? mine.filter((c) => !owed.spared.includes(c)) : mine),
    ...(commits ? { read: commitIds(commits) } : {}),
    ...(drawn ? { pictures: drawn.pictures.map((p) => p.name) } : {}),
  })
}

// What the closing reviewer's first read holds beside the diff (D-030, D-062): the builder's trail since the story's first brief, from the transcripts
// of every session that briefed it and this one (each thing it said, each command it ran with the first lines of what came back and whether it
// failed, each file it wrote), bounded as a diff is, its latest entries kept when it is too long; and the gate's
// records of the done check's commands.
const trailLines = (root, cfg, story, dir) => {
  // Every session that briefed the story, and this one: a build resumed in another session is read whole.
  const session = process.env.CLAUDE_CODE_SESSION_ID || null
  const briefs = readLines(path.join(dir, 'events.jsonl')).filter((e) => e.step === 'brief' && e.exit === 0)
  const sessions = [...new Set([...briefs.map((e) => e.session).filter(Boolean), ...(session ? [session] : [])])]
  const transcripts = sessions.map((s) => path.join(projectDir(root, s), `${s}.jsonl`)).filter((f) => fs.existsSync(f))
  const transcript = transcripts.length ? transcripts : null
  const since = Date.parse(briefs[0]?.at || '')
  const one = (t, n) => {
    const x = String(t || '').replace(/\s+/g, ' ').trim()
    return x.length > n ? `${x.slice(0, n)}…` : x
  }
  const results = new Map()
  const entries = []
  const all = (transcript || []).flatMap((f) => readLines(f)).sort((x, y) => (Date.parse(x.timestamp) || 0) - (Date.parse(y.timestamp) || 0))
  for (const line of all) {
    const t = Date.parse(line.timestamp)
    if (Number.isFinite(since) && !(t >= since)) continue
    const content = Array.isArray(line.message?.content) ? line.message.content : []
    if (line.type === 'user') {
      for (const b of content) {
        if (b?.type !== 'tool_result') continue
        const text = typeof b.content === 'string' ? b.content : Array.isArray(b.content) ? b.content.map((x) => x?.text || '').join('') : ''
        results.set(b.tool_use_id, { error: Boolean(b.is_error), text })
      }
      continue
    }
    if (line.type !== 'assistant') continue
    for (const b of content) {
      if (b?.type === 'text' && b.text.trim()) entries.push({ kind: 'said', text: one(b.text, 600) })
      if (b?.type === 'tool_use' && b.name === 'Bash') entries.push({ kind: 'ran', id: b.id, text: one(b.input?.command, 300) })
      if (b?.type === 'tool_use' && ['Edit', 'Write', 'MultiEdit', 'NotebookEdit'].includes(b.name)) entries.push({ kind: 'wrote', text: String(b.input?.file_path || b.input?.notebook_path || '') })
    }
  }
  const rendered = entries.map((e) => {
    if (e.kind !== 'ran') return `- ${e.kind}: ${e.text}`
    const r = results.get(e.id)
    const tail = r ? `${r.error ? 'failed' : 'returned'}: ${one(r.text.split('\n').filter((l) => l.trim()).slice(-3).join(' | '), 300) || 'nothing'}` : 'no result in the transcript'
    return `- ran: \`${e.text}\` (${tail})`
  })
  const most = Math.floor((cfg.bounds?.total ?? 98304) / 2)
  const kept = []
  let size = 0
  for (let i = rendered.length - 1; i >= 0; i--) {
    size += Buffer.byteLength(rendered[i]) + 1
    if (size > most) break
    kept.unshift(rendered[i])
  }
  const gate = recordAt(dir, 'gate', root, head(root))
  const sent = sentAt(dir, head(root))
  const ci = sent && ciAt(dir, sent)
  return [
    '',
    "## The builder's trail",
    '',
    transcript
      ? `From ${transcript.join(', ')}, since the story's first brief${Number.isFinite(since) ? ` (${new Date(since).toISOString()})` : ''}: ${rendered.length} entries${kept.length < rendered.length ? `, the last ${kept.length} of them here (the rest within ${most} bytes did not fit: read the transcript for them)` : ''}.`
      : `No transcript of a session that briefed the story (${sessions.join(', ') || 'none named'}) was found: judge the records alone.`,
    '',
    ...kept,
    '',
    `- The done check: the gate at HEAD ${gate ? `${gate.ok ? 'passed' : 'failed'}, its check exit ${gate.check?.exit ?? 'not run'}, the tests it ran by name ${(gate.tests || []).join(', ') || 'none'}` : 'has not run'}; ${(gate?.left || []).map((c) => `\`${c}\``).join(', ') || 'the whole suites'} left to CI, which ${!ci ? 'has not answered at HEAD yet' : ci.ok ? 'passed at HEAD' : ci.ok === false ? `failed at HEAD: ${ci.why.join('; ')}` : 'runs at HEAD'}, and lands nothing it has not passed.`,
  ]
}

// What the tests reviewer reads beside the diff (D-028): each `test` criterion with the tests red found failing on an
// assertion that are named for it; the tests already passing, by name; the glossary.
const testsLines = (root, cfg, said, red) => {
  const failed = (red?.failed || []).filter((f) => f.assertion).map((f) => f.test)
  const criteria = (said.criteria || []).filter((c) => c.tag === 'test')
  const glossary = declarationTable()?.glossary || null
  return [
    ...(said.story?.refactor ? ["- A refactor: red holds none of its criteria to a failing test; judge each failing test against the criterion it proves."] : []),
    ...(said.story?.refactor ? [] : criteria).map((c) => {
      const named = failed.filter((t) => namedFor(c.label, t))
      const passed = (red?.passed || []).filter((t) => namedFor(c.label, t))
      return `- ${c.label}: ${named.length ? `failed at red: ${named.join(', ')}` : passed.length ? `none failed at red, its tests pass already: ${passed.join(', ')}: judge whether it was true before this story, or its tests assert nothing new` : 'no test named for it failed at red'}.`
    }),
    `- Already passing at red: ${(red?.passed || []).join(', ') || 'none'}.`,
    `- The glossary and its entries of the story's commands: ${glossary || 'none named'}.`,
  ]
}

// The dependencies the change adds, as the gate found them in the lock file (D-028): a fact the general reviewer judges.
const dependencyLine = (gate) => {
  const added = gate?.dependencies_added
  if (!Array.isArray(added)) return '- Dependencies the change adds: not recorded (no gate at HEAD listed them).'
  return `- Dependencies the change adds (the lock file's packages from outside the workspace, new since the base): ${added.join(', ') || 'none'}.`
}

// Each context the story declares, with its paths and the stories built in it before, from the declaration and the
// reports (D-010): what a reviewer weighs the change against.
const contextLines = (root, cfg, said) => {
  const past = reports(root, cfg).filter((r) => r.story !== said.story.id)
  return (declarationTable()?.contexts || [])
    .filter((c) => (said.contexts || []).includes(c.name))
    .map((c) => {
      const before = past.filter((r) => (r.contexts || []).includes(c.name)).map((r) => r.story)
      return `- Context ${c.name}: ${(c.paths || []).join(', ')}; ${before.length} past ${before.length === 1 ? 'story' : 'stories'}${before.length ? ` (the last: ${before.slice(-5).join(', ')})` : ''}.`
    })
}

export { LEVELS, git }
