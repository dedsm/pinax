// gate.mjs: the gate, once per commit, and what a pull request and a landing ask of it. On a clean tree: the formatter
// changes nothing, the fast checks the config names pass (precheck.gate: the commit messages, the lint, the types; when
// one fails, what it found is named and nothing slower runs), the full check passes, each failed check named with what
// it found, read from its own report, and what it spent recorded (its CPU seconds and wall time, with the machine's
// load, and each phase's wall, set against the same phase in the base's last gated build measured alike: in this
// checkout, warm, under a load within the config's bound), each command of the done check exits 0 (the full check run once, and a test command whose every file the
// check's own JUnit reports name counted from it, P35), the size is measured, the story is marked done in its epic, and every test path changed since the red commit is listed, fixtures and the harness named as such. A
// record per commit, which `ready` reads with the review records: `push` sends only a HEAD whose ready record names
// its gate record and a settled review, and `ci` watches what CI makes of it.
import fs from 'node:fs'
import path from 'node:path'
import { declarationTable, fixBase, gapText, glossaryGap, reviewRecords, state } from './brief.mjs'
import {
  allRecords,
  base,
  commits,
  config,
  currentStory,
  dirty,
  fault,
  fetchBase,
  git,
  head,
  isSpec,
  landedAs,
  landing,
  launch,
  loopInfo,
  machine,
  matches,
  measure,
  junitFailures,
  junitNames,
  now,
  patchOf,
  precheck,
  readBrief,
  readJson,
  redHeadIn,
  testsCommitOf,
  testsOnly,
  recordsOf,
  refuse,
  run,
  saidOf,
  sharedDir,
  specChange,
  spentSince,
  top,
  writeJson,
} from './lib.mjs'
import { SPECS, reportRecord, storyId, storyIds, storyIn, trailerGrep } from './mapping.mjs'

