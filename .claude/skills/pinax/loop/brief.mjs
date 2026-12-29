// brief.mjs: the brief of a story, and the command line that starts its build session. A script, so the builder gets its
// facts first and the same facts every time (AC24).
import fs from 'node:fs'
import path from 'node:path'
import { designLine, drawnOf } from './design.mjs'
import {
  LEVELS,
  SIZES,
  base,
  builderEffort,
  changeOf,
  config,
  declarationTable,
  git,
  higher,
  launch,
  loopInfo,
  matches,
  now,
  readJson,
  recordsOf,
  refuse,
  riskOf,
  top,
  writeJson,
} from './lib.mjs'
import { mapOf } from './map.mjs'
import { calledBy, criteriaOf, state } from './review-state.mjs'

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

// The reviewers a risk calls for, each with its model: the general one and the docs part at every risk, one on the
// tests before the build for every story with a red (a refactor's tests pass on the code as it is, so it has none
// unless one fails: D-028), at high risk one on the triggered paths (security), and those the paths call.
const reviewersFor = (cfg, level, paths) => {
  // The tests reviewer reads every story whose tests commit red proves red, a refactor's too when one fails (D-028).
  const kinds = ['general', 'docs', 'tests', ...(level === 'high' ? ['security'] : []), ...(drawnOf(cfg, paths).length ? ['design'] : []), ...calledBy(cfg, paths), 'closing']
  return kinds.map((kind) => ({ kind, model: cfg.models.reviewers[kind] }))
}
// The contexts a story declares, in the declaration's order (D-010).
const storyContexts = (cfg, story, table = declarationTable()) => (table?.contexts || []).filter((c) => (story[cfg.epic?.contexts || 'contexts'] || []).includes(c.name))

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
  const builder = { model: cfg.models.builder.model, effort: builderEffort(cfg, level, story.size) }
  return { out, saved, story, criteria, declared, doneCommands, at, changed, fromDiff, spec, level, builder }
}

export const brief = async (args) => {
  const root = top()
  const cfg = config()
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
      reviewers: reviewersFor(cfg, level, [...new Set(changed.map((f) => f.path))]),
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
    `builder: ${record.models.builder.model} at effort ${record.models.builder.effort}; reviewers: ${record.models.reviewers.map((r) => `${r.kind} (${r.model})`).join(', ')}`,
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
  const plan = planOf(root, cfg, args, 'usage: start <epic> <story>')
  if (plan.status) return plan
  const { builder } = plan
  const argv = ['claude', '--model', builder.model, '--effort', builder.effort, `/pinax:feat ${plan.out.epic} ${plan.story.id}`]
  // The installed SessionStart hook is silent with SKIP_PINAX_HOOK set: a build session never needs it (D-040).
  const env = { SKIP_PINAX_HOOK: '1' }
  const line = [...Object.entries(env).map(([k, v]) => `${k}=${v}`), ...argv.map(quoted)].join(' ')
  return {
    data: { epic: plan.out.epic, story: plan.story.id, model: builder.model, effort: builder.effort, env, argv, line },
    text: line,
  }
}
