// brief.mjs: the brief of a story, the one next step from the branch's state, and each reviewer's brief. A script, so
// the builder and the reviewers get their facts first and the same facts every time (AC24), and a new session resumes
// at the step the branch names (AC27).
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import {
  HERE,
  LEVELS,
  base,
  blobAt,
  byTime,
  commitPatch,
  commits,
  config,
  currentStory,
  domains,
  estimateOf,
  fetchBase,
  files,
  fixNow,
  git,
  head,
  higher,
  isSpec,
  landed,
  landedAs,
  landing,
  launch,
  lineCount,
  loopInfo,
  matches,
  now,
  offText,
  options,
  patchOf,
  projectDir,
  readJson,
  readLines,
  recordsOf,
  redHeadIn,
  refuse,
  requestsOf,
  riskNow,
  riskOf,
  sameChange,
  specChange,
  splitOf,
  testsCommitOf,
  testsOnly,
  top,
  touchedAll,
  writeJson,
} from './lib.mjs'
import * as mapping from './mapping.mjs'
import { builds, reports, trialBuilds } from './tally.mjs'

const ENTRY = `node ${config().home}/loop.mjs`

// What an epic reader without story_criteria gives, made the shape the loop reads (Pinax's reader): the criteria
// naming the story by the ids their text opens with, "(ST01, ST38) …" (the config's epic.criteria). A story declares the
// contexts it works in (the config's epic.contexts, D-010); a reader that gives Touches (Proofhouse's) maps them to
// domains as before.
const criteriaOf = (cfg, out, story) => {
  const all = out.criteria || []
  if (out.story_criteria || !cfg.epic?.criteria || !story) return all.filter((c) => (out.story_criteria || []).includes(c.label))
  const re = new RegExp(cfg.epic.criteria)
  return all.filter((c) => {
    const m = String(c.text || '').match(re)
    return Boolean(m) && m[1].split(/[,\s]+/).includes(story.id)
  })
}

// The epic's story, through the launcher's epic reader: the story, the epic's criteria, and why it is not ready.
const epic = (root, cfg, ref, storyId) => {
  const done = launch(root, cfg, ['epic', ref, ...(storyId ? ['--story', storyId] : [])])
  let out
  try {
    out = JSON.parse(done.stdout)
  } catch {
    refuse(`the epic reader gave no JSON for ${ref}: ${(done.stderr || done.stdout).trim().slice(-500)}`)
  }
  return out
}

// A story's section of an epic's Markdown, from its heading to the next; empty when the epic has no such story.
const sectionIn = (text, storyId) => {
  // Its heading by its ST id, or by its E id in an epic written before D-012 (mapping.mjs).
  for (const spelt of mapping.storyIds(storyId)) {
    const id = spelt.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
    const at = text.search(new RegExp(`^### ${id}:`, 'm'))
    if (at >= 0) return text.slice(at).split(/\n#{2,3} /)[0]
  }
  return ''
}
// A field of a story's section, its wrapped lines joined by single spaces, as the epic reader joins them.
const fieldIn = (section, name) =>
  (section.split(new RegExp(`^- \\*\\*${name}\\*\\*:`, 'm'))[1] || '').split(/^- \*\*/m)[0].replace(/\s+/g, ' ').trim()

// The fields that size and rate a story, as the base's epics have them, so no builder sizes or rates its own story
// by changing its epic in the checkout (D-007): its Size, its Risk and its done check. The story is found by its id in
// its epic first, then in any epic of the base's epics folder, wherever the checkout has moved it; null when the
// base has no such story, which the brief refuses, since a change to the specs lands a story and its calls first.
const fieldsAtBase = (root, cfg, epicPath, storyId) => {
  const section = sectionAtBase(root, cfg, epicPath, storyId)
  return section ? { size: fieldIn(section, 'Size'), risk: fieldIn(section, 'Risk'), done_when: fieldIn(section, 'Done when') } : null
}
// A story's section as the base has it: in its epic's file first, then in any epic of the base's epics folder, or of
// its stories folder while the base still holds the layout from before D-012 (mapping.mjs), wherever the checkout has
// moved it; empty when the base has none.
const sectionAtBase = (root, cfg, epicPath, storyId) => {
  const at = base(root, cfg, storyId)
  const rel = epicPath ? path.relative(root, path.resolve(root, epicPath)).split(path.sep).join('/') : null
  const dirs = [...new Set([rel ? path.posix.dirname(rel) : null, cfg.epics, mapping.SPECS.before].filter(Boolean))]
  const listed = dirs.flatMap((dir) => (git(['ls-tree', '-r', '--name-only', at, '--', `${dir}/`], { cwd: root, allow: true }) || '').split('\n'))
  for (const file of [...new Set([rel, ...listed.filter((f) => f.endsWith('.md'))])].filter(Boolean)) {
    const section = sectionIn(git(['show', `${at}:${file}`], { cwd: root, allow: true }) || '', storyId)
    if (section) return section
  }
  return ''
}

// The size and the risk the agent that wrote the story declared, each with its reason (D-007): the size on its Size
// line, its reason after a colon (`M: <reason>`); the risk on its Risk line, its level, a colon, then its reason. What
// refuses the brief is named in `missing` (no risk, a level that is none of the three, a risk with no reason); a size
// with no reason is a gap the brief names, since the epics index asks for one only when a story shows a sign.
export const declaredOf = (id, fields) => {
  const [size, ...why] = String(fields.size || '').split(':')
  const said = String(fields.risk || '')
  // The level, a colon, then a reason with words in it: a level alone, one with no colon, or one that ends on a stop
  // gives no reason.
  const m = said.match(/^(low|medium|high)\b(.*)$/)
  const reason = m ? m[2].match(/^\s*:\s*(.*\w.*)$/) : null
  const out = {
    size: size.trim() || null,
    size_reason: why.join(':').trim() || null,
    risk: m ? m[1] : null,
    risk_reason: reason ? reason[1].trim() : null,
  }
  const line = '`- **Risk**: <low, medium or high>: <why, in a sentence>` after its Size, in a change to the specs that lands before the build (docs/design/epics/index.md, Format; D-007)'
  const missing = !said
    ? [`${id} declares no risk: declare it, ${line}`]
    : !out.risk
      ? [`${id} declares its risk as "${said}", not low, medium or high: ${line}`]
      : !out.risk_reason
        ? [`${id} declares its risk ${out.risk} with no reason: ${line}`]
        : []
  const gap = out.size_reason
    ? null
    : `the size ${out.size || 'nowhere'} is declared with no reason: a story that shows a sign of holding too much says why it stays whole on its line, \`- **Size**: ${out.size || '<XS, S or M>'}: <why, in a sentence>\` (docs/design/epics/index.md, Format)`
  return { ...out, missing, gap }
}

// The commands of a done check the gate runs: each code span in the launcher's form, read from the epic's own
// Markdown (the epic reader gives the done check as text, its code spans' marks gone).
export const doneCommands = (root, cfg, epicPath, storyId) => {
  const form = new RegExp(cfg.doneCommand)
  // As the base commit has the epic, so a branch never drops a command from its own gate; an epic the branch adds
  // is read as the branch has it.
  let section = sectionAtBase(root, cfg, epicPath, storyId)
  if (!section) {
    try {
      section = sectionIn(fs.readFileSync(path.resolve(root, epicPath), 'utf8'), storyId)
    } catch {
      return []
    }
  }
  if (!section) return []
  const done = (section.split(/^- \*\*Done when\*\*:/m)[1] || '').split(/^- \*\*/m)[0]
  // A code span may join commands with && (`scripts/dev test a.rs && scripts/dev check`): each is a command of its own.
  const found = [...done.replace(/\n\s+/g, ' ').matchAll(/`([^`]+)`/g)]
    .flatMap((m) => m[1].split(/\s+&&\s+/))
    .map((c) => c.trim())
    .filter((c) => form.test(c))
  return [...new Set(found)]
}

// The risk a spec names in its done check ("Risk: high."), which may raise the paths' risk and never lower it. Only a
// sentence of its own outside a code span counts: a span that quotes the rule (`Risk: high.`) rates nothing. A span
// stands as a word, so a sentence that ends on one still ends there.
const specRisk = (doneWhen) => {
  const prose = String(doneWhen).replace(/`[^`]*`/g, 'code')
  const m = prose.match(/(?:^|[.!?]\s+)Risk:\s*(low|medium|high)\.(?=\s|$)/)
  return m ? m[1] : null
}

// A domain's facts: where it lives, its size, its seams, its tests, the domains that depend on it, and what past
// stories in it measured.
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
        story: r.story,
        size: r.size || null,
        dollars: r.usage?.dollars ?? null,
        minutes: r.usage?.minutes ?? null,
      })),
  }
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

// The loop's table of the architecture declaration (declaration.json, beside this file, as the loop that runs has it):
// the glossary, and each context's id, name, crate, paths, ports and the parts of the published language it owns. tools/archcheck
// derives it from docs/design/architecture/architecture.toml and `scripts/dev check` fails when it is stale, so the
// loop keeps no copy of the declaration and no TOML reader of its own (AGENTS.md rule 4, D-005). Null when it cannot
// be read: then no context is reached and no glossary gap is found.
export const declarationTable = () => readJson(path.join(HERE, 'declaration.json'))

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

// The reviewers a risk calls for, each with its model: the general one and the docs part at every risk, at high risk
// one on the triggered paths (security) and one on the tests before the build, and those the paths call.
const reviewersFor = (cfg, level, paths) => {
  const kinds = ['general', 'docs', ...(level === 'high' ? ['security', 'tests'] : []), ...calledBy(cfg, paths)]
  return kinds.map((kind) => ({ kind, model: cfg.models.reviewers[kind] }))
}

// The builder's model and effort: the risk's effort, but a story of a size in the effort trial runs at the trial's
// effort whatever its risk, while fewer of the trial's builds than it counts have their reports, a build counted only
// when it landed and every builder request of its transcript ran at the trial's effort on the configured model, as
// the tally counts it (EP16's AC33; a story briefed in the trial stays in it when briefed again).
const builderFor = (root, cfg, level, story, past, saved) => {
  const builder = { model: cfg.models.builder.model, effort: cfg.models.builder.effort[level] }
  const trial = cfg.models.builder.trial
  if (!trial || !(trial.sizes || []).includes(story.size)) return builder
  const ran = trialBuilds(cfg, builds(root, cfg, past).all).length
  if (ran >= trial.builds && !saved?.models?.builder?.trial) return builder
  return { ...builder, effort: trial.effort, trial: true }
}