export const gate = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  // A change to the specs alone has no brief: no done check, no red, no story to mark done.
  const spec = isSpec(story)
  const said = spec ? { done_commands: [], story: { size: null } } : readBrief(dir)
  if (!said) refuse(`no brief of ${story}: run brief first`)
  const changed = dirty(root)
  if (changed.length) refuse(`the tree is not clean, so nothing is gated: commit or remove ${changed.join(', ')}`)
  const tip = head(root)
  const from = base(root, cfg)
  const mine = commits(root, from).filter((c) => c.story === story)
  const why = []

  const fmt = launch(root, cfg, cfg.commands.fmt)
  const touched = dirty(root)
  if (fmt.status !== 0) why.push(`the formatter exited ${fmt.status}`)
  if (touched.length) why.push(`the formatter changed ${touched.join(', ')}: commit what it wrote, then gate again`)

  // The fast checks first: one that fails is named in seconds, and the full check and the done check wait for its fix.
  const fast = precheck(root, cfg, 'gate')
  if (fast.failures.length) why.push(...saidOf(fast.failures))
  const skip = fast.failures.length > 0
  const since = Date.now()
  // What the full check spent, measured as it runs, so no one times the suite by hand: null when it did not run.
  const start = machine()
  // The full check writes the JUnit reports of the tests it runs into the config's folder (checkReports), where the
  // failures are named from and the done check reads what it ran.
  const reports = path.join(root, cfg.checkReports.dir)
  const checkArgs = [...cfg.commands.check, ...cfg.checkReports.args.map((a) => a.replaceAll('{dir}', cfg.checkReports.dir))]
  const check = skip ? { status: null, stdout: '', stderr: '' } : launch(root, cfg, checkArgs)
  const spent = skip ? null : spentSince(start)
  const suite = skip ? null : { ...spent, ...phasesAgainst(root, cfg, story, from, reports, since, spent.cpus) }
  if (!skip && check.status !== 0) {
    const failed = junitFailures(reports, since)
    why.push(...(failed.length ? saidOf(failed) : [`the full check failed (exit ${check.status})`]))
  }

  const full = `${cfg.launcher} ${cfg.commands.check.join(' ')}`
  const tests = `${cfg.launcher} ${cfg.commands.test.join(' ')} `
  // What the check's own reports of this run name, read once: a done command whose every test file they name was run
  // and passed by the check at this commit, and is counted from it (P35).
  const checked = !skip && check.status === 0 ? junitNames(reports, since) : null
  const done = []
  for (const command of skip ? [] : said.done_commands || []) {
    if (command === full) {
      done.push({ command, exit: check.status, reused: true })
      continue
    }
    const files = checked && command.startsWith(tests) ? testFilesOf(root, command.slice(tests.length).split(' ')) : null
    if (files && files.length && files.every((f) => namedIn(root, checked, f))) {
      done.push({ command, exit: check.status, reused: true, files })
      continue
    }
    const args = command.split(' ').slice(1)
    const ran = launch(root, cfg, args)
    done.push({ command, exit: ran.status })
    if (ran.status !== 0) why.push(`the done check's \`${command}\` exited ${ran.status}`)
  }

  // A story that reshapes the tests alone has no red: the full suite passing here is its proof.
  const only = !spec && testsOnly(cfg, mine, said.epic_path)
  // After a red CI run, the story up to its red head and the fix since the base HEAD left: another lane's commits a
  // rebase put between them are not the story's (AC93).
  const redAt = spec ? null : redHeadIn(dir, mine, tip)
  const size = redAt ? sizeOf(measure(root, cfg, from, said.story.size, { testsOnly: only, to: redAt }), measure(root, cfg, fixBase(root, cfg) || redAt, said.story.size, { testsOnly: only })) : measure(root, cfg, from, said.story.size, { testsOnly: only })
  const testsCommit = testsCommitOf(cfg, mine, dir, (sha) => patchOf(root, from, sha))
  const red = testsCommit && !only ? testsCommit.red : null
  // A refactor (its Refactor field) has no red when its tests commit, if it has one, held tests that passed on the code
  // as it was (red's record says so); a failing one made it red as any story.
  const refactor = !spec && said.story.refactor ? said.story.refactor : null
  const noRed = refactor && (!testsCommit?.tests || red?.refactor)
  if (!spec && !only && !noRed && (!red || !red.ok)) why.push('the tests commit is not proven red')
  const kept = refactor ? keptChanged(root, cfg, from) : { refused: [], grown: [] }
  why.push(...kept.refused)
  // Every test path changed since red, a fixture and the harness among them and named as such (P13): each can weaken
  // a test red proved. A test deleted since red is listed too, marked: the proof red made no longer stands behind it.
  const testPaths = new RegExp(cfg.testPaths)
  const marks = Object.entries(cfg.testsChanged || {}).map(([mark, re]) => [mark, new RegExp(re)])
  const named = (f) => {
    const said = [...marks.filter(([, re]) => re.test(f.path)).map(([mark]) => mark), ...(f.status === 'D' ? ['deleted'] : [])]
    return said.length ? `${f.path} (${said.join(', ')})` : f.path
  }
  const tests_changed = testsCommit
    ? [
        ...new Set(
          mine
            .slice(only ? testsCommit.count : testsCommit.tests ? testsCommit.index + 1 : 0)
            .flatMap((c) => c.files)
            .filter((f) => testPaths.test(f.path))
            .map(named),
        ),
      ].sort()
    : []
  // The glossary gap on the diff (AGENTS.md rule 7, D-010): each changed file in a published part while the change
  // leaves the glossary unchanged, a fact the reviewer weighs, never a refusal.
  const glossary_gap = glossaryGap(declarationTable(), [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))])
  const epicDone = spec ? null : epicStatus(root, cfg, said)
  if (epicDone === false) why.push(`${story} is not marked done in its epic`)
  why.push(...decisionClashes(root, cfg, from))

  // A change to the loop's paths runs the loop's tests in the check (scripts/check.d/loop): a passing check that wrote no
  // loop.xml skipped them, which stands only when no loop path changed.
  if (!skip && check.status === 0) {
    const touched = [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))].filter((p) => matches(cfg.loopPaths || [], p)).sort()
    const loopXml = path.join(reports, 'loop.xml')
    const wrote = fs.existsSync(loopXml) && fs.statSync(loopXml).mtimeMs >= since - 1000
    if (touched.length && !wrote) {
      why.push(`the full check ran none of the loop's tests (it wrote no ${cfg.checkReports.dir}/loop.xml), and the change touches the loop's paths: ${touched.join(', ')}: run them in it`)
    }
  }

  const ok = why.length === 0
  const record = {
    commit: tip,
    story,
    ok,
    why,
    fmt: { exit: fmt.status, changed: touched },
    precheck: fast,
    check: { exit: check.status, skipped: skip, tail: `${check.stdout}\n${check.stderr}`.trim().split('\n').slice(-15) },
    suite,
    done,
    size,
    tests_changed,
    glossary_gap,
    tests_only: only,
    refactor: refactor ? { field: refactor, red: noRed ? false : Boolean(red?.ok), grown: kept.grown } : null,
    red: red ? red.commit : null,
    loop: loopInfo(),
    at: now(),
  }
  writeJson(path.join(dir, `gate-${tip}.json`), record)
  const text = [
    `gate at ${tip.slice(0, 12)}: ${ok ? 'passed' : 'failed'}`,
    ...why.map((w) => `  - ${w}`),
    ...(only ? ['  the story changes the tests alone: no red, its test lines measured as its code'] : []),
    ...(kept.grown.length ? [`  black-box test files a refactor added lines to, removing none: ${kept.grown.join(', ')}: for the reviewer, each a test of the fix the swap makes`] : []),
    ...(noRed ? [`  a refactor with no red: ${testsCommit?.tests ? 'its tests passed on the code as it was' : 'it has no tests commit'}; it keeps every black-box test and golden it did not add`] : []),
    `  size: ${size.lines} lines, code and tests together (${size.deleted} deleted)`,
    `  test paths changed since the red commit: ${tests_changed.join(', ') || 'none'}`,
    `  published files changed, the glossary unchanged: ${gapText(glossary_gap) || 'none'}${glossary_gap.length ? ': a fact for the reviewer, never a refusal; say in the glossary what changes, if a published word does (AGENTS.md rule 7)' : ''}`,
    ...(suite ? [`  the full check: ${suite.wall_seconds} s wall, ${suite.cpu_seconds} CPU s on ${suite.cpus} CPUs, load ${suite.load.start} at its start and ${suite.load.end} at its end`] : []),
    ...(suite ? [`  its phases: ${suite.phases ? suite.phases.map((p) => `${p.name} ${p.seconds} s`).join(', ') : `not recorded: the check wrote no ${cfg.checkReports.dir}/phases.tsv`}`] : []),
    ...(suite?.phases ? measuredText(cfg, suite) : []),
    ...(suite?.grew?.length ? [`  phases grown past ${Math.round(timeCfg(cfg).threshold * 100)}% of ${suite.against}'s: ${suite.grew.map((g) => `${g.name} ${g.seconds} s (was ${g.before} s)`).join(', ')}`] : []),
    ...(skip ? ['  the full check and the done check did not run: fix what the fast checks found first'] : []),
  ].join('\n')
  return { status: ok ? 0 : 1, data: record, text, story, fields: { commit: tip, ok, full_check: !skip, suite } }
}

// What a refactor may not change (the config's refactor.kept: the black-box tests and the goldens), judged on the net
// change from the base, so a file deleted and added back is judged as it ends: each such file the base holds that the
// change deletes, or edits by removing or changing any of its lines; a file it added itself is free. A test file
// (refactor.grows) may gain lines and lose none, a test of the fix the swap makes (index.md, Refactor), and is named for
// the reviewer; a golden stays byte for byte. Its guard is the tests already there, kept as they were.
const keptChanged = (root, cfg, from) => {
  const kept = new RegExp(cfg.refactor?.kept || '^tests/tests/[^/]+\\.rs$')
  const grows = new RegExp(cfg.refactor?.grows || '^tests/tests/[^/]+\\.rs$')
  const diff = (args) => (git(['diff', '--no-renames', '-z', ...args, from, 'HEAD'], { cwd: root }) || '').split('\0').filter(Boolean)
  const deleted = diff(['--diff-filter=D', '--name-only']).filter((p) => kept.test(p))
  const stats = diff(['--diff-filter=M', '--numstat'])
    .map((l) => l.split('\t'))
    .filter(([, , p]) => kept.test(p))
  const edited = stats.filter(([added, removed, p]) => !grows.test(p) || removed !== '0' || added === '-').map(([, , p]) => p)
  const grown = stats.filter(([added, removed, p]) => grows.test(p) && removed === '0' && added !== '-').map(([, , p]) => p)
  const refused = [...deleted.map((p) => [p, 'deleted']), ...edited.map((p) => [p, 'edited'])]
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([p, how]) => `a refactor keeps the black-box tests and goldens it did not add, and ${p} is ${how}: restore it (a test of the fix the swap makes may only add lines to a test file), or build the change as a story of its own`)
  return { refused, grown: grown.sort() }
}

// Each decision record the change adds or changes whose number the base already holds in another file (AC97): two
// lanes that took the same number find it at their gate, the base fetched first, never after a rebase. The config's
// `decisions` is the records' path, its first group the number.
const decisionClashes = (root, cfg, from) => {
  if (!cfg.decisions) return []
  const re = new RegExp(cfg.decisions)
  const numberOf = (p) => Number(p.match(re)[1])
  const ours = [...new Set(commits(root, from).flatMap((c) => c.files).filter((f) => f.status !== 'D' && re.test(f.path)).map((f) => f.path))]
    .filter((p) => fs.existsSync(path.join(root, p)))
    .sort()
  if (!ours.length) return []
  fetchBase(root, cfg)
  const held = (git(['ls-tree', '-r', '--name-only', '-z', cfg.base], { cwd: root, allow: true }) || '').split('\0').filter((p) => re.test(p))
  return ours.flatMap((p) =>
    held
      .filter((q) => q !== p && numberOf(q) === numberOf(p))
      .map((q) => `the decision record ${p} takes D-${String(numberOf(p)).padStart(3, '0')}, which ${cfg.base} already holds in ${q}: take the next free number`),
  )
}

// Two measures of one story as one: its lines, code, tests, deleted and skipped added together.
const sizeOf = (a, b) => {
  const out = { ...a }
  for (const k of ['lines', 'code', 'tests', 'deleted', 'skipped']) out[k] = (a[k] || 0) + (b[k] || 0)
  return out
}

// What a phase must grow by to be named: past `threshold` times its time in the base's last gated build, and by `least`
// seconds at least, so a phase of a second that takes two is no signal; and the load (the one-minute average at a
// phase's start, a CPU's share) by which a phase's may pass the same phase's in the build it is set against before it
// is named measured under load and set against nothing: the average carries the check's own earlier phases, which
// raise both alike, so only a load past the base's is another program's (the config's checkTime).
const timeCfg = (cfg) => ({ threshold: 1.25, least: 5, load: 0.5, ...(cfg.checkTime || {}) })
const round1 = (n) => Math.round(n * 10) / 10
const round2 = (n) => Math.round(n * 100) / 100
const numberOf = (s) => (s === undefined || String(s).trim() === '' || !Number.isFinite(Number(s)) ? null : Number(s))

// The full check's phases as it wrote their times beside its reports in this run (phases.tsv, one a line: a phase or a
// conformance check, its start and its end in seconds, the machine's load at its start, and for clippy and the build
// the dependencies they compiled; scripts/dev and scripts/conformance), each with its wall and its load, in the order
// written; and the dependencies compiled, by phase (null when no phase counted them). Null when it wrote none.
const phasesOf = (dir, since) => {
  const file = path.join(dir, 'phases.tsv')
  let text = ''
  try {
    if (fs.statSync(file).mtimeMs < since) return null
    text = fs.readFileSync(file, 'utf8')
  } catch {
    return null
  }
  const rows = text
    .split('\n')
    .map((l) => l.split('\t'))
    .filter((r) => r.length >= 3 && r[0])
  const phases = rows
    .map(([name, a, b, load]) => ({ name, seconds: round1(Number(b) - Number(a)), load: numberOf(load) === null ? null : round2(Number(load)) }))
    .filter((r) => Number.isFinite(r.seconds))
  const counted = rows.filter((r) => numberOf(r[4]) !== null).map((r) => [r[0], Number(r[4])])
  return phases.length ? { phases, compiled: counted.length ? Object.fromEntries(counted) : null } : null
}

// The suite of a landed build's report set against: the last of its gates' that measured its phases warm in `checkout`.
const comparable = (r, checkout) =>
  [...(Array.isArray(r.suite) ? r.suite : [])].reverse().find((x) => Array.isArray(x?.phases) && x.checkout === checkout && x.warm === true) || null