// The diff each reviewer reads, bounded so it stays one read (P16): a file's diff is given whole up to the config's
// bounds.file bytes, cut at a line's end past it, and none past bounds.total in all, each one past it named with its
// size and line count alone. The builder's facts file has its own bound, facts.bound (builderFacts).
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
// Lines numbered as the Read tool numbers them, the first numbered `from`.
const linesOf = (n) => `${n} ${n === 1 ? 'line' : 'lines'}`
const NUMBER = 7
const numbered = (lines, from = 1) => lines.map((l, i) => `${String(from + i).padStart(NUMBER - 1)}\t${l}`)
const fenced = (lines, info = '') => {
  const f = fenceFor(lines)
  return [`${f}${info}`, ...lines, f]
}

// The line ranges a section cites of brain's behaviour, on the line the config's facts.ports names
// (`Brain's behaviour (brain.py lines): 4752–4894, 4946–5192 (minus …)`), sorted and merged; a number inside a word
// (N2), an id (D-001), a decimal or a code span is none, and one that ends a sentence counts.
export const citedOf = (cfg, section) => {
  const re = new RegExp(cfg.facts?.ports || "^Brain's behaviour \\(brain\\.py lines\\):(.*)$", 'gm')
  const ranges = []
  for (const line of section.matchAll(re)) {
    for (const m of line[1].replace(/`[^`]*`/g, ' ').matchAll(/(?<![\w.–—-])(\d+)(?:\s*[–—-]\s*(\d+))?(?!\w|\.\d)/g)) {
      const from = Number(m[1])
      const to = m[2] ? Number(m[2]) : from
      if (from > 0 && to >= from) ranges.push([from, to])
    }
  }
  ranges.sort((a, b) => a[0] - b[0])
  return ranges.reduce((out, r) => {
    const last = out[out.length - 1]
    if (last && r[0] <= last[1] + 1) last[1] = Math.max(last[1], r[1])
    else out.push([...r])
    return out
  }, [])
}

// Where the reference implementation is, as the config names it: under the home for a path that starts with ~/,
// under the checkout for a relative one.
const referenceAt = (root, cfg) => {
  const said = cfg.facts?.reference
  if (!said) return null
  return said.startsWith('~/') ? path.join(os.homedir(), said.slice(2)) : path.resolve(root, said)
}

// The tree a commit holds: its files, in git's order, and the directories above them.
const treeAt = (root, at) => {
  const list = (git(['ls-tree', '-r', '--name-only', '-z', at], { cwd: root, allow: true }) || '').split('\0').filter(Boolean)
  const dirs = new Set()
  for (const f of list) {
    const parts = f.split('/')
    for (let i = 1; i < parts.length; i++) dirs.add(parts.slice(0, i).join('/'))
  }
  return { list, files: new Set(list), dirs }
}

// The story's own section of its epic, as the checkout has it; empty when it has none.
const sectionAtCheckout = (root, record) => {
  try {
    return sectionIn(fs.readFileSync(path.resolve(root, record.epic_path || ''), 'utf8'), record.story.id)
  } catch {
    return ''
  }
}

const escaped = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

// The glossary's text of the commands a story names: each verb's entry in its Command-line surface (the paragraph
// under that heading, its entries `·`-separated, the first opening with `pinax`), and every other paragraph naming one
// as a command (`pinax <verb>` opening a code span), whole, by its line numbers. Prose naming a verb never counts.
const glossaryOf = (text, verbs) => {
  const lines = text.replace(/\n$/, '').split('\n')
  const heading = lines.findIndex((l) => /^#{2,4} Command-line surface\s*$/.test(l))
  let surface = null
  const entries = []
  if (heading >= 0) {
    let i = heading + 1
    while (i < lines.length && !lines[i].trim()) i++
    if (i < lines.length && !/^#/.test(lines[i])) {
      surface = i + 1
      const segments = lines[i].split(/\s+·\s+/).map((x) => x.trim().replace(/\.$/, ''))
      for (const verb of verbs) {
        const entry = segments.find((x) => x.replace(/^pinax\s+/, '').split(/\s+/)[0] === verb)
        if (entry) entries.push(entry)
      }
    }
  }
  // Paragraphs: runs of lines that are neither blank nor headings.
  const paragraphs = []
  let run = []
  lines.forEach((l, i) => {
    if (!l.trim() || /^#/.test(l)) {
      if (run.length) paragraphs.push(run)
      run = []
    } else run.push(i + 1)
  })
  if (run.length) paragraphs.push(run)
  const names = verbs.length ? new RegExp(`\`pinax (?:${verbs.map(escaped).join('|')})(?=[\\s\`])`) : null
  const numbers = names
    ? paragraphs.filter((p) => !p.includes(surface) && p.some((n) => names.test(lines[n - 1]))).flat()
    : []
  return { surface, entries, numbers, lines }
}

// A command's module path from one of the config's forms: `{verb}` as the verb is written, `{module}` as a Rust module
// names it (a hyphen an underscore: `rotate-log`, `rotate_log`).
const moduleOf = (form, verb) => form.replaceAll('{verb}', verb).replaceAll('{module}', verb.replaceAll('-', '_'))

// The file declaring a port, as the base holds it: the first file of the defining context's crate that declares a
// trait of its name; null when none does.
const declaringPort = (root, at, name, crate) => {
  const out = git(['grep', '-l', '-E', `trait[[:space:]]+${escaped(name)}([^[:alnum:]_]|$)`, at, '--', `${crate}/`], { cwd: root, allow: true })
  const found = (out || '').split('\n').filter(Boolean).map((l) => (l.startsWith(`${at}:`) ? l.slice(at.length + 1) : l)).sort()
  return found[0] || null
}

// What the builder reads first, computed from the base when the brief runs (D-010), each entry with why: for each
// command the story's Commands line names, its module (the config's facts.commands, `{verb}` filled) when the base has
// one, then the glossary's text of them; the lines of the reference its section cites; the files its Read line names; then
// for each declared context, in the declaration's order, its crate root, the file declaring each port the table gives
// it (in the crate of the context that defines it) and the files of its published parts. Each file once, and only one
// the base holds: the same story on the same base gives the same list.
const readListOf = (root, cfg, at, held, table, story, declaredContexts, section) => {
  const out = []
  const has = (p) => out.some((e) => e.path === p)
  const add = (p, why, extra = {}) => {
    if (held.files.has(p) && !has(p)) out.push({ path: p, why, ...extra })
  }
  const verbs = story.commands || []
  // A file in a command's module's place is given only as the module of a command the story names: a published part
  // that holds every command module (`cmd/**`) gives no other, and a helper module (json.rs, mod.rs) is never a command.
  const forms = cfg.facts?.commands || []
  const commandModule = forms.map((f) => new RegExp(`^${escaped(f).replace(/\\\{(?:verb|module)\\\}/g, '[^/]+')}$`))
  const ours = new Set(verbs.flatMap((v) => forms.map((f) => moduleOf(f, v))))
  for (const verb of verbs) {
    for (const form of forms) add(moduleOf(form, verb), `the module of \`pinax ${verb}\``)
  }
  const glossary = table?.glossary
  if (verbs.length && glossary && held.files.has(glossary)) {
    const said = glossaryOf((blobAt(root, at, glossary) || Buffer.from('')).toString('utf8'), verbs)
    if (said.entries.length || said.numbers.length) {
      add(glossary, `its text of ${verbs.map((v) => `\`pinax ${v}\``).join(', ')}: the Command-line surface's entries and the paragraphs naming them`, {
        glossary: { verbs, surface: said.surface, entries: said.entries, lines: said.numbers },
      })
    }
  }
  const ranges = section ? citedOf(cfg, section) : []
  if (ranges.length) {
    out.push({ path: cfg.facts?.reference || 'the reference', why: "the lines of brain's behaviour its section cites", reference: true, ranges })
  }
  for (const r of story.read || []) {
    const p = r.path.replace(/\/$/, '')
    // A Read line naming the glossary asks for the whole of it, not the excerpt of its commands.
    // A file the Read line names is printed whole (`named`), though a command's module named it first.
    const excerpt = out.find((e) => e.path === p && e.glossary)
    if (excerpt) {
      // Its commands' excerpt kept (`commands`), printed in its place when the whole does not fit.
      excerpt.commands = excerpt.glossary
      delete excerpt.glossary
      excerpt.why = r.why || 'its Read line names it'
      excerpt.named = true
      continue
    }
    const there = out.find((e) => e.path === p)
    if (there) {
      there.named = true
      continue
    }
    if (held.files.has(p)) out.push({ path: p, why: r.why || 'its Read line names it', named: true })
    else if (held.dirs.has(p)) out.push({ path: p, why: r.why || 'its Read line names it', directory: true, named: true })
  }
  for (const c of declaredContexts) {
    if (c.crate) {
      const crateRoot = [`${c.crate}/src/lib.rs`, `${c.crate}/src/main.rs`].find((f) => held.files.has(f))
      if (crateRoot) add(crateRoot, `the crate root of ${c.name}`)
    }
    for (const port of c.ports || []) {
      // A port defined outside every context (null) or in a context with no crate has no file to read here.
      const owner = (table?.contexts || []).find((x) => x.id === port.defined_in)
      if (!owner?.crate) continue
      const file = declaringPort(root, at, port.name, owner.crate)
      if (file) add(file, `declares the port ${port.name}${owner.id === c.id ? '' : `, which ${owner.name} defines`}, a port of ${c.name}`)
    }
    for (const row of c.published || []) {
      for (const glob of row.paths || []) {
        for (const f of held.list.filter((x) => matches([glob], x) && (ours.has(x) || !commandModule.some((re) => re.test(x))))) {
          add(f, `${c.name} publishes ${row.what} in it`)
        }
      }
    }
  }
  return out
}