// The base's last gated build: the latest landed story but this one whose report keeps its full check's phases
// measured warm in this checkout (a build measured cold, or in another checkout under its own load and build cache,
// is no measure of this one, AC100) and whose head the base this change left holds (a build another checkout landed
// after it is not its base's), from the reports the clone keeps (P10) and this worktree's records. Null when none does.
export const lastGated = (root, cfg, story, from) => {
  const files = []
  const kept = path.join(sharedDir(root), 'reports')
  const own = allRecords(root, cfg)
  try {
    files.push(...fs.readdirSync(kept).filter((n) => n.endsWith('.json')).map((n) => path.join(kept, n)))
  } catch {}
  try {
    files.push(...fs.readdirSync(own).map((n) => path.join(own, n, 'report.json')))
  } catch {}
  return (
    files
      .map((f) => reportRecord(readJson(f)))
      .filter((r) => r && r.status === 'landed' && r.story && storyId(r.story) !== storyId(story) && comparable(r, root) && Number.isFinite(Date.parse(r.at)))
      .filter((r) => /^[0-9a-f]{40}$/.test(String(r.head)) && git(['merge-base', '--is-ancestor', r.head, from], { cwd: root, allow: true }) !== null)
      .sort((a, b) => Date.parse(a.at) - Date.parse(b.at))
      .map((r) => ({ story: r.story, at: r.at, phases: comparable(r, root).phases, cpus: comparable(r, root).cpus ?? null }))
      .pop() || null
  )
}

// The phases of this run, where and how they were measured (this checkout; warm when clippy and the build compiled no
// dependency), set against the same phases in the base's last gated build measured alike (AC74, AC100): the build they
// are set against with its phases, those grown past the config's threshold, and those this run began under a load past
// the base's by more than the config's bound, named and never flagged (a base measured under more load only makes
// this run look faster, never grown). A run measured cold is set against nothing.
const phasesAgainst = (root, cfg, story, from, reports, since, cpus) => {
  const read = phasesOf(reports, since)
  if (!read) return { phases: null }
  const { phases, compiled } = read
  const warm = compiled ? Object.values(compiled).every((n) => n === 0) : null
  const own = { phases, checkout: root, warm, compiled }
  const none = { ...own, against: null, before: null, grew: [], loaded: [] }
  if (warm !== true) return none
  const last = lastGated(root, cfg, story, from)
  if (!last) return none
  const { threshold, least, load } = timeCfg(cfg)
  const share = (l, n) => (Number.isFinite(l) && Number.isFinite(n) && n > 0 ? l / n : null)
  const grew = []
  const loaded = []
  for (const p of phases) {
    const was = last.phases.find((x) => x.name === p.name)
    if (!was) continue
    const [now, then] = [share(p.load, cpus), share(was.load, last.cpus ?? cpus)]
    if (now !== null && then !== null && now - then > load) loaded.push({ name: p.name, load: p.load, before_load: was.load })
    else if (p.seconds > was.seconds * threshold && p.seconds - was.seconds >= least) grew.push({ name: p.name, seconds: p.seconds, before: was.seconds })
  }
  return { ...own, against: last.story, before: last.phases, grew, loaded }
}

// How the gate says its phases were measured: cold (and what compiled), with nothing alike to set them against, or
// under a load past the bound.
const measuredText = (cfg, suite) => {
  if (suite.warm === false) {
    const what = Object.entries(suite.compiled || {}).map(([name, n]) => `${name} ${n}`).join(', ')
    return [`  measured cold (dependencies compiled: ${what}): set against none, never flagged as grown`]
  }
  if (suite.warm !== true) return ['  measured with no count of the dependencies compiled: set against none, never flagged as grown']
  if (!suite.against) return ['  set against: none: no landed build in the base measured its phases warm in this checkout']
  if (!suite.loaded?.length) return []
  return [`  measured under a load past ${suite.against}'s by more than ${timeCfg(cfg).load} a CPU, not set against it: ${suite.loaded.map((l) => `${l.name} (load ${l.load}, was ${l.before_load})`).join(', ')}`]
}

// The test files a `scripts/dev test` command's paths hold, as scripts/dev reads them: a loop test file, every loop
// test file of a folder, a black-box or a crate's integration test file (one test in it, past its `::`, is its file);
// null when a path holds anything else (a crate, whose tests no file names), so the command runs as before.
const testFilesOf = (root, paths) => {
  const out = []
  for (const p of paths) {
    const file = p.split('::')[0].replace(/\/$/, '')
    if (/^\.claude\/skills\/pinax\/test(\/|$)/.test(file) && !file.endsWith('.test.mjs')) {
      let names = []
      try {
        names = fs.readdirSync(path.join(root, file)).filter((n) => n.endsWith('.test.mjs'))
      } catch {
        return null
      }
      out.push(...names.sort().map((n) => `${file}/${n}`))
    } else if (/^\.claude\/skills\/pinax\/test\/[^/]+\.test\.mjs$|^tests\/tests\/[^/]+\.rs$|^crates\/[^/]+\/tests\/[^/]+\.rs$/.test(file)) out.push(file)
    else return null
  }
  return [...new Set(out)]
}

// Whether the check's reports name a test file: a node test file by its path, a Rust test file by the binary nextest
// names it (its package, from the Cargo.toml above its tests/ folder, and its file's name).
const namedIn = (root, ran, file) => {
  if (file.endsWith('.mjs')) return ran.files.has(path.resolve(root, file))
  const manifest = path.join(root, path.dirname(path.dirname(file)), 'Cargo.toml')
  let pkg = null
  try {
    pkg = (fs.readFileSync(manifest, 'utf8').match(/^name\s*=\s*"([^"]+)"/m) || [])[1] || null
  } catch {
    return false
  }
  return Boolean(pkg) && ran.suites.has(`${pkg}::${path.basename(file, '.rs')}`)
}

// Whether the epic at HEAD marks the story done: true, false, or null when the epic cannot be read. The story is found
// by its ST id in the epics folder, or by its E id in the stories folder of a tree still in the layout from before
// D-012 (mapping.mjs).
const epicStatus = (root, cfg, said) => {
  for (const dir of [cfg.epics, SPECS.before]) {
    let names = []
    try {
      names = fs.readdirSync(path.join(root, dir)).filter((n) => n.endsWith('.md'))
    } catch {
      continue
    }
    for (const n of names) {
      const text = fs.readFileSync(path.join(root, dir, n), 'utf8')
      for (const spelt of storyIds(said.story.id)) {
        const at = text.search(new RegExp(`^### ${spelt.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}:`, 'm'))
        if (at < 0) continue
        const section = text.slice(at).split(/\n### /)[0]
        const m = section.match(/^- \*\*Status\*\*: (\w+)/m)
        return m ? m[1] === 'done' : null
      }
    }
  }
  return null
}

// What the push asks: the gate's record for HEAD, passed, and a settled review the state accepts. Written as the
// ready record for HEAD, which `push` looks for.
export const ready = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  const gated = readJson(path.join(dir, `gate-${tip}.json`))
  const why = []
  if (!gated) why.push(`no gate record for HEAD ${tip.slice(0, 12)}: run gate`)
  else if (!gated.ok) why.push(`the gate failed at HEAD: ${gated.why.join('; ')}`)
  const s = state(root, cfg, story)
  const records = reviewRecords(root, cfg, story).filter((r) => r.settled !== undefined)
  const latest = records[records.length - 1]
  if (!['push', 'ci', 'report', 'done'].includes(s.step)) why.push(`not ready for review's sake: the next step is ${s.step}: ${s.why}`)
  if (!latest) why.push('no review record')
  // The branch's own loop (PINAX_LOOP=branch) is for the change that first brings a loop to main alone.
  const mainHasLoop = Boolean(git(['ls-tree', '--name-only', cfg.base, '--', `${cfg.home}/loop.mjs`], { cwd: root, allow: true }))
  const byBranch = [gated?.loop?.source, loopInfo().source].includes('branch')
  if (mainHasLoop && byBranch) why.push(`the branch's own loop ran this: ${cfg.base} has a loop, so run without PINAX_LOOP=branch`)
  for (const r of records.filter((x) => !x.settled)) why.push(`the review of ${r.head.slice(0, 12)} is not settled`)
  if (why.length) return { status: 1, data: { story, ready: false, why }, text: `not ready:\n${why.map((w) => `  - ${w}`).join('\n')}`, story }
  const record = { commit: tip, story, gate: `gate-${tip}.json`, review: latest.file, at: now() }
  writeJson(path.join(dir, `ready-${tip}.json`), record)
  return { data: { ...record, ready: true }, text: `ready at ${tip.slice(0, 12)}: push it`, story }
}

// Pinax has no pull requests: a change reaches main by a push, and only a HEAD with its ready record goes, never forced
// (GitHub refuses a forced push to main besides). The record names the head and the base the branch left: once it has
// landed, HEAD is in the base, and the change's commits are told from this base (lib.mjs base).
export const push = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  if (!readJson(path.join(dir, `ready-${tip}.json`))) {
    return { status: 1, text: `not ready: no ready record for HEAD ${tip.slice(0, 12)}: run ready`, story }
  }
  const changed = dirty(root)
  if (changed.length) refuse(`the tree is not clean, so nothing is pushed: ${changed.join(', ')}`)
  const [remote, ...rest] = String(cfg.base).split('/')
  const branch = rest.join('/')
  const from = base(root, cfg)
  const done = run(['git', 'push', '--quiet', remote, `HEAD:refs/heads/${branch}`], {
    cwd: root,
    env: { ...process.env, GIT_TERMINAL_PROMPT: '0' },
    timeout: 300000,
  })
  if (done.status === null) fault(`git push could not run: ${done.error || done.stderr}`)
  if (done.status !== 0) {
    return { status: 1, text: `the push of ${tip.slice(0, 12)} to ${cfg.base} was refused:\n${done.stderr.trim()}`, story }
  }
  // The remote-tracking branch follows the push, so the base is HEAD from here on.
  git(['fetch', '--quiet', remote, `+refs/heads/${branch}:refs/remotes/${remote}/${branch}`], { cwd: root, allow: true })
  const record = { head: tip, base: from, remote, branch, at: now() }
  writeJson(path.join(dir, 'push.json'), record)
  return { data: record, text: `pushed ${tip.slice(0, 12)} to ${cfg.base}`, story, fields: { commit: tip } }
}