// A file's public items, each with its line number: a Rust file's `pub` items (never a `pub(crate)` one, a method in an
// impl among them), a script's exports, a Markdown file's headings and a TOML file's tables; none for any other. Read
// by a pattern a line, as no parser the loop may use (it takes no package) reads Rust, scripts, Markdown and TOML alike,
// and an outline only says where things are: an item it misses is still in the file, at the path it gives.
const RUST_ITEM = /^\s*pub\s+(?:(?:async|unsafe|extern(?:\s+"[^"]*")?)\s+)*(?:(const)\s+(?=fn\s))?(fn|struct|enum|trait|mod|type|const|static|union|use|macro)\s+(.+)$/
const SCRIPT_ITEM = /^export\s+(?:(default)\b\s*)?(?:(?:async\s+)?(function\*?|class|const|let|var)\s+([\w$]+))?/
const itemsOf = (file, text) => {
  const lines = text.replace(/\n$/, '').split('\n')
  const out = []
  if (/\.rs$/.test(file)) {
    lines.forEach((l, i) => {
      const m = l.match(RUST_ITEM)
      if (!m) return
      const name = m[2] === 'use' ? m[3].replace(/;.*$/, '').trim() : (m[3].match(/^[A-Za-z_][\w]*/) || [''])[0]
      if (name) out.push({ line: i + 1, name: `pub ${m[1] ? 'const ' : ''}${m[2]} ${name}` })
    })
  } else if (/\.(?:mjs|cjs|js|ts)$/.test(file)) {
    lines.forEach((l, i) => {
      const m = l.match(SCRIPT_ITEM)
      if (!m) return
      if (m[2]) out.push({ line: i + 1, name: `export ${m[1] ? 'default ' : ''}${m[2]} ${m[3]}` })
      else if (m[1]) out.push({ line: i + 1, name: 'export default' })
      else {
        const names = l.match(/^export\s*\{([^}]*)\}/)
        if (names) out.push({ line: i + 1, name: `export { ${names[1].split(',').map((x) => x.trim()).filter(Boolean).join(', ')} }` })
      }
    })
  } else if (/\.md$/.test(file)) {
    let fence = false
    lines.forEach((l, i) => {
      if (/^\s*(```|~~~)/.test(l)) fence = !fence
      else if (!fence && /^#{1,6}\s/.test(l)) out.push({ line: i + 1, name: l.trim() })
    })
  } else if (/\.toml$/.test(file)) {
    lines.forEach((l, i) => {
      const m = l.match(/^\s*(\[\[?[^\]]+\]\]?)/)
      if (m) out.push({ line: i + 1, name: m[1] })
    })
  }
  return out
}
// The most items an outline lists, the rest counted: an outline shows where things are, never a file's length again.
const ITEMS = 80

// A file of the Read list as the base holds it, outlined: its path, size and why, and its public items each with its
// line number, never its text; a generated file (the config's `generated`) by its path and size alone; a directory, a
// binary file or one the base does not hold named for what it is. `note` says why a file the Read line names is
// outlined; `bare` leaves its items out, when the outlines alone pass the bound.
const outlineOf = (root, cfg, at, entry, note = '', bare = false) => {
  const title = `\`${entry.path}\``
  if (entry.directory) return [`### ${title}: a directory, not printed`, '']
  const buf = blobAt(root, at, entry.path)
  if (!buf) return [`### ${title}: not at the base`, '']
  // A NUL in its first 8,000 bytes makes a file binary, as git decides it.
  if (buf.subarray(0, 8000).includes(0)) return [`### ${title}: a binary file (${buf.length} bytes), not printed`, '']
  if (matches(cfg.generated || [], entry.path)) return [`### ${title} (${buf.length} bytes): ${entry.why}: generated, neither printed nor outlined`, '']
  const text = buf.toString('utf8')
  const lines = text === '' ? 0 : text.replace(/\n$/, '').split('\n').length
  const head = `### ${title} (${linesOf(lines)}, ${buf.length} bytes): ${entry.why}${note ? `: ${note}` : ''}`
  if (bare) return [head, '']
  const items = itemsOf(entry.path, text)
  const shown = items.slice(0, ITEMS).map((x) => `- line ${x.line}: ${x.name}`)
  const more = items.length > ITEMS ? [`- and ${items.length - ITEMS} more`] : []
  return [head, '', ...(items.length ? [...shown, ...more] : ['No public items outlined.']), '']
}

// A file the Read line names, as the base holds it: printed whole when it fits the bounds, else its fallback (outlined
// and named so; null, given none, so the caller prints its own).
const fileAt = (root, cfg, at, bounds, entry, fallback) => {
  const buf = blobAt(root, at, entry.path)
  if (entry.directory || !buf || buf.subarray(0, 8000).includes(0)) return fallback && { lines: fallback, whole: false }
  const text = buf.toString('utf8')
  const got = take({ ...bounds }, text, NUMBER)
  if (!got.shown || got.cut) return fallback && { lines: fallback, whole: false }
  return { lines: [`### \`${entry.path}\` (${linesOf(got.lines)}, ${got.bytes} bytes)`, '', ...fenced(numbered(got.shown)), ''], whole: true }
}

// The glossary's text of the commands: the surface's entries, then the paragraphs naming them, each line with its
// number in the glossary, bounded as a file is.
const glossaryAt = (root, at, bounds, entry) => {
  const g = entry.glossary
  const title = `\`${entry.path}\`: its text of ${g.verbs.map((v) => `\`pinax ${v}\``).join(', ')}`
  const lines = (blobAt(root, at, entry.path) || Buffer.from('')).toString('utf8').replace(/\n$/, '').split('\n')
  const head = g.entries.length
    ? [`The Command-line surface (line ${g.surface}): ${g.entries.map((e) => `\`${e}\``).join(' · ')}`, '']
    : [`The Command-line surface names none of them.`, '']
  if (!g.lines.length) return [`### ${title}`, '', ...head, 'No other paragraph names them.', '']
  const got = take(bounds, `${g.lines.map((n) => lines[n - 1]).join('\n')}\n`, NUMBER)
  if (!got.shown) return [`### ${title}`, '', ...head, `Its paragraphs naming them, lines ${g.lines.join(', ')}: left out, ${got.bytes} bytes; read them yourself.`, '']
  const shown = got.shown.map((l, i) => `${String(g.lines[i]).padStart(NUMBER - 1)}\t${l}`)
  const cut = got.cut ? [`Cut at a line's end: its lines after ${g.lines[got.shown.length - 1]} (${g.lines.slice(got.shown.length).join(', ')}) left out; read them yourself.`, ''] : []
  return [`### ${title}`, '', ...head, ...fenced(shown), '', ...cut]
}

// The lines of the reference its section cites, under a heading that says what they are (BEHAVIOUR), then one unit a
// range, each given within the bounds when it is printed, and named alone (its fallback, its size reckoned at the
// bound, which no total passes) when nothing of it fits; the reference named, and nothing given, when it is not where
// the config says.
const referenceUnits = (root, cfg, ranges, limit) => {
  const at = referenceAt(root, cfg)
  const name = at ? path.basename(at) : 'the reference'
  const said = [`## Brain's behaviour to match: ${name} ${ranges.map(([a, b]) => (a === b ? a : `${a}–${b}`)).join(', ')}`, '', BEHAVIOUR, '']
  return [{ fallback: said, print: () => ({ lines: said }) }, ...rangeUnits(at, name, ranges, limit)]
}
// What brain's cited lines are to the builder (EP16's AC103): the behaviour to match at the published language, never
// code to translate.
const BEHAVIOUR =
  "What brain does at these lines is the behaviour to match where the glossary pins it, at the published language (what a command prints, refuses, writes and exits with), never code to translate: brain's loops, parsers and Python types carry over only where the published result depends on them, and behind the published language the standard library, a crate or a program Pinax runs does the job first (AGENTS.md, \"The reference behaviour\" and rule 10)."
// What the builder is told before it writes its own code (EP16's AC104), in the facts file and the brief.
export const TOOLS_FIRST =
  'Tools first: before writing a parser, a format, a matcher, a date or path routine, a worker pool or a test helper, use the standard library, a crate the workspace has, a maintained crate or a feature of git, git-crypt, gpg or dstask; our own code only where none does the job, with the reason in a comment where it is written (AGENTS.md rule 10, D-003).'
const rangeUnits = (at, name, ranges, limit) => {
  let lines = null
  try {
    lines = fs.readFileSync(at, 'utf8').replace(/\n$/, '').split('\n')
  } catch {
    const said = [`${name} is not at ${at || 'any path'} (the loop's config, facts.reference): none of its lines ${ranges.map(([a, b]) => (a === b ? a : `${a}–${b}`)).join(', ')} are given.`, '']
    return [{ fallback: said, print: () => ({ lines: said }) }]
  }
  return ranges.map(([a, b]) => {
    const title = `${name} ${a === b ? `line ${a}` : `lines ${a}–${b}`}`
    if (a > lines.length) {
      const past = [`### ${title}: past its end (${linesOf(lines.length)})`, '']
      return { fallback: past, print: () => ({ lines: past }) }
    }
    const part = lines.slice(a - 1, Math.min(b, lines.length))
    const text = `${part.join('\n')}\n`
    return {
      fallback: [`### ${title}: left out, ${Buffer.byteLength(text)} bytes, ${linesOf(part.length)}: the facts reached ${limit} bytes in all; read them in ${at}`, ''],
      print: (bounds) => ({ lines: given(bounds, title, text, a, (next) => `read on from line ${next} of ${at}`, `read them in ${at}`) }),
    }
  })
}

// A text given within the bounds, its lines numbered from `from`: whole, cut with its line count and where it
// stopped, or named alone with its size and line count.
const given = (bounds, title, text, from, rest, left) => {
  const got = take(bounds, text, NUMBER)
  if (got.long) return [`### ${title}: left out, ${got.bytes} bytes, ${linesOf(got.lines)}: its first line alone passes ${bounds.file} bytes; ${left}`, '']
  if (!got.shown) return [`### ${title}: left out, ${got.bytes} bytes, ${linesOf(got.lines)}: the facts reached ${bounds.limit ?? bounds.total} bytes in all; ${left}`, '']
  const end = from + got.shown.length - 1
  const head = got.cut
    ? `### ${title} (${linesOf(got.lines)}, ${got.bytes} bytes): cut at a line's end, stopped at line ${end}, its first ${bounds.file} bytes at most; ${rest(end + 1)}`
    : `### ${title} (${linesOf(got.lines)}, ${got.bytes} bytes)`
  return [head, '', ...fenced(numbered(got.shown, from)), '']
}

// The builder's facts file (P16, P37): the story's own section of its epic, then what it reads first, computed from the
// base (D-010), each entry named with why. It prints whole only what the builder must work from word for word: the
// glossary's text of its commands, the lines of brain.py its section cites (outside the checkout) and the files its Read
// line names, numbered; every other file it computes it outlines (outlineOf). The whole stays within the config's
// facts.bound (32 KB): the outlines come first in the reckoning, and each text is printed only in what is left after
// the fallback of every text after it (a Read file's outline, a range named alone) is kept, so whichever falls back
// fits. A text that does not fit is cut at a line (brain.py's lines, the glossary's) or outlined and named so (a Read
// file). Written beside the brief's record; it returns the file and the files it printed whole.
const builderFacts = (root, cfg, record, at) => {
  const limit = cfg.facts?.bound ?? 32768
  const out = [
    `# ${record.story.id}: ${record.story.title}: what the builder reads first`,
    '',
    `Written by the brief at ${record.at}, from the checkout as it stood at ${(git(['rev-parse', 'HEAD'], { cwd: root, allow: true }) || '').slice(0, 12)}. Read this before any other file. It prints whole only what you must work from word for word: the story's section, the glossary's text of its commands, the lines of brain.py its section cites (brain's behaviour to match, never code to translate) and the files its Read line names, numbered. Every other file it outlines: its path, size and why, and its public items each with its line number, never its text; a generated file by its path and size alone. Open an outlined file at the ranges you need. It stays within ${limit} bytes: a cited range that does not fit is cut at a line's end, and a Read file that does not fit is outlined and named so.`,
    '',
    TOOLS_FIRST,
    '',
  ]
  let text = ''
  try {
    text = fs.readFileSync(path.resolve(root, record.epic_path || ''), 'utf8')
  } catch {
    text = ''
  }
  const section = sectionIn(text, record.story.id).replace(/\s+$/, '')
  if (section) {
    const from = text.slice(0, text.indexOf(section)).split('\n').length
    out.push(`## Its section of ${record.epic_path}, lines ${from}–${from + section.split('\n').length - 1}`, '', ...fenced(numbered(section.split('\n'), from)), '')
  } else out.push(`## Its section: not found in ${record.epic_path || `the epic ${record.epic}`}`, '')

  out.push(
    `## What it reads first, computed at ${cfg.base} ${at.slice(0, 12)}`,
    '',
    `Computed from ${cfg.base} when the brief ran, never written ahead (D-010): the module and the glossary's text of each command its Commands line names, the lines of brain.py its section cites, the files its Read line names, then each context it declares: its crate root, the files declaring its ports and its published files. It says what to read, never what to change; explore the rest yourself.`,
    '',
  )
  if (!record.read.length) out.push("Nothing: no command, no line citing brain's behaviour, no Read line, and no file its contexts name.", '')
  for (const e of record.read) {
    out.push(e.reference ? `- ${path.basename(e.path)} lines ${e.ranges.map(([a, b]) => (a === b ? a : `${a}–${b}`)).join(', ')}: ${e.why}` : `- \`${e.path}\`: ${e.why}${e.reference || e.glossary || e.named ? '' : ' (outlined)'}`)
  }
  out.push('')
  const ranges = section ? citedOf(cfg, section) : []
  if (!ranges.length) out.push(`Its section cites no lines of brain.py.`, '')

  // What it prints whole, a unit each (a range of brain.py, the glossary's text, a Read file), each with its fallback:
  // a Read file's outline, which `bare` gives without its items.
  const NOT_FIT = `outlined, as it does not fit what is left of the facts file's ${limit} bytes; open the ranges you need`
  const units = record.read.flatMap((e) => {
    if (e.reference) return referenceUnits(root, cfg, e.ranges, limit)
    if (e.glossary) {
      const fallback = glossaryAt(root, at, { file: limit, total: 0, used: 0 }, e)
      return [{ fallback, print: (bounds) => ({ lines: glossaryAt(root, at, bounds, e) }) }]
    }
    if (e.named && e.commands) {
      // The glossary the Read line names: whole when it fits, else the text of the story's commands, as when it is
      // not named.
      const excerpt = { ...e, glossary: e.commands }
      const fallback = glossaryAt(root, at, { file: limit, total: 0, used: 0 }, excerpt)
      return [{ path: e.path, fallback, print: (bounds) => fileAt(root, cfg, at, bounds, e, null) || { lines: glossaryAt(root, at, bounds, excerpt), whole: false } }]
    }
    if (e.named) {
      const unit = { path: e.path, fallback: outlineOf(root, cfg, at, e, NOT_FIT), bare: outlineOf(root, cfg, at, e, NOT_FIT, true) }
      unit.print = (bounds) => fileAt(root, cfg, at, bounds, e, unit.fallback)
      return [unit]
    }
    return []
  })
  // Every other file, outlined. When the outlines and the fallbacks alone pass the bound, the outlines lose their items,
  // then the Read files' fallbacks theirs, then the outlines go, the list above naming each file: the whole stays within.
  const bytes = (lines) => (lines.length ? Buffer.byteLength(lines.join('\n')) + 1 : 0)
  const reserveOf = () => units.map((_, i) => units.slice(i).reduce((n, u) => n + bytes(u.fallback), 0))
  const computed = record.read.filter((e) => !(e.reference || e.glossary || e.named))
  const heading = computed.length ? [`## Outlined, as ${cfg.base} holds them: open the ranges you need`, ''] : []
  let outlines = [...heading, ...computed.flatMap((e) => outlineOf(root, cfg, at, e))]
  let reserve = reserveOf()
  const over = () => bytes(out) + bytes(outlines) + (reserve[0] || 0) > limit
  if (over()) outlines = [...heading, ...computed.flatMap((e) => outlineOf(root, cfg, at, e, '', true))]
  if (over()) {
    for (const u of units) if (u.bare) u.fallback = u.bare
    reserve = reserveOf()
  }
  if (over() && computed.length) outlines = [`## Outlined: left out, as the outlines pass the facts file's ${limit} bytes; the list above names each file`, '']
  const whole = []
  units.forEach((u, i) => {
    const bounds = { file: limit, total: limit - bytes(outlines) - (reserve[i + 1] || 0), used: bytes(out), limit }
    const got = u.print(bounds)
    if (got.whole) whole.push(u.path)
    out.push(...got.lines)
  })
  out.push(...outlines)
  const file = path.join(recordsOf(root, cfg, record.story.id), cfg.facts?.file || 'facts.md')
  fs.mkdirSync(path.dirname(file), { recursive: true })
  fs.writeFileSync(file, `${out.join('\n').replace(/\n+$/, '')}\n`)
  return { file: path.relative(root, file), whole }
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
// what the brief records and what `start` sets the session at, computed once for both. Writes nothing.
const planOf = (root, cfg, args, usage) => {
  // An id given in the words before D-012 (`brief S16 E67`) is read as its new one.
  const [ref, storyArg] = [mapping.epicId(args[0]), args[1] && mapping.storyId(args[1])]
  if (!ref) refuse(usage)
  const out = epic(root, cfg, ref, storyArg)
  const saved = storyArg ? mapping.briefRecord(readJson(path.join(recordsOf(root, cfg, storyArg), 'brief.json'))) : null
  let story = out.story
  let criteria = criteriaOf(cfg, out, story)
  if (!story) {
    // A story the branch has marked done keeps the brief it was built from.
    const onlyDone = (out.not_ready || []).every((r) => new RegExp(cfg.epic?.done || ' is already done$').test(r))
    if (!(saved && onlyDone)) {
      return { status: 1, text: `not ready:\n${(out.not_ready || []).map((r) => `  - ${r}`).join('\n')}` }
    }
    story = saved.story
    criteria = saved.criteria
  }
  // The size and the risk as the base has them, whatever the checkout says; a story the checkout has marked done
  // keeps the calls its brief took.
  const atBase = fieldsAtBase(root, cfg, out.path || saved?.epic_path, story.id)
  const declared = atBase
    ? declaredOf(story.id, atBase)
    : !out.story && saved?.declared
      ? { ...saved.declared, missing: [], gap: null }
      : { missing: [`${story.id} is in no epic on the base: a change to the specs lands a story, its size and its risk before its build`] }
  if (declared.missing.length) return { status: 1, text: `not ready:\n${declared.missing.map((r) => `  - ${r}`).join('\n')}` }
  story = { ...story, size: declared.size || story.size }
  // What the builder reads first is computed from the base, and a Read line names files the base holds: a path it
  // does not makes the story not ready, so a stale entry is caught now and never trusted (D-010).
  const at = base(root, cfg, story.id)
  const held = treeAt(root, at)
  const stale = (story.read || []).filter((r) => {
    const p = r.path.replace(/\/$/, '')
    return !held.files.has(p) && !held.dirs.has(p)
  })
  if (stale.length) {
    return {
      status: 1,
      text: `not ready:\n${stale.map((r) => `  - ${story.id}'s Read line names \`${r.path}\`, which ${cfg.base} at ${at.slice(0, 12)} does not hold: name a file that exists, in a change to the specs (docs/design/epics/index.md, Format; D-010)`).join('\n')}`,
    }
  }
  // The risk the story declares, raised by its floors (what the diff already triggers, a spec's own Risk: as the base
  // has it), and never by a list of paths: before the code the declared call is the prediction (D-007, D-010).
  // The story's own base: right after another story landed, before this one has a brief, that story's diff is not this one's.
  const changed = commits(root, at).flatMap((c) => c.files)
  const deleted = [...new Set(changed.filter((f) => f.status === 'D').map((f) => f.path))]
  const fromDiff = riskOf(cfg, [...new Set(changed.map((f) => f.path))], deleted)
  const spec = atBase ? specRisk(atBase.done_when) : !out.story && saved ? saved.risk?.spec || null : specRisk(story.done_when)
  const level = [declared.risk || 'low', fromDiff.level, spec || 'low'].reduce(higher, 'low')
  const past = reports(root, cfg).filter((r) => r.story !== story.id)
  const builder = builderFor(root, cfg, level, story, past, saved)
  return { out, saved, story, criteria, atBase, declared, at, held, changed, fromDiff, spec, level, past, builder }
}

export const brief = async (args) => {
  const root = top()
  const cfg = config()
  const plan = planOf(root, cfg, args, 'usage: brief <epic> [<story>]')
  if (plan.status) return plan
  const { out, saved, story, criteria, atBase, declared, at, held, changed, fromDiff, spec, level, past } = plan
  const table = declarationTable()
  // The contexts the story declares, in the declaration's order (D-010).
  const declaredContexts = (table?.contexts || []).filter((c) => (story[cfg.epic?.contexts || 'contexts'] || []).includes(c.name))
  const contexts = declaredContexts.map((c) => c.name)
  const list = files(root, cfg)
  // A declared context's crate counts for the map before it exists, so a crate the story creates is a domain already.
  const roots = declaredContexts.filter((c) => c.crate).map((c) => `${c.crate}/src/lib.rs`)
  const map = domains(cfg, [...new Set([...list, ...roots])])
  const named = []
  const gaps = []
  for (const entry of story.touches || []) {
    const found = touchedAll(map, entry)
    for (const d of found) if (!named.includes(d)) named.push(d)
    if (!found.length) gaps.push(entry)
  }
  // The domains the declared contexts' paths reach: every one holding a path of theirs (D-010).
  const reached = [...new Set([...list, ...roots])].filter((f) => declaredContexts.some((c) => matches(c.paths || [], f)))
  for (const d of map) if (!named.includes(d) && reached.some((f) => matches(d.paths, f))) named.push(d)
  // An estimate the loop cannot set against what it measures: lines of code and of tests added. A project whose
  // epics state no estimate (the config's epic.estimates false) has no such gap.
  const estimateGap = cfg.epic?.estimates === false || estimateOf(story.estimate)
    ? null
    : `the estimate "${String(story.estimate || '').replace(/\s+/g, ' ').trim()}" states no lines of code and of tests added, as the gate measures them`
  if (estimateGap) gaps.push(estimateGap)
  if (declared.gap) gaps.push(declared.gap)
  const sheet = named.map((d) => facts(root, cfg, map, list, d, past))

  const triggers = fromDiff.triggers

  const record = {
    epic: out.epic,
    epic_path: out.path ? path.relative(root, path.resolve(root, out.path)) : saved?.epic_path || null,
    story,
    criteria: criteria.map((c) => ({ label: c.label, tag: c.tag || c.code, text: c.text })),
    done_commands: saved && !out.story ? saved.done_commands : doneCommands(root, cfg, out.path, story.id),
    contexts,
    domains: sheet,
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
  record.read = readListOf(root, cfg, at, held, table, story, declaredContexts, sectionAtCheckout(root, record))
  const written = builderFacts(root, cfg, record, at)
  record.facts = written.file
  // The files it printed whole: the report counts the builder's reading them again before its first write (P38).
  record.facts_whole = written.whole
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
    ...sheet.map(
      (d) =>
        `domain ${d.name}: ${d.files} files, ${d.lines.code} lines of code and ${d.lines.tests} of tests; seams ${d.seams.join(', ') || 'none'}; depended on by ${d.dependents.join(', ') || 'none'}; ${d.past.length} past stories`,
    ),
    ...gaps.map((g) => (g === estimateGap || g === declared.gap ? `gap: ${g}` : `gap: Touches names no domain in "${g}"`)),
    ...record.flags.map((f) => `flag: ${f}`),
    ...triggers.map((t) => `trigger: ${t.trigger} (${t.level}): ${t.paths.slice(0, 5).join(', ')}${t.paths.length > 5 ? ', …' : ''}`),
    `builder: ${record.models.builder.model} at effort ${record.models.builder.effort}${record.models.builder.trial ? ` (the effort trial on ${cfg.models.builder.trial.sizes.join(' and ')} builds)` : ''}; reviewers: ${record.models.reviewers.map((r) => `${r.kind} (${r.model})`).join(', ')}`,
    TOOLS_FIRST.replace(/^Tools first: /, 'tools first: '),
    `facts: ${record.facts}: read it before any other file (the story's section, then what it reads first, computed at ${cfg.base}: ${record.read.length} ${record.read.length === 1 ? 'entry' : 'entries'}, the lines of brain.py its section cites among them)`,
    `loop: ${record.loop.source} ${record.loop.commit || ''} ${record.loop.digest.slice(0, 12)}`,
    `next: ${record.next.step}: ${record.next.why}`,
  ].join('\n')
  return { data: record, text, story: story.id, fields: { risk: level } }
}

// The command line that starts a story's build session (EP16's AC91, P36): `claude` at the model and the effort its
// brief sets the builder, `/pinax:feat <epic> <story>` its first message. Nothing inside a session changes its effort,
// so the risk's effort and the effort trial hold only when the session starts at them. It refuses a story the brief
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
  const line = argv.map(quoted).join(' ')
  return {
    data: { epic: plan.out.epic, story: plan.story.id, model: builder.model, effort: builder.effort, trial: Boolean(builder.trial), argv, line },
    text: line,
  }
}

// The story's review records, oldest first: each round of reviewers at one commit, with their findings and answers.
export const reviewRecords = (root, cfg, story) => {
  const dir = recordsOf(root, cfg, story)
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
// The general reviewers' re-rating of the size and the risk from the code, as review recorded it; null before. Of
// several, the one that rates the risk highest (the latest among equals), so a general review briefed again never
// takes away what an earlier one made due (D-007).
export const reratingOf = (records) =>
  records
    .flatMap((r) => (r.reviews || []).filter((v) => v.kind === 'general' && v.rerating))
    .sort((a, b) => LEVELS.indexOf(a.rerating.risk) - LEVELS.indexOf(b.rerating.risk) || byTime(a, b))
    .map((v) => v.rerating)
    .pop() || null
export const SEVERE = new Set(['critical', 'high'])

// The commits of a change made after a review record's: those after the commit it was made at, found by its head or,
// through a rebase that left the change as it was, by its patch-id; the whole change when neither finds it, so a
// rebase that altered it asks again rather than less.
// A review made at the change's last commit is found, past a rebase onto a base another lane moved, by that commit's
// own patch-id too: the range from the base then holds the other lane's commits, which no review read (AC93).
const sinceReview = (root, from, list, record) => {
  let at = list.findIndex((c) => c.sha === record.head)
  if (at < 0) at = list.findIndex((c) => sameChange(root, from, record, c.sha))
  if (at < 0 && record.head) {
    const own = commitPatch(root, record.head)
    if (own) at = list.findIndex((c) => commitPatch(root, c.sha) === own)
  }
  return at < 0 ? list : list.slice(at + 1)
}
const lastWith = (records, kind) => [...records].reverse().find((r) => (r.reviews || []).some((v) => v.kind === kind))

// The reviewers a fix calls again (P27): each one a risk row names whose latest review is followed by a commit that
// touches the row's paths (the architecture reviewer, on the declaration, its check or a decision record), with the
// paths and the head of that review.
export const calledAgain = (root, cfg, from, list, records) => {
  const out = []
  for (const row of (cfg.risk || []).filter((r) => r.reviewer)) {
    if (out.some((a) => a.kind === row.reviewer)) continue
    const last = lastWith(records, row.reviewer)
    if (!last) continue
    const paths = [...new Set(sinceReview(root, from, list, last).flatMap((c) => c.files.map((f) => f.path)))].filter((p) => matches(row.paths, p))
    if (paths.length) out.push({ kind: row.reviewer, head: last.head, paths })
  }
  return out
}

// Where the fixes the reviewer of the fixes reads begin (P27): its own latest review; before it, the first review of
// the code at high risk, or the first record holding a critical or high finding fixed, the tests reviewer's included,
// whichever came first. Null when neither calls it. A review first due after the fixes (security, docs, architecture)
// never stands in for it: only a review of its own kind closes the fixes it has read.
export const fixesFrom = (records, after, level) => {
  const severe = records.find((r) => (r.reviews || []).some((v) => (v.findings || []).some((f) => SEVERE.has(f.severity) && f.answer?.fixed)))
  const first = [level === 'high' ? after[0] : null, severe].filter(Boolean).sort(byTime)[0]
  if (!first) return null
  return { record: lastWith(records, 'fix') || first, severe: Boolean(severe) }
}

// Whether the change touches the docs, so the docs part of the review is due.
// The specs are skipped where they are, and where they were before D-012 (mapping.mjs).
const touchesDocs = (cfg, paths) =>
  paths.some((p) => matches(cfg.docsPaths || [], p) && !matches([...(cfg.docsSkip || []), `${mapping.SPECS.before}/**`], p))

const go = (step, why, run = null) => ({ step, why, run: run || (step === 'stop' ? null : `${ENTRY} ${step === 'review-fix' || step === 'review-tests' ? `review brief ${step.slice(7)}` : step}`) })

// Why a reviewer is called again: the paths a fix after its review touched.
const againWhy = (a) =>
  `a fix since the ${a.kind} review at ${a.head.slice(0, 12)} changes ${a.paths.join(', ')}: the ${a.kind} reviewer reads the fixes since`

// Whether CI's record leaves the verdict open: a run still going, or one rerun for want of a runner; why, or null.
const ciOpen = (ci) => (ci.ok === null || (ci.running && ci.ok !== false) ? ci.open || 'still running' : null)

// A red CI run on a story's pushed head: its fix's steps, never a stop that holds the story at that head for good
// (AC93): a commit of its own carrying the story's trailer and Fixes-story:, as the tally counts a fix of landed code,
// then the gate, the fix reviewer on the commits since that head, ready and push; `ci` follows the new head, and the
// story lands once its newest head's CI passed. A change to the specs alone still stops for David.
const redCi = (story, where, ci) => {
  const failed = `CI failed at ${where}: ${(ci.why || []).join('; ')}`
  if (isSpec(story)) return go('stop', `${failed}: fix it in a commit of its own before the next story`)
  return go(
    'fix',
    `${failed}: fix it in a commit of its own carrying Story: ${story} and Fixes-story: ${story} (git commit -m … -m "Story: ${story}" --trailer "Fixes-story: ${story}"); then gate, the fix reviewer on the commits since ${where}, ready, push`,
    'git commit',
  )
}

// Whether the fix reviewer has read the fix since a red head: its latest review is of one of the commits after that
// head, and no commit follows it.
const fixRead = (root, from, mine, records, redAt) => {
  const since = sinceReview(root, from, mine, { head: redAt })
  const last = lastWith(records, 'fix')
  if (!last || !since.length) return false
  const after = sinceReview(root, from, mine, last)
  return after.length === 0 && after !== mine
}
// Where the fix of a red head begins: the base HEAD left (its merge-base with the base), which holds the red head and,
// after a rebase onto a base another lane moved, that lane's commits too, so the fix's range and its size are its own
// commits alone (AC93).
export const fixBase = (root, cfg) => git(['merge-base', 'HEAD', cfg.base], { cwd: root, allow: true })

// The last steps, a story's and a spec change's alike: the ready record, the push to the base's branch (Pinax has no
// pull requests: HEAD goes to main, and only with its ready record), CI on the pushed HEAD, the report. Whether HEAD
// landed is asked of the base, fetched first, and CI of its runs, never of anyone's word. A change pushed by hand, as
// it is or as the same patches, has landed all the same: its CI and its report are still asked for (P11).
const outgoing = (root, cfg, dir, story, tip) => {
  const report = readJson(path.join(dir, 'report.json'))
  if (report && report.status === 'landed' && report.head === tip) return go('done', `${story} landed`, `${ENTRY} health`)
  const pushed = readJson(path.join(dir, 'push.json'))
  let at = null
  if (pushed?.head === tip) at = landed(root, cfg, tip) ? tip : null
  else {
    fetchBase(root, cfg)
    at = landedAs(root, cfg, tip)
  }
  if (!at) {
    if (!fs.existsSync(path.join(dir, `ready-${tip}.json`))) return go('push', 'the change is gated and reviewed: run ready, then push', `${ENTRY} ready`)
    return go('push', 'ready: push HEAD', `${ENTRY} push`)
  }
  const ci = readJson(path.join(dir, 'ci.json'))
  const where = at.slice(0, 12)
  if (cfg.ci && (!ci || ci.head !== at)) return go('ci', `pushed: follow its CI runs (ci returns within ${cfg.ci.timeout || 240} s; run it again while they go on)`, `${ENTRY} ci`)
  if (cfg.ci && ciOpen(ci)) return go('ci', `CI at ${where}: ${ciOpen(ci)}`, `${ENTRY} ci`)
  if (cfg.ci && !ci.ok) return redCi(story, where, ci)
  return go('report', `${story} landed: write the run's report`, `${ENTRY} report --status landed`)
}

// A change none of whose commits are left since the base: landed, by the loop's push or by hand (lib.mjs landing), or
// null. Its CI and its report are still asked for, at the head that landed, and a red run still stops the next story;
// then the next one is the epic reader's.
const landedState = (root, cfg, dir, story) => {
  const pushed = landing(root, cfg, story)
  if (!pushed) return null
  const at = pushed.head.slice(0, 12)
  const ci = readJson(path.join(dir, 'ci.json'))
  if (cfg.ci && (!ci || ci.head !== pushed.head)) {
    return go('ci', `${story} landed at ${at}, its CI not yet seen to its end: run ci (it follows the pushed head)`, `${ENTRY} ci`)
  }
  if (cfg.ci && ciOpen(ci)) return go('ci', `${story} landed at ${at}; CI: ${ciOpen(ci)}`, `${ENTRY} ci`)
  if (cfg.ci && !ci.ok) {
    // A fix pushed by hand with no gate: the base holds commits of the story past the red head that no gate saw, and
    // the loop follows only what it gated; it is built again on the red head, gated and reviewed, and found in the base
    // by its patches.
    const later = (git(['log', '--format=%H', '-E', `--grep=${mapping.trailerGrep(story)}`, `${pushed.head}..${cfg.base}`], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
    if (later.length) {
      const oldest = later[later.length - 1].slice(0, 12)
      return go(
        'fix',
        `CI failed at ${at}, and ${cfg.base} holds ${later.length > 1 ? `${later.length} commits` : 'a commit'} of ${story} past it no gate saw (${later.map((c) => c.slice(0, 12)).join(', ')}), pushed by hand: build ${later.length > 1 ? 'them' : 'it'} again on the red head (git reset --hard ${at} && git cherry-pick ${later.length > 1 ? `${oldest}^..${later[0].slice(0, 12)}` : oldest}), then gate, the fix reviewer, and next; the landing finds ${later.length > 1 ? 'them' : 'it'} in the base by ${later.length > 1 ? 'their' : 'its'} patches`,
        `git reset --hard ${at}`,
      )
    }
    return redCi(story, at, ci)
  }
  const report = readJson(path.join(dir, 'report.json'))
  if (!report || report.status !== 'landed') return go('report', `${story} landed at ${at}: write the run's report`, `${ENTRY} report --status landed`)
  return go('done', `${story} landed at ${at}: build the next ready story`, `${cfg.launcher} epic next`)
}

// A change to the specs alone: the gate, one spec reviewer (and the architecture reviewer when it touches the
// declaration), every finding answered, then out as a build goes.
const specState = (root, cfg, story) => {
  const spec = specChange(root, cfg)
  if (!spec || spec.id !== story) return landedState(root, cfg, recordsOf(root, cfg, story), story) || go('stop', `the branch is no longer the change to the specs ${story}`)
  if (spec.others.length) return go('stop', `${story} touches more than the specs: ${spec.others.join(', ')}`)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  const gated = readJson(path.join(dir, `gate-${tip}.json`))
  if (!gated) return go('gate', `no gate record for HEAD ${tip.slice(0, 12)}`)
  if (!gated.ok) return go('fix', `the gate failed at HEAD: ${(gated.why || []).join('; ')}`, 'git commit')
  const records = reviewRecords(root, cfg, story)
  const all = findingsOf(records)
  const stopped = all.filter((f) => f.answer?.stopped).map((f) => f.id)
  if (stopped.length) return go('stop', `a rejected critical or high finding (${stopped.join(', ')}) waits for David`)
  const done = new Set(records.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  const missing = ['spec', ...calledBy(cfg, spec.paths)].filter((k) => !done.has(k))
  if (missing.length) return go('review', `no review yet by ${missing.join(', ')}`, `${ENTRY} review brief ${missing[0]}`)
  const from = base(root, cfg)
  const open = all.filter((f) => !f.answer)
  if (open.length) return go('fix', `findings open: ${open.map((f) => f.id).join(', ')}: fix each in a commit or answer it in writing`, `${ENTRY} review answer <id>`)
  // Once the round of fixes is answered, a reviewer the paths call reads it again: one re-read per round.
  const again = calledAgain(root, cfg, from, spec.commits, records)
  if (again.length) return go('review', againWhy(again[0]), `${ENTRY} review brief ${again[0].kind}`)
  // A critical or high finding fixed, in any record: a spec reviewer reads the change again, an architecture review
  // made since standing in for nothing.
  const severeFixed = all.some((f) => SEVERE.has(f.severity) && f.answer?.fixed)
  const lastSpec = lastWith(records, 'spec')
  if (severeFixed && sinceReview(root, from, spec.commits, lastSpec).length) return go('review', 'a critical or high finding was fixed: a spec reviewer reads the change again', `${ENTRY} review brief spec`)
  return outgoing(root, cfg, dir, story, tip)
}

// The one next step, from the branch's state and the scripts' records, never from anyone's word.
export const state = (root, cfg, story) => {
  if (isSpec(story)) return specState(root, cfg, story)
  const dir = recordsOf(root, cfg, story)
  const said = mapping.briefRecord(readJson(path.join(dir, 'brief.json')))
  if (!said) return go('brief', `no brief of ${story} yet`, `${ENTRY} brief <epic> ${story}`)
  const from = base(root, cfg)
  const mine = commits(root, from).filter((c) => c.story === story)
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
  const patch = (sha) => patchOf(root, from, sha)
  const same = (r, sha) => sameChange(root, from, r, sha)
  const testsCommit = testsCommitOf(cfg, mine, dir, patch)
  const testPaths = new RegExp(cfg.testPaths)
  // A refactor with no tests commit opens with its code.
  const untested = Boolean(refactor) && !testsCommit.tests
  const strays = untested ? [] : testsCommit.files.filter((f) => !testPaths.test(f.path)).map((f) => f.path)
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
  // What runs before the code follows the declared risk, at its floors as the tests commits had them, so code that
  // raises the diff later asks for no reviewer of tests already built on; what runs after it, the re-rating (D-007).
  const before = riskNow(root, cfg, said, mine.slice(0, testsCommit.count)).level
  const records = reviewRecords(root, cfg, story)
  const kinds = (rs) => new Set(rs.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  if (before === 'high' && !only && !untested && !kinds(records.filter((r) => same(r, testsCommit.sha))).has('tests')) {
    return go('review-tests', 'at high risk a reviewer reads the tests commit before the build')
  }
  if (!untested && mine.length === testsCommit.count) {
    return go('build', noRed ? 'a refactor with no red: its tests pass on the code as it is: build the swap, keeping them, and commit it with the Story: trailer' : 'the tests are red: build the code, and commit it with the Story: trailer', 'git commit')
  }
  // After a red CI run on a pushed head of the story, the commits since it are its fix, each carrying Fixes-story:
  // beside its Story: trailer (AC93); one without it is named before it is gated.
  const redAt = redHeadIn(dir, mine, tip)
  const unmarked = redAt ? sinceReview(root, from, mine, { head: redAt }).filter((c) => !c.fixes.map(mapping.storyId).includes(story)) : []
  if (unmarked.length) {
    return go(
      'fix',
      `${unmarked.map((c) => c.sha.slice(0, 12)).join(', ')} ${unmarked.length > 1 ? 'fix' : 'fixes'} the red CI run at ${redAt.slice(0, 12)} with no Fixes-story: ${story} trailer: amend ${unmarked.length > 1 ? 'each' : 'it'} to carry it beside its Story: ${story}`,
      'git commit --amend',
    )
  }
  const gated = readJson(path.join(dir, `gate-${tip}.json`))
  if (!gated) return go('gate', `no gate record for HEAD ${tip.slice(0, 12)}`)
  if (!gated.ok) return go('build', `the gate failed at HEAD: ${(gated.why || []).join('; ')}`, 'git commit')
  const after = records.filter((r) => !same(r, testsCommit.sha))
  const level = riskNow(root, cfg, said, mine, reratingOf(after)).level
  // Every finding waits for its answer, the tests reviewer's too.
  const all = findingsOf(records)
  if (all.some((f) => f.answer?.stopped)) {
    const ids = all.filter((f) => f.answer?.stopped).map((f) => f.id)
    return go('stop', `a ${ids.length > 1 ? 'rejected critical or high findings' : 'rejected critical or high finding'} (${ids.join(', ')}) waits for David`)
  }
  const changed = mine.flatMap((c) => c.files.map((f) => f.path))
  // The security reviewer waits for the general review, whose re-rating says whether it is due; a general review with
  // none (one recorded before re-ratings) leaves the declared risk at its floors to say it.
  const due = [
    'general',
    ...(touchesDocs(cfg, changed) ? ['docs'] : []),
    ...(kinds(after).has('general') && level === 'high' ? ['security'] : []),
    ...calledBy(cfg, changed),
  ]
  const missing = due.filter((k) => !kinds(after).has(k))
  if (missing.length) return go('review', `no review yet by ${missing.join(', ')}`, `${ENTRY} review brief ${missing[0]}`)
  const open = all.filter((f) => !f.answer)
  if (open.length) return go('fix', `findings open: ${open.map((f) => f.id).join(', ')}: fix each in a commit or answer it in writing`, `${ENTRY} review answer <id>`)
  // An answer names its fix by commit; one whose commit the branch holds neither by hash nor by patch (a rebase that
  // dropped or changed it) is stale, and is answered again before ready (AC95).
  const stale = all.filter((f) => f.answer?.fixed && !fixNow(root, mine, f.answer))
  if (stale.length) {
    return go(
      'fix',
      `stale ${stale.length > 1 ? 'answers' : 'answer'}: ${stale.map((f) => `${f.id}'s fix ${f.answer.fixed.slice(0, 12)}`).join(', ')}, which the branch no longer holds by hash or by patch: answer ${stale.length > 1 ? 'each' : 'it'} again with the commit that fixes it now, or in writing`,
      `${ENTRY} review answer ${stale[0].id} --fixed <commit>`,
    )
  }
  // Once the round of fixes is answered, a reviewer the paths call reads it again when a fix after its review touches
  // them: one re-read per round.
  const again = calledAgain(root, cfg, from, mine, after)
  if (again.length) return go('review', againWhy(again[0]), `${ENTRY} review brief ${again[0].kind}`)
  // The fix of a red CI run: the fix reviewer reads the commits since the red head (AC93).
  if (redAt && !fixRead(root, from, mine, records, redAt)) {
    return go('review-fix', `CI failed at ${redAt.slice(0, 12)}: a reviewer reads the fix, the commits since it`)
  }
  const fixes = fixesFrom(records, after, level)
  if (fixes && sinceReview(root, from, mine, fixes.record).length) {
    return go('review-fix', level === 'high' ? 'at high risk a reviewer reads the fixes' : 'a critical or high finding was fixed: a reviewer reads the fix')
  }
  return outgoing(root, cfg, dir, story, tip)
}

// The builder's requests in this session since the story was first briefed, by model and effort, beside the brief's,
// when they ran off it: nothing in the loop sets a session's effort, so `next` says so while the build goes on
// (EP16's AC33). Null with no session, no transcript, or a builder that ran as briefed.
const offBrief = (root, cfg, story, session) => {
  const said = mapping.briefRecord(readJson(path.join(recordsOf(root, cfg, story), 'brief.json')))
  const briefed = said?.models?.builder
  if (!briefed || !session) return null
  const briefs = readLines(path.join(recordsOf(root, cfg, story), 'events.jsonl')).filter((e) => e.step === 'brief' && e.exit === 0)
  const since = Date.parse(briefs[0]?.at || said.at)
  const split = splitOf(requestsOf(path.join(projectDir(root), `${session}.jsonl`), since))
  return split.length ? offText(briefed, split) : null
}

export const next = async (args) => {
  const root = top()
  const cfg = config()
  const { positional, opts } = options(args)
  const story = currentStory(root, cfg, opts.story || positional[0])
  const s = state(root, cfg, story)
  const off = isSpec(story) ? null : offBrief(root, cfg, story, opts.session || process.env.CLAUDE_CODE_SESSION_ID)
  const fixes = fixesNow(root, cfg, story)
  const said = fixes.map((f) => `${f.id} in ${f.commit ? f.commit.slice(0, 12) : 'none the branch holds'}${f.commit !== f.was ? ` (was ${f.was.slice(0, 12)})` : ''}`)
  return {
    data: { story, ...s, ...(off ? { off_brief: off } : {}), ...(fixes.length ? { fixes } : {}) },
    text: `${story}: ${s.step}: ${s.why}${s.run ? `\nrun: ${s.run}` : ''}${said.length ? `\nfixes: ${said.join(', ')}` : ''}${off ? `\nnote: ${off}; the brief only says the effort, the session sets it` : ''}`,
  }
}

// Each finding answered by a fix, by the commit that holds it now on the branch (by patch identity, through a
// rebase), beside the one its answer named; null where the branch holds it neither way (AC95). Empty once the change
// has left the branch.
const fixesNow = (root, cfg, story) => {
  const records = reviewRecords(root, cfg, story)
  const fixed = findingsOf(records).filter((f) => f.answer?.fixed)
  if (!fixed.length) return []
  const list = isSpec(story) ? specChange(root, cfg)?.commits || [] : commits(root, base(root, cfg)).filter((c) => c.story === story)
  if (!list.length) return []
  return fixed.map((f) => ({ id: f.id, commit: fixNow(root, list, f.answer), was: f.answer.fixed }))
}
// A finding as a brief lists it: its answer's fix named by the commit that holds it now (AC95).
const findingLine = (root, list, f) =>
  `- ${f.id} (${f.severity}) ${f.title} at ${f.where}: ${f.answer ? (f.answer.fixed ? `fixed in ${fixNow(root, list, f.answer) || `${f.answer.fixed}, which the branch no longer holds (stale)`}` : `answered: ${f.answer.rejected}`) : 'open'}`

// A reviewer's brief, written by the script from the story, its criteria, the records and the diff, never by the
// builder: the agent is told to read it and nothing else of the builder's.
const FOCUS = {
  general:
    'Correctness, acceptance, architecture and docs. Read the changed tests first: every test path changed since the red commit is listed below, a fixture and the harness among them, and a test changed after it needs a reason in its commit. Then map each clause of each criterion below (its given, its when, its then and each and) to the assertion that proves it, by file and line, or mark it unproven. Then the code: wrong behaviour, missed cases, broken error paths, tests that pass without proving the criterion. Then the architecture: AGENTS.md and the rules it imports, layers and adapters, one purpose per change. Then ask: what here does a tool, the standard library or a maintained crate already do? Code the diff adds that git, git-crypt, gpg, dstask, the standard library, a crate the workspace has or a maintained crate already does, and above all a port of brain\'s internals (its loops, parsers and Python types carried over where the published result does not depend on them) where one does, is a finding, unless a comment where it is written says why none does the job (AGENTS.md rule 10). Then the docs: every behaviour, command or file the change adds or alters is described where the docs keep it, and nothing documented is now false.',
  docs: 'Docs alone: every behaviour, command or file the change adds or alters is described where the docs keep it (AGENTS.md, the glossary for the published language, the store manual), every link resolves, and nothing documented is now false. Do not judge the code.',
  security:
    'Security, on the triggered paths below alone (or, when none is triggered and the risk is high by the general reviewer\'s re-rating, on the whole diff, by the re-rating\'s reason below), by their kind: secrets, keys or store content printed, logged or passed where they should not be; commands built from untrusted input; files read or written outside the store or the sandbox; a real store, home or GnuPG agent reachable from a test; file, process, network or environment calls outside the adapter crates the declaration names; plaintext that could reach git where git-crypt should have encrypted it; anything that would let a branch change what judges it, or let a change land without its gate and review.',
  tests:
    'The tests commit alone, before any code is written: does each test observe the seam the criterion names, and would each criterion below be proven once these tests pass? Map each clause to a test, or mark it unproven.',
  fix: 'The fixes alone: the diff since the last review, against the findings and the answers listed below. Is each fixed finding fixed, without breaking anything else?',
  architecture:
    'The architecture alone, as the change touches the declaration (docs/design/architecture/architecture.toml), its check (tools/archcheck, the generated clippy.toml files) or a decision record (docs/design/decisions/). When this brief says you read a change again, judge the fixes since your last review, in the range below. Judge it by AGENTS.md rules 1 to 5: contexts own facts, read only through the owner\'s public API and the `reads` the declaration allows; the domain is pure, the outside world reached through ports and adapters alone; one adapter per outside program; every fact has one source, a generated file derived, never kept by hand; invalid states cannot be written. Then the declaration against the code as it stands: each context\'s paths, the facts it owns, what it reads, the outside systems it uses and the published parts it owns are true of the crates, their dependencies and the glossary, and nothing was weakened to make a change pass. Then the generated files: every clippy.toml and the loop\'s declaration.json regenerated from the declaration (`scripts/dev cargo run -q -p archcheck -- --write`) in the same change, none edited by hand. Then the decision record: a change to the map has one in docs/design/decisions/ in the same change, saying why, as rule 1 asks. Do not judge anything else.',
  spec: 'The specs alone: the epics and docs this change touches, judged by the epic format (docs/design/epics/index.md) and AGENTS.md. Each epic, story and done check states outcomes, criteria and the seam where each is observed, never internals (function names, schema fields, prompt text, file layout) nor the tests to write; each `test` criterion can be proven by a test at a seam (a command, a check, a public API, a report), and each `person` criterion says what David checks; each story is one outcome within size M, a size being what it risks and holds, never its lines, its dependencies and open decisions stated, and a constraint David decided is kept. Judge slicing by the epic format\'s "Slicing": each story a vertical slice, ending with something run through `pinax` and seen (a command, its output, its exit code, a store file, a contract, a hook), its done check the black-box tests that show it and `scripts/dev check`, never a crate\'s own tests; no story of plumbing alone; each of its tests specifies behaviour through the harness and names no crate\'s internals (the build loop\'s own stories, whose black box is the loop\'s scripts, are the one exception). Each story it adds or changes declares its size and its risk, each with a reason: its size on its Size line, its reason after a colon when it shows a sign of holding too much, and its risk on its Risk line, the level, a colon, then the reason. Judge both calls and their reasons against the epics index (docs/design/epics/index.md, Format: the size\'s guidelines and the signs a story holds too much and those against a split, weighed, never counted; the risk table\'s triggers as known risk factors, and the logic of Gate, Encryption or Commits high): a call or a reason the index does not bear out is a finding. Each docs page it changes is true of the code as it stands, and its links resolve. Of each story ask: what here does a tool, the standard library or a maintained crate already do? A story that asks for a port of brain\'s internals (its loops, parsers or Python types, where only the published result must match) where git, git-crypt, gpg, dstask, the standard library or a maintained crate does the job is a finding (AGENTS.md rule 10, "The reference behaviour"). The change holds no code: do not judge any.',
}

// What a reviewer of a story that reshapes the tests alone judges besides its focus: it had no red to prove anything.
const RESHAPE =
  'This story reshapes the tests alone and changes no behaviour, so it had no red. Judge, for each criterion its tests proved before the change (read them at the base), that it is still proven after it, by file and line, or name the criterion no test proves any more; and that no assertion was weakened to pass.'

// What the general reviewer of a refactor judges besides its focus (index.md, Refactor): what its field says it keeps
// and deletes, checked against the diff.
const refactorLine = (field) =>
  `This story is a refactor: it changes no behaviour a person or an agent can see through \`pinax\`, and its Refactor field says what it keeps and what it deletes: "${field}". Check the deletion it names against the diff: the code it names is gone, a tool, the standard library or a maintained crate in its place, and nothing else changed; it had no red unless a test of its tests commit failed (a fix the swap makes), and the gate refused any edit to a black-box test or a golden it did not add, naming a test file it only added lines to: judge that each such line tests the fix the swap makes and weakens nothing.`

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

// What the general reviewer is asked of CI's and the check's time (AC75): the full check's phases at HEAD against the
// same phases in the base's last gated build measured alike (AC100), as the gate recorded them, a phase measured under
// load or a check measured cold said so, and the unit costs the config records, each
// with the platform it was measured on, when and by what: a unit measured again keeps its own date (ST71). Added time
// is a finding like any other.
const timeLines = (cfg, gate) => {
  const suite = gate?.suite || null
  const before = new Map((suite?.before || []).map((p) => [p.name, p.seconds]))
  const grew = new Set((suite?.grew || []).map((g) => g.name))
  const loaded = new Map((suite?.loaded || []).map((l) => [l.name, l]))
  const threshold = Math.round(((cfg.checkTime || {}).threshold || 1.25) * 100)
  const delta = (p) => {
    if (!suite?.against) return `${p.name} ${p.seconds} s`
    if (!before.has(p.name)) return `${p.name} ${p.seconds} s, new`
    if (loaded.has(p.name)) return `${p.name} ${p.seconds} s, begun under a load past ${suite.against}'s (${loaded.get(p.name).load}, was ${loaded.get(p.name).before_load}), not set against it`
    const d = Math.round((p.seconds - before.get(p.name)) * 10) / 10
    return `${p.name} ${p.seconds} s, was ${before.get(p.name)} s in ${suite.against} (${d >= 0 ? '+' : ''}${d} s)${grew.has(p.name) ? `, grown past ${threshold}%` : ''}`
  }
  const phases = suite?.phases
    ? `- The full check's phases at HEAD${suite.against ? `, against the base's last gated build measured alike, ${suite.against}` : suite.warm === false ? ', measured cold (dependencies compiled), so set against none' : ', with no gated build measured warm in this checkout to set them against'}: ${suite.phases.map(delta).join('; ')}.`
    : "- The full check's phases at HEAD: not recorded (no gate measured them)."
  const costs = cfg.costs || {}
  return [
    '## CI and check time',
    '',
    "Does this change add CI or check time? Weigh the phases below against the base's last gated build, and what the change adds at the unit costs below: a loop step or a test world in the loop's tests, a black-box test that starts the binary, a new dependency (built again on every cold cache), a CI job or a share of one. Added time is a finding like any other, its severity by what it adds against what it buys, and it is answered before `ready`.",
    '',
    phases,
    '- The unit costs, as the config records them, each with what measured it and when:',
    ...((costs.units || []).length
      ? costs.units.map((u) => `  - ${u.what}: ${u.cost} (measured on ${u.platform}, ${u.at || 'undated'}${u.from ? `, by ${u.from}` : ''})`)
      : ['  - none recorded']),
  ]
}

// The words every reviewer's brief ends with: the one answer the script reads from its transcript; the general
// reviewer's holds its re-rating flat beside its findings (D-007), with no object nested to close (P29).
const FINDINGS = '"findings": [{"severity": "critical|high|medium|low", "title": "one line", "where": "path:line", "why": "what is wrong and what would show it"}]'
const RERATING = '"size": "XS|S|M|past M", "size_reason": "one sentence", "risk": "low|medium|high", "risk_reason": "one sentence"'
const answerFor = (kind) => [
  `## Your answer`,
  '',
  'Say what you checked, briefly. End your last message with one fenced JSON block and nothing after it:',
  '',
  '```json',
  `{${FINDINGS}${kind === 'general' ? `, ${RERATING}` : ''}}`,
  '```',
  '',
  `An empty list when you find nothing. Report only what you can show in the code.${kind === 'general' ? ' The re-rating is always given, flat beside the findings, the same as the prediction or not: a review without it is not recorded.' : ''}`,
]

// What the general reviewer re-rates the size and the risk by, once the code is in (D-007): the calls declared with
// their reasons, and the facts a script gives: the risk the diff's paths trigger and the spec's, its floors; the lines
// the gate measured; the contexts of the declaration the diff reaches.
const rerateLines = (cfg, said, mine, gate, risk) => {
  const declared = said.declared || {}
  const paths = [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))]
  const contexts = contextsOf(declarationTable(), paths)
  const lines = gate ? (gate.size.lines ?? gate.size.code + gate.size.tests) : null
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
  const again = calledAgain(root, cfg, from, spec.commits, records).find((a) => a.kind === kind)
  const range =
    again && git(['merge-base', '--is-ancestor', again.head, tip], { cwd: root, allow: true }) !== null ? `${again.head}..${tip}` : `${from}..${tip}`
  const gate = readJson(path.join(dir, `gate-${tip}.json`))
  const findings = findingsOf(records)
  const lines = [
    `# Review of ${story}: a change to the specs alone (${kind})`,
    '',
    `You are a reviewer the builder did not brief: this file, written by the build loop's script, is all you are told. Work read-only in ${root}; change no file. The change's diff is inlined below; run git and read the specs for what it does not hold: \`git log ${range}\`, \`git show <commit>\`.`,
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
    ...(findings.length ? ['', '## Findings so far, with their answers', '', ...findings.map((f) => findingLine(root, spec.commits, f))] : []),
    '',
  ]
  lines.push(...diffOf(root, cfg, range, lines), '', ...answerFor(kind))
  return writeBrief(cfg, dir, kind, tip, range, lines)
}

export const reviewBrief = (root, cfg, story, kind) => {
  if (!FOCUS[kind]) refuse(`no reviewer ${kind}: one of ${Object.keys(FOCUS).join(', ')}`)
  if (isSpec(story)) return specBrief(root, cfg, story, kind)
  if (kind === 'spec') refuse(`the spec reviewer reads a change to the specs alone, and ${story} is a story's build`)
  const dir = recordsOf(root, cfg, story)
  const said = mapping.briefRecord(readJson(path.join(dir, 'brief.json')))
  if (!said) refuse(`no brief of ${story}: run brief first`)
  const from = base(root, cfg)
  const mine = commits(root, from).filter((c) => c.story === story)
  if (!mine.length) refuse(`no commit of ${story} to review`)
  const tip = head(root)
  const proven = testsCommitOf(cfg, mine, dir, (sha) => patchOf(root, from, sha))
  const testsCommit = proven.sha
  const records = reviewRecords(root, cfg, story)
  const after = records.filter((r) => !sameChange(root, from, r, testsCommit))
  const rerating = reratingOf(after)
  const risk = riskNow(root, cfg, said, mine, rerating)
  // The fixes since a review, read from its head while HEAD still holds it; after a rebase, the whole change. The
  // reviewer of the fixes reads them from where they begin (fixesFrom), or else since the last review; a reviewer the
  // paths call again, since its own last review.
  const sinceHead = (at) =>
    at && at !== tip && git(['merge-base', '--is-ancestor', at, tip], { cwd: root, allow: true }) !== null ? `${at}..${tip}` : null
  const again = calledAgain(root, cfg, from, mine, after).find((a) => a.kind === kind)
  const fixes = kind === 'fix' ? fixesFrom(records, after, risk.level)?.record || after[after.length - 1] : null
  // After a red CI run, the fix reviewer reads the commits since the red head, until it has read them (AC93).
  const redAt = kind === 'fix' ? redHeadIn(dir, mine, tip) : null
  const redFix = redAt && !fixRead(root, from, mine, records, redAt) ? sinceHead(fixBase(root, cfg)) || sinceHead(redAt) : null
  const range =
    kind === 'tests'
      ? `${from}..${testsCommit}`
      : (kind === 'fix' ? redFix || sinceHead(fixes?.head) : again ? sinceHead(again.head) : null) || `${from}..${tip}`
  const only = testsOnly(cfg, mine, said.epic_path)
  const red = only ? null : proven.red
  const gate = readJson(path.join(dir, `gate-${tip}.json`))
  const triggers = risk.triggers || []
  const findings = findingsOf(records)
  const lines = [
    `# Review of ${story}: ${said.story.title} (${kind})`,
    '',
    `You are a reviewer the builder did not brief: this file, written by the build loop's script, is all you are told. Work read-only in ${root}; change no file. The diff of the range you review is inlined below; run git and read the code for what it does not hold: \`git log ${range}\`, \`git show <commit>\`, the files around it.`,
    '',
    `## Your focus`,
    '',
    FOCUS[kind],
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
    ...(said.story.touches ? ['Touches:', ...said.story.touches.map((t) => `- ${t}`), ''] : []),
    ...((said.story.commands || []).length ? [`Commands: ${said.story.commands.map((v) => `\`pinax ${v}\``).join(', ')}`, ''] : []),
    ...((said.story.read || []).length ? ['Read (files worth reading, never a list of what changes):', ...said.story.read.map((r) => `- \`${r.path}\`: ${r.why}`), ''] : []),
    `## The criteria naming it`,
    '',
    ...said.criteria.map((c) => `- **${c.label}** \`${c.tag}\`: ${c.text}`),
    '',
    `## The facts`,
    '',
    `- The commits: ${mine.map((c) => `${c.sha.slice(0, 12)} ${c.subject}`).join('; ')}. The tests commit is ${testsCommit.slice(0, 12)}.`,
    `- Red: ${only ? 'none: the story changes the tests alone, its epic aside, so no test should fail' : said.story.refactor && !proven.tests ? 'none: a refactor with no tests commit' : red?.refactor ? `none: a refactor whose tests passed on the code as it was at ${testsCommit.slice(0, 12)} (${red.passed.length})` : red ? `${red.ok ? 'red' : 'not red'} at ${testsCommit.slice(0, 12)}: failed on an assertion ${red.failed.filter((f) => f.assertion).map((f) => f.test).join(', ') || 'none'}; already passing ${red.passed.length}` : 'not run'}.`,
    `- Gate at HEAD ${tip.slice(0, 12)}: ${gate ? `${gate.ok ? 'passed' : 'failed'}; size ${gate.size.lines ?? gate.size.code + gate.size.tests} lines, code and tests together (${gate.size.deleted} deleted); test paths changed since the red commit: ${gate.tests_changed.join(', ') || 'none'}` : 'not run'}.`,
    ...triggers.map((t) => `- Risk trigger: ${t.trigger} (${t.level}): ${t.paths.join(', ')}`),
    ...(rerating ? [`- Re-rated by the general reviewer: size ${rerating.size}, because "${rerating.size_reason}"; risk ${rerating.risk}, because "${rerating.risk_reason}".`] : []),
    ...(again ? [`- Read again: the ${kind} reviewer read this change at ${again.head.slice(0, 12)}, and a fix since changes ${again.paths.join(', ')}: judge the fixes since, ${range}.`] : []),
    ...(redFix ? [`- CI failed at ${redAt.slice(0, 12)}, the story's pushed head: ${(readJson(path.join(dir, 'ci.json'))?.why || []).join('; ') || 'its record names no run'}. The fix is the commits since, ${range}: judge whether it fixes what failed, without breaking anything else.`] : []),
    ...(kind === 'general' ? [unnamedLine(root, from, tip), gapLine(root, from, tip)] : []),
    ...(said.domains || []).map((d) => `- Domain ${d.name}: ${d.paths.join(', ')}; seams ${d.seams.join(', ') || 'none'}; depended on by ${d.dependents.join(', ') || 'none'}.`),
    ...(findings.length ? ['', '## Findings so far, with their answers', '', ...findings.map((f) => findingLine(root, mine, f))] : []),
    ...(kind === 'general' ? ['', ...timeLines(cfg, gate), '', ...rerateLines(cfg, said, mine, gate, risk)] : []),
    '',
  ]
  lines.push(...diffOf(root, cfg, range, lines), '', ...answerFor(kind))
  return writeBrief(cfg, dir, kind, kind === 'tests' ? testsCommit : tip, range, lines)
}

export { LEVELS, git }