// CI on the pushed HEAD, from GitHub's own records through gh: every run made for the commit, followed for the
// config's ci.timeout seconds at most (240: no builder's wait outlives a 5-minute cache, EP16's AC7), and passed only
// when each concluded success. A run still going then is reported as still running, and `next` names ci again. Each
// run's jobs are read and shown, queued, running or done (P12); a job cancelled before any step ran had no runner
// (GitHub's "not acquired by Runner": capacity, never the change), so its run is rerun once (`gh run rerun --failed`)
// and the verdict stays open, never "CI failed". A red run stops the next story until a commit of its own fixes it.
// The head followed is HEAD as `push` sent it, or the change's commit in the base once it landed, pushed by the loop
// or by hand (lib.mjs landing). What CI spent is recorded too (AC72): each run's wall, from its start to its last job's
// end, each job's start, end and wall, and whether its compile cache was cold, by its own cache alone (AC99, the
// config's ci.cache): a check job's when its toolchain changed or the lockfile changed a package it held, a package
// job's when its Nix inputs changed, since the base the change left; a run is cold when any of its jobs was.
export const ci = async () => {
  const root = top()
  const cfg = config()
  if (!cfg.ci) refuse('the config names no CI')
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const at = head(root)
  const pushed = readJson(path.join(dir, 'push.json'))
  const tip = (() => {
    if (pushed?.head === at) return at
    const from = base(root, cfg)
    const here = isSpec(story) ? specChange(root, cfg)?.id === story : commits(root, from).some((c) => c.story === story)
    // The change is still on the branch: in the base only if pushed by hand, as it is or as the same patches.
    if (here) {
      fetchBase(root, cfg)
      return landedAs(root, cfg, at)
    }
    // None of it left since the base: the story landed, its CI followed at the head that landed.
    return landing(root, cfg, story)?.head || null
  })()
  if (!tip) refuse(`HEAD ${at.slice(0, 12)} is not pushed: run push`)
  const before = readJson(path.join(dir, 'ci.json'))
  // The runs rerun for want of a runner, each with the attempt it was at: a later attempt shows the rerun.
  const reran = before?.head === tip ? (before.reran || []).map((x) => (typeof x === 'object' ? x : { id: x, attempt: null })) : []
  const started = Date.now()
  const bound = cfg.ci.timeout || 240
  const deadline = started + bound * 1000
  const poll = cfg.ci.poll || 15
  // The most one gh call may take: the waits leave room for the last look and the jobs, so the step returns within
  // its bound, gh included.
  const call = 30
  const gh = (args, timeout) => {
    const done = run(['gh', ...args], { cwd: root, timeout })
    if (done.status === null || done.status === 126 || done.status === 127) fault(`gh ${args[0]} ${args[1]} could not run: ${(done.error || done.stderr).trim()}`)
    return done
  }
  const list = (commit = tip) => {
    const done = gh(['run', 'list', '--commit', commit, '--json', 'databaseId,name,status,conclusion,url,attempt,createdAt,startedAt,updatedAt', '--limit', '50'], call * 1000)
    if (done.status !== 0) fault(`gh run list failed: ${done.stderr.trim()}`)
    return JSON.parse(done.stdout || '[]')
  }
  // A run's jobs, each with its steps; null when gh cannot give them (the run is then judged by its own conclusion).
  const jobsOf = (id) => {
    const done = gh(['run', 'view', String(id), '--json', 'jobs'], call * 1000)
    if (done.status !== 0) return null
    try {
      return JSON.parse(done.stdout || '{}').jobs || []
    } catch {
      return null
    }
  }
  // Waits a poll's length, never so long that the looks after it could pass the bound: whether there is time to look
  // again.
  const wait = (until) => {
    const left = (Math.min(until, deadline - 2 * call * 1000) - Date.now()) / 1000
    if (left <= 0) return false
    run(['sleep', String(Math.min(poll, left))])
    return true
  }
  const appear = started + (cfg.ci.appear || 180) * 1000
  let runs = list()
  while (runs.length < (cfg.ci.runs || 1) && Date.now() < appear && wait(appear)) runs = list()
  if (!runs.length) fault(`no CI run appeared for ${tip.slice(0, 12)} within ${Math.round((Date.now() - started) / 1000)} s`)
  while (runs.some((r) => r.status !== 'completed') && wait(deadline)) runs = list()
  for (const r of runs) {
    const jobs = jobsOf(r.databaseId)
    r.jobs = (jobs || []).map((j) => {
      const [started, ended] = [stamp(j.startedAt), j.status === 'completed' ? stamp(j.completedAt) : null]
      return { name: j.name, status: j.status, conclusion: j.conclusion || null, state: jobState(j), started, ended, wall_seconds: secondsBetween(started, ended) }
    })
    const ends = r.jobs.map((j) => j.ended).filter(Boolean).sort()
    r.wall_seconds = r.status === 'completed' ? secondsBetween(stamp(r.startedAt) || stamp(r.createdAt), ends.pop() || stamp(r.updatedAt)) : null
    // A run that ended badly only because a job never got a runner: no verdict on the change.
    const bad = (jobs || []).filter((j) => j.status === 'completed' && !['success', 'skipped', 'neutral'].includes(j.conclusion))
    r.starved = r.status === 'completed' && r.conclusion !== 'success' && bad.length > 0 && bad.every(noRunner)
  }
  const running = runs.filter((r) => r.status !== 'completed')
  const starved = runs.filter((r) => r.starved)
  const failed = runs.filter((r) => r.status === 'completed' && r.conclusion !== 'success' && !r.starved)
  // Each starved run rerun once, its failed jobs alone; a run that starves again on a later attempt waits for a
  // person, and one whose rerun has not shown yet (its attempt unchanged) is only waited for.
  const again = []
  const pending = []
  for (const r of starved) {
    const prior = reran.find((x) => x.id === r.databaseId)
    if (prior) {
      if (Number.isFinite(r.attempt) && Number.isFinite(prior.attempt) && r.attempt > prior.attempt) again.push(r)
      else pending.push(r)
      continue
    }
    const done = gh(['run', 'rerun', String(r.databaseId), '--failed'], call * 1000)
    if (done.status === 0) reran.push({ id: r.databaseId, attempt: Number.isFinite(r.attempt) ? r.attempt : null })
    else again.push(r)
  }
  const why = failed.map((r) => `${r.name} ${r.conclusion} (${r.url})`)
  const noRunners = starved.flatMap((r) => r.jobs.filter((j) => j.state === NO_RUNNER).map((j) => `${r.name} / ${j.name}`))
  // A red run stacked on another story's pushed head whose same jobs failed there is that run's, not this one's
  // (AC94): the verdict waits for the base's CI to pass again at a commit that holds this head, and the record follows
  // this head all the while.
  const left = failed.length ? (pushed?.head === tip ? pushed.base : leftOf(root, story, tip)) : null
  const inherited = left ? inheritedRed(root, story, left, failed, list, jobsOf) : null
  let passedAt = null
  if (inherited) {
    fetchBase(root, cfg)
    const top = git(['rev-parse', '--verify', '-q', `${cfg.base}^{commit}`], { cwd: root, allow: true })
    const holds = top && top !== tip && run(['git', 'merge-base', '--is-ancestor', tip, top], { cwd: root }).status === 0
    const there = holds ? list(top) : []
    if (there.length && there.every((r) => r.status === 'completed' && r.conclusion === 'success')) passedAt = top
  }
  // A red run is a verdict as soon as it ends, whatever else still runs; a run still going, or one rerun for want of a
  // runner, leaves the verdict open.
  const ok = failed.length ? (inherited ? (passedAt ? true : null) : false) : running.length || starved.length ? null : true
  const open = ok !== null
    ? null
    : inherited
      ? `failed as at ${inherited.head.slice(0, 12)}, ${inherited.by}'s pushed head (${inherited.jobs.join(', ')} failed there too): ${inherited.by}'s run to answer, not this one's; waiting for the base's CI to pass again at a commit that holds ${tip.slice(0, 12)}: run ci again`
      : starved.length
      ? again.length
        ? `${noRunners.join(', ')} had no runner again after a rerun: wait, or rerun it by hand (gh run rerun ${again.map((r) => r.databaseId).join(' ')} --failed), then run ci again`
        : pending.length
          ? `${noRunners.join(', ')} had no runner; its run was rerun once, its new attempt not shown yet: run ci again`
          : `${noRunners.join(', ')} had no runner, so its run was rerun once: run ci again`
      : `still running after ${Math.round((Date.now() - started) / 1000)} s: run ci again`
  const cache = coldOf(root, cfg, story, tip, pushed?.head === tip ? pushed.base : null, runs.flatMap((r) => r.jobs.map((j) => j.name)))
  for (const j of runs.flatMap((r) => r.jobs)) Object.assign(j, cache.jobs.get(j.name))
  delete cache.jobs
  // Each head of the story CI ran red on is kept past the fix that follows it (AC93): the report names them.
  const red = [...new Set([...(before?.red || []), ...(before && before.head !== tip && before.ok === false ? [before.head] : [])])]
  const record = {
    head: tip,
    ok,
    running: running.length > 0 || starved.length > 0,
    open,
    starved: noRunners,
    reran,
    why,
    red,
    ...(inherited ? { inherited, passed_at: passedAt } : {}),
    cache,
    runs,
    at: now(),
  }
  writeJson(path.join(dir, 'ci.json'), record)
  const verdict =
    ok === true ? `passed${passedAt ? ` at ${passedAt.slice(0, 12)}, the base's head, past ${inherited.by}'s red at ${inherited.head.slice(0, 12)}` : ''}` : ok === false ? 'failed' : open
  const text = [
    `CI at ${tip.slice(0, 12)}: ${verdict}`,
    ...runs.flatMap((r) => [
      `  ${r.name}: ${r.conclusion || r.status} ${r.url}${r.wall_seconds !== null ? `, ${r.wall_seconds} s` : ''}${runCacheText(r)}`,
      ...r.jobs.map((j) => `    ${j.name}: ${j.state}${j.wall_seconds !== null ? `, ${j.wall_seconds} s` : ''}${j.cold === null ? '' : j.cold ? `, cache cold (${j.cache_changed.join(', ')})` : ', cache warm'}`),
    ]),
  ].join('\n')
  return { status: ok === false ? 1 : 0, data: record, text, story, fields: { commit: tip, ok, running: record.running } }
}

// A time GitHub gives, or null: an unset one (a job not ended reads 0001-01-01) is none.
const stamp = (s) => {
  const t = Date.parse(s || '')
  return Number.isFinite(t) && t > Date.parse('2000-01-01T00:00:00Z') ? new Date(t).toISOString() : null
}
const secondsBetween = (a, b) => (a && b ? Math.max(0, Math.round((Date.parse(b) - Date.parse(a)) / 100) / 10) : null)

// The base a change left, `tip` holding it: the parent of the story's first commit `tip` holds. Null when none is.
const leftOf = (root, story, tip) => {
  const shas = (git(['log', '--format=%H', '-E', `--grep=${trailerGrep(story)}`, tip], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
  return shas.length ? git(['rev-parse', '--verify', '-q', `${shas[shas.length - 1]}^`], { cwd: root, allow: true }) : null
}

// Whether the failed runs at `tip` failed as the head it was stacked on did (AC94): `left`, another story's commit (its
// Story: trailer names another), whose own runs failed every job that failed here. The jobs, the head and its story;
// null when any job failed here alone, or when the head is this story's own or no story's.
const GREEN = new Set(['success', 'skipped', 'neutral'])
const failingJobs = (r, jobs) => {
  const bad = (jobs || []).filter((j) => j.status === 'completed' && !GREEN.has(j.conclusion)).map((j) => j.name)
  return bad.length ? bad : [r.name]
}
const inheritedRed = (root, story, left, failed, list, jobsOf) => {
  const by = storyIn(git(['log', '-1', '--format=%B', left], { cwd: root, allow: true }) || '')
  if (!by || storyId(by) === storyId(story)) return null
  const ours = [...new Set(failed.flatMap((r) => failingJobs(r, r.jobs)))]
  const theirs = new Set(
    list(left)
      .filter((r) => r.status === 'completed' && r.conclusion !== 'success')
      .flatMap((r) => failingJobs(r, jobsOf(r.databaseId))),
  )
  return ours.length && ours.every((n) => theirs.has(n)) ? { head: left, by: storyId(by), jobs: ours } : null
}

// A run's cache as the ci step shows it: warm, cold in the jobs named, or nothing when no job's is known.
const runCacheText = (r) => {
  const known = r.jobs.filter((j) => j.cold !== null)
  if (!known.length) return ''
  const cold = known.filter((j) => j.cold)
  return cold.length ? `, cache cold in ${cold.map((j) => j.name).join(', ')}` : ', cache warm'
}

// Whether each job's compile cache was cold for `tip`, by its own cache alone (AC99), since the base the change left:
// the push's, else the parent of the story's first commit `tip` holds. The config's ci.cache names, per job, the paths
// its cache's key reads, the pins it reads from a file of several (the lines a pattern matches: tools.env's RUST, never
// its node or bash), and the lockfile whose held packages it keeps: a path changed, a pin changed, or a package the
// lockfile held changed (an added package or crate is compiled beside the cache restored, which stays warm). A job no rule names has
// no compile cache, and is warm. Each job's `cold` and `cache_changed` (null and none when the base is not known), and
// the run's: cold when any job was, with every change.
const coldOf = (root, cfg, story, tip, from, names) => {
  const left = from || leftOf(root, story, tip)
  if (!left) return { cold: null, changed: [], jobs: new Map(names.map((n) => [n, { cold: null, cache_changed: [] }])) }
  const paths = (git(['diff', '--no-renames', '--name-only', '-z', left, tip], { cwd: root, allow: true }) || '').split('\0').filter(Boolean)
  const updates = new Map()
  const updatedIn = (file) => {
    if (!updates.has(file)) updates.set(file, paths.includes(file) ? lockUpdates(root, left, tip, file) : [])
    return updates.get(file)
  }
  const jobs = new Map(
    names.map((name) => {
      const rule = (cfg.ci.cache || []).find((r) => new RegExp(r.jobs).test(name))
      const pins = Object.entries(rule?.pins || {}).flatMap(([file, re]) => {
        const keys = paths.includes(file) ? pinsChanged(root, left, tip, file, new RegExp(re, 'm')) : []
        return keys.length ? [`${file}: ${keys.join(', ')}`] : []
      })
      const changed = rule ? [...paths.filter((p) => matches(rule.paths || [], p)), ...pins, ...(rule.lockfile ? updatedIn(rule.lockfile).map((u) => `${rule.lockfile}: ${u}`) : [])].sort() : []
      return [name, { cold: changed.length > 0, cache_changed: changed }]
    }),
  )
  const all = [...jobs.values()]
  return { cold: all.some((j) => j.cold), changed: [...new Set(all.flatMap((j) => j.cache_changed))].sort(), jobs }
}

// The pins of `file` the pattern `re` matches whose lines changed from `left` to `tip`, each named by its key (the text
// before its `=`), sorted.
const pinsChanged = (root, left, tip, file, re) => {
  const at = (rev) =>
    new Set(
      String(git(['show', `${rev}:${file}`], { cwd: root, allow: true }) || '')
        .split('\n')
        .filter((l) => re.test(l)),
    )
  const [before, after] = [at(left), at(tip)]
  const moved = [...before].filter((l) => !after.has(l)).concat([...after].filter((l) => !before.has(l)))
  return [...new Set(moved.map((l) => l.split('=')[0]))].sort()
}

// The packages from a registry or git a Cargo.lock holds, their versions by name; the workspace's own crates, which no
// cache holds, left out. Cargo.lock's [[package]] tables are flat `key = "value"` lines: read by line, no TOML parser
// added to the loop for three keys.
const lockPackages = (text) => {
  const out = new Map()
  for (const table of String(text || '').split(/^\[\[package\]\]$/m).slice(1)) {
    const field = (key) => (table.match(new RegExp(`^${key} = "([^"]*)"$`, 'm')) || [])[1]
    const [name, version] = [field('name'), field('version')]
    if (name && version && field('source')) out.set(name, [...(out.get(name) || []), version])
  }
  return out
}
// The packages the lockfile `file` held at `left` whose version it changed by `tip`: each name both hold with a version
// gone, as `name old → new`. A package added, or one removed, changes none the cache held.
const lockUpdates = (root, left, tip, file) => {
  const at = (rev) => lockPackages(git(['show', `${rev}:${file}`], { cwd: root, allow: true }))
  const [before, after] = [at(left), at(tip)]
  return [...before]
    .filter(([name, versions]) => after.has(name) && versions.some((v) => !after.get(name).includes(v)))
    .map(([name, versions]) => `${name} ${versions.filter((v) => !after.get(name).includes(v)).join(', ')} → ${after.get(name).filter((v) => !versions.includes(v)).join(', ')}`)
    .sort()
}

// A job's state as the ci step shows it: queued (waiting for a runner), running, done with its conclusion, or not run
// for want of a runner (cancelled before any step started).
const NO_RUNNER = 'not run: no runner'
const noRunner = (j) => j.status === 'completed' && j.conclusion === 'cancelled' && (j.steps || []).every((s) => !['in_progress', 'completed'].includes(s.status))
const jobState = (j) =>
  noRunner(j) ? NO_RUNNER : j.status === 'completed' ? `done ${j.conclusion || ''}`.trim() : j.status === 'in_progress' ? 'running' : 'queued'

export { git }
