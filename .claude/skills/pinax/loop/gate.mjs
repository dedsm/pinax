// gate.mjs: the gate, once per commit, and what a pull request and a landing ask of it. It asks first where the base is:
// a HEAD still to be sent that does not hold its tip is refused before anything runs, and so is a change whose decision
// record takes a number the base holds. Then, on a clean tree: the formatter
// changes nothing; the quick check passes (scripts/dev check --no-browser: clippy, the conformance checks and every test of
// the workspace that opens no browser), each failed check named with what it found, read from its own report, and what it
// spent recorded (its wall, and each phase's wall and own CPU, set against the same phase in the base's last gated build
// measured alike); the tests the story adds or changes pass, with those that failed at the last gate and in CI; the size
// is measured, the story is marked done in its epic (as the epic reader gives it at HEAD), and every test path changed
// since the red commit is listed, fixtures and the harness named as such. The whole suites, those of the done check too,
// are CI's, on the head that lands (D-069). A record per tree, which every later step reads: `push` sends only a HEAD whose
// gate passed, squashed into one commit and opened as a draft, `ci` watches what CI makes of it, and `land` merges it.
import fs from 'node:fs'
import path from 'node:path'
import { powerStateOf, sameConditions } from './records.mjs'
import { CI_FIRST, behind, dueBriefs, failedJobs, findingsOf, fixBase, gapText, glossaryGap, jobText, notedOf, reviewRecords, state, testsFindings } from './brief.mjs'
import {
  allRecords,
  blobAt,
  base,
  changeOf,
  commitPatch,
  commits,
  config,
  correctedWhy,
  declarationTable,
  fixNow,
  keepCommits,
  recordAt,
  recordFile,
  treeOf,
  currentStory,
  gatesOf,
  dirty,
  fault,
  fetchBase,
  git,
  head,
  isSpec,
  matches,
  landedAs,
  landing,
  launch,
  loopInfo,
  measure,
  junitFailures,
  junitCases,
  now,
  rebasedFrom,
  readBrief,
  readJson,
  redHeadIn,
  testsCommitOf,
  testsOnly,
  unsquash,
  recordsOf,
  refuse,
  run,
  saidOf,
  sameChange,
  sharedDir,
  specChange,
  storyCommits,
  oldShape,
  storyOf,
  unprovenFixes,
  unprovenOf,
  unprovenWhy,
  top,
  writeJson,
} from './lib.mjs'
import { keepFailures } from './now-and-then.mjs'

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
  const mine = changeOf(root, cfg, from, story)
  const why = []
  const before = gatesOf(dir)
  const asked = fetchBase(root, cfg)
  const moved = behind(root, cfg, dir, tip)
  // Asked before anything long runs: a number the base has taken is another commit, on which all of it would run again.
  const clashes = decisionClashes(root, cfg, from)
  if (moved) {
    // No record: this tree was never judged. The event says why, so the report counts it as no gate.
    const text = `gate at ${tip.slice(0, 12)}: not run: ${[`${moved.why} (${moved.run})`, ...clashes].join('\n  - ')}`
    return { status: 1, data: { commit: tip, story, ok: false, moved: true, why: [moved.why, ...clashes] }, text, story, fields: { commit: tip, ok: false, moved: true } }
  }
  if (clashes.length) {
    // The tests that failed before it are still owed to the next gate.
    const record = { commit: tip, tree: treeOf(root, tip), story, ok: false, why: clashes, failed: before.at(-1)?.failed || [], loop: loopInfo(), at: now() }
    writeJson(recordFile(dir, 'gate', root, tip), record)
    return { status: 1, data: record, text: [`gate at ${tip.slice(0, 12)}: failed, nothing run`, ...clashes.map((w) => `  - ${w}`)].join('\n'), story, fields: { commit: tip, tree: record.tree, ok: false } }
  }

  const fmt = launch(root, cfg, cfg.commands.fmt)
  const touched = dirty(root)
  if (fmt.status !== 0) why.push(`the formatter exited ${fmt.status}`)
  if (touched.length) why.push(`the formatter changed ${touched.join(', ')}: commit what it wrote, then gate again`)

  const since = Date.now()
  // The check writes the JUnit reports of the tests it runs into the config's folder (checkReports), where the failures
  // are named from.
  const reports = path.join(root, cfg.checkReports.dir)
  const check = launch(root, cfg, [...cfg.commands.check, ...cfg.commands.quick, ...cfg.checkReports.args.map((a) => a.replaceAll('{dir}', cfg.checkReports.dir))])
  // What the check took, measured as it runs, so no one times it by hand: its wall, and each phase's wall and own CPU as
  // the check wrote them. The machine's CPU and load are no measure of the change (ST80).
  const machine = machineOf(reports, since)
  const suite = { wall_seconds: Math.round(Date.now() - since) / 1000, ...phasesAgainst(root, cfg, story, from, reports, since, machine) }
  Object.assign(suite, speedOf(reports, since, suite.phases, machine))
  const checks = checksOf(root)
  if (check.status !== 0) {
    const failed = junitFailures(reports, since, { checks })
    const part = partFailed(check, failed)
    why.push(...saidOf(failed), ...(part ? [part] : failed.length ? [] : [`the check failed (exit ${check.status})`]))
  }
  // Tests run by path, their report beside the check's, each that failed named from it.
  const runTests = (paths, said) => {
    const at = path.join(root, path.dirname(cfg.checkReports.dir), 'tests')
    fs.rmSync(at, { recursive: true, force: true })
    const file = path.relative(root, path.join(at, 'tests.xml'))
    const ran = launch(root, cfg, [...cfg.commands.test, ...cfg.red.junit.map((a) => a.replaceAll('{file}', file)), ...paths])
    if (ran.status !== 0) {
      const failed = junitFailures(at, 0, { checks })
      why.push(...saidOf(failed), ...(failed.length ? [] : [`${said} exited ${ran.status}`]))
    }
    return { status: ran.status, failed: failedTests(root, at), ran: failedTests(root, at, 0, { all: true }), cases: casesOf(root, at) }
  }
  // The tests of the story's own, those the last gate saw fail and those CI's last run of it did.
  const owed = [...new Set([...(before.at(-1)?.failed || []), ...(readJson(path.join(dir, 'ci.json'))?.failed || [])])]
  const { tests, whole, others } = doneTests(root, cfg, said.done_commands || [])
  const absent = tests.filter((p) => !fs.existsSync(path.join(root, p.split('::')[0])))
  if (absent.length) why.push(`the done check names ${absent.join(', ')}, which HEAD does not hold`)
  const paths = partOf(root, cfg, mine, [...tests, ...owed])
  const part = paths.length ? runTests(paths, 'the tests of the story') : null
  for (const c of others) {
    const ran = launch(root, cfg, c.split(/\s+/).slice(1))
    if (ran.status !== 0) why.push(`the done check's \`${c}\` exited ${ran.status}: ${`${ran.stdout}\n${ran.stderr}`.trim().split('\n').at(-1)}`)
  }
  // A file of the done check of which no test ran (a module no binary holds) proves nothing.
  const ran = new Set((part?.ran || []).map((p) => p.split('::')[0]))
  const silent = part?.status === 0 ? tests.filter((p) => !absent.includes(p) && !ran.has(p.split('::')[0]) && !ran.has(crateIn(p))) : []
  if (silent.length) why.push(`the done check names ${silent.join(', ')}, of which no test ran`)
  // What failed is run by the next gate; one that ended early names what it saw beside what failed before it.
  const failed = [
    ...new Set([
      ...(check.status !== 0 ? failedTests(root, reports, since) : []),
      ...(part ? (part.status !== 0 && !part.failed.length ? owed : part.failed) : []),
    ]),
  ].sort()

  // What failed on this very tree before and passed now fails now and then; what failed now may turn out to.
  for (const [run, cases] of [['check', casesOf(root, reports, since)], ['tests', part?.cases || []]]) {
    const passed = (x) => cases.some((c) => !c.failed && c.path === x.path && c.name === x.name)
    keepFailures(root, dir, { tree: treeOf(root, tip), where: 'a gate', run: `${run} ${since}`, failed: cases.filter((c) => c.failed), passed })
  }

  // A story that reshapes the tests alone has no red: its suites passing is its proof.
  const only = !spec && testsOnly(cfg, mine, said.epic_path)
  // After a red CI run, the story up to its red head and the fix since the base HEAD left: another lane's commits a
  // rebase put between them are not the story's (AC93).
  const redAt = spec ? null : redHeadIn(dir, mine, tip, root)
  const size = redAt ? sizeOf(measure(root, cfg, from, said.story.size, { testsOnly: only, to: redAt }), measure(root, cfg, fixBase(root, cfg, redAt) || redAt, said.story.size, { testsOnly: only })) : measure(root, cfg, from, said.story.size, { testsOnly: only })
  const testsCommit = testsCommitOf(cfg, mine, dir, (r, sha) => sameChange(root, from, r, sha))
  const red = testsCommit && !only ? testsCommit.red : null
  // A refactor (its Refactor field) has no red when its tests commit, if it has one, held tests that passed on the code
  // as it was (red's record says so); a failing one made it red as any story.
  const refactor = !spec && said.story.refactor ? said.story.refactor : null
  const noRed = refactor && (!testsCommit?.tests || red?.refactor)
  if (!spec && !only && !noRed && (!red || !red.ok)) why.push('the tests commit is not proven red')
  const unproven = spec || only || noRed ? null : unprovenOf(mine, testsCommit)
  const owedRed = unproven ? [unprovenWhy(unproven, testsCommit)] : []
  const corrected = unproven || spec || only || noRed ? [] : unprovenFixes(root, cfg, dir, mine, testsCommit, testsFindings(reviewRecords(root, cfg, story)))
  if (corrected.length) owedRed.push(correctedWhy(corrected))
  why.push(...owedRed)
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
  // Each dependency the change adds (D-028): a fact the general reviewer judges, never a refusal.
  const dependencies_added = dependenciesAdded(root, cfg, from, tip)
  const notDone = spec ? null : epicStatus(root, cfg, said)
  if (notDone) why.push(notDone)
  // A change to the specs alone leaves every epic as readable as its base had it (AC124f).
  const epics = spec ? epicProblems(root, cfg, from) : null
  if (epics) why.push(...epics.refused)

  const ok = why.length === 0
  const record = {
    commit: tip,
    tree: treeOf(root, tip),
    story,
    ok,
    why,
    // What of it is a test red has not proved, which red mends with no commit.
    ...(owedRed.length ? { owed_red: owedRed } : {}),
    // The tests run by name; those that failed, which the next gate runs; and the done check's commands left to CI.
    tests: paths,
    failed,
    left: whole,
    fmt: { exit: fmt.status, changed: touched },
    check: { exit: check.status, tail: `${check.stdout}\n${check.stderr}`.trim().split('\n').slice(-15) },
    suite,
    size,
    tests_changed,
    glossary_gap,
    dependencies_added,
    ...(epics ? { epic_problems: { added: epics.added, standing: epics.standing } } : {}),
    tests_only: only,
    refactor: refactor ? { field: refactor, red: noRed ? false : Boolean(red?.ok), grown: kept.grown } : null,
    red: red ? red.commit : null,
    loop: loopInfo(),
    at: now(),
  }
  writeJson(recordFile(dir, 'gate', root, tip), record)
  // A passing gate writes the briefs of the reviewers then due, which `send` starts.
  const briefed = ok ? dueBriefs(root, cfg, story) : []
  const text = [
    `gate at ${tip.slice(0, 12)}: ${ok ? 'passed' : 'failed'}`,
    ...(asked ? [] : [`  ${cfg.base} was not asked where it is (its remote gave no answer): the push asks it again`]),
    ...why.map((w) => `  - ${w}`),
    ...(only ? ['  the story changes the tests alone: no red, its test lines measured as its code'] : []),
    ...(kept.grown.length ? [`  black-box test files a refactor added lines to, removing none: ${kept.grown.join(', ')}: for the reviewer, each a test of the fix the swap makes`] : []),
    ...(noRed ? [`  a refactor with no red: ${testsCommit?.tests ? 'its tests passed on the code as it was' : 'it has no tests commit'}; it keeps every black-box test and golden it did not add`] : []),
    `  size: ${size.lines} lines, code and tests together (${size.deleted} deleted)`,
    `  test paths changed since the red commit: ${tests_changed.join(', ') || 'none'}`,
    `  published files changed, the glossary unchanged: ${gapText(glossary_gap) || 'none'}${glossary_gap.length ? ': a fact for the reviewer, never a refusal; say in the glossary what changes, if a published word does (AGENTS.md rule 7)' : ''}`,
    `  dependencies added: ${dependencies_added.join(', ') || 'none'}${dependencies_added.length ? ': a fact for the general reviewer, who judges whether one the workspace already has does the job (AGENTS.md rule 10)' : ''}`,
    ...(epics?.standing.length ? [`  problems the epics already had with the base, which refuse nothing here: ${epics.standing.join('; ')}`] : []),
    `  run by name: ${paths.join(', ') || 'no test, the story changing none'}`,
    `  the whole suites are CI's, on the head that lands${whole.length ? `: ${whole.map((c) => `\`${c}\``).join(', ')}` : ''}`,
    `  the check, no browser opened: ${suite.wall_seconds} s wall`,
    `  its phases: ${suite.phases ? suite.phases.map((p) => `${p.name} ${p.seconds} s wall${p.cpu === null ? '' : `, ${p.cpu} CPU s`}`).join('; ') : `not recorded: the check wrote no ${cfg.checkReports.dir}/phases.tsv`}`,
    ...(suite.phases ? measuredText(suite) : []),
    ...speedText(suite),
    ...(suite.grew?.length ? [`  phases grown past ${Math.round(timeCfg(cfg).threshold * 100)}% of ${suite.against}'s own CPU: ${suite.grew.map((g) => `${g.name} ${g.cpu} CPU s (was ${g.before} CPU s)`).join(', ')}`] : []),
    ...(briefed.length ? ['', `${briefed.length > 1 ? 'reviewers' : 'reviewer'} due, ${briefed.length > 1 ? 'their briefs' : 'its brief'} written, which send starts:`, ...briefed] : []),
  ].join('\n')
  return { status: ok ? 0 : 1, data: record, text, story, fields: { commit: tip, tree: record.tree, ok, suite } }
}

// The conformance checks' names, as scripts/check.d holds them.
const checksOf = (root) => {
  try {
    return fs.readdirSync(path.join(root, path.dirname(LOOP_CHECK)))
  } catch {
    return []
  }
}
// The part of a failed check that no JUnit report names, from what the check printed: the phase scripts/dev names as it
// fails, or the conformance check whose turn (its `== <check>` header, scripts/conformance) was the last, with the line
// it gave. Null when the reports name the tests of the part that failed, or nothing is known.
const partFailed = (check, failed) => {
  const all = `${check.stdout}\n${check.stderr}`
  const phase = /^scripts\/dev check: (.+) failed \(exit \d+\)$/m.exec(all)
  if (phase) return failed.length ? null : [`the check's ${phase[1]} failed`, /^(?:error|Diff in).*$/m.exec(all)?.[0]].filter(Boolean).join(': ')
  const turns = [...String(check.stdout).matchAll(/^== (scripts\/check\.d\/[\w-]+)$/gm)]
  const last = turns.at(-1)
  if (!last) return null
  const name = path.basename(last[1])
  if (failed.some((f) => f.check === name)) return null
  const lines = `${check.stdout.slice(last.index + last[0].length)}\n${check.stderr}`.split('\n').map((l) => l.trim()).filter(Boolean)
  const own = lines.filter((l) => new RegExp(`^(?:check\\.d/)?${name}: `).test(l))
  return `${last[1]} failed: ${(own.length ? own : lines.slice(-3)).slice(0, 12).join(' | ') || `exit ${check.status}`}`
}

// The folder of the workspace's package of a name, the folder being named for it.
const crateOf = (root, name) => [`crates/${name}`, `tools/${name}`, name].find((p) => name && fs.existsSync(path.join(root, p, 'Cargo.toml'))) || null
// A test of a JUnit report as scripts/dev test takes it: a loop test's file, a black-box test in its file, a crate's test
// file, or the crate; null when the checkout holds none of it.
const testPath = (root, c) => {
  const there = (p) => fs.existsSync(path.join(root, p))
  const at = () => {
    if (c.file) return path.relative(root, path.resolve(root, c.file))
    const [pkg, target] = c.classname.split('::')
    const crate = crateOf(root, pkg)
    if (crate && crate !== 'tests') return target && there(`${crate}/tests/${target}.rs`) ? `${crate}/tests/${target}.rs` : crate
    const [file, ...rest] = c.name.replace(/^r#/, '').split('::')
    return rest.length ? `tests/tests/${file}.rs::${rest.join('::')}` : target ? `tests/tests/${target}.rs::${file}` : null
  }
  const p = at()
  return p && there(p.split('::')[0]) ? p : null
}
// The tests a run's reports hold, those that failed unless `all`, each by its path.
const failedTests = (root, dir, since = 0, { all = false } = {}) => [...new Set(casesOf(root, dir, since).filter((c) => all || c.failed).map((c) => c.path))].sort()
// Each test a run's reports hold: its path, its own name, and whether it failed.
const casesOf = (root, dir, since = 0) => {
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => n.endsWith('.xml') && fs.statSync(path.join(dir, n)).mtimeMs + 1000 >= since)
  } catch {
    return []
  }
  return names.flatMap((n) => junitCases(path.join(dir, n))).map((c) => ({ path: testPath(root, c), name: c.name, failed: Boolean(c.failed) })).filter((c) => c.path)
}
// Whether the gate at a commit ran every test a CI job saw fail, by name or in its quick check: that failure is answered.
// One that names no test is not known to be.
export const ranAtGate = (root, dir, tip, job) => {
  const gated = recordAt(dir, 'gate', root, tip)
  if (!gated?.ok || !job.failed.length) return false
  const quick = Object.entries(gated.suite?.suites || {})
    .filter(([name]) => name !== 'loop')
    .flatMap(([, x]) => x.tests.map((t) => t.name.split(' ')))
    .map(([classname, ...name]) => testPath(root, { classname, name: name.join(' ') }))
  const ran = new Set([...(gated.tests || []), ...quick])
  return job.failed.every((p) => ran.has(p) || ran.has(p.split('::')[0]))
}
// The tests a done check names that are the story's own, by path; its commands that name a whole suite, which CI runs (the
// check, and every loop test, by their folder); and those that CI has none of, which the gate runs as they are.
const doneTests = (root, cfg, commands) => {
  const test = `${cfg.launcher} ${cfg.commands.test.join(' ')} `
  const runs = new RegExp(cfg.red.tests)
  const check = `${cfg.launcher} ${cfg.commands.check.join(' ')}`
  const out = { tests: [], whole: [], others: [] }
  for (const c of commands) {
    const paths = c.startsWith(test) ? c.slice(test.length).split(/\s+/) : []
    if (c === check || c.startsWith(`${check} `) || c === test.trim()) out.whole.push(c)
    else if (!paths.length || paths.some((p) => p.startsWith('-'))) out.others.push(c)
    else {
      const own = (p) => runs.test(p.split('::')[0]) || crateIn(p)
      out.tests.push(...paths.filter(own))
      const left = paths.filter((p) => !own(p))
      if (left.length) out.whole.push(test + left.join(' '))
    }
  }
  return out
}
const crateIn = (p) => /^(?:crates\/[^/]+|tools\/[^/]+|xtask)/.exec(p)?.[0] || null
// What a gate runs of the tests by name: each test file the story adds or changes that HEAD still holds, each crate a
// changed source of which holds unit tests, and the tests it is given (the done check's own, those that failed last).
const partOf = (root, cfg, mine, given) => {
  const tests = new RegExp(cfg.red.tests)
  const there = (p) => fs.existsSync(path.join(root, p))
  const changed = [...new Set(mine.flatMap((c) => (c.hand || c.files).map((f) => f.path)))].filter(there)
  const units = changed
    .filter((p) => !tests.test(p) && /^(?:crates\/[^/]+|tools\/[^/]+|xtask)\/.+\.rs$/.test(p) && /#\[(?:\w+::)?(?:test|rstest)\b|\bproptest!/.test(fs.readFileSync(path.join(root, p), 'utf8')))
    .map((p) => /^(?:crates\/[^/]+|tools\/[^/]+|xtask)/.exec(p)[0])
  const whole = [...new Set([...changed.filter((p) => tests.test(p)), ...units])]
  return [...whole, ...[...new Set(given)].filter((p) => there(p.split('::')[0]) && !whole.includes(p.split('::')[0]))].sort()
}

// The packages from outside the workspace a lock file holds, each `name version`: Cargo.lock's `[[package]]` tables that
// carry a `source` (the workspace's own crates carry none). Read with a pattern, since the loop vendors no TOML reader
// and the lock file is cargo's own form, its table's keys one per line.
const lockedOf = (text) =>
  new Map(
    String(text || '')
      .split(/^\[\[package\]\]$/m)
      .slice(1)
      .map((t) => [t.match(/^name = "([^"]+)"$/m)?.[1], t.match(/^version = "([^"]+)"$/m)?.[1], /^source = /m.test(t)])
      .filter(([name, , source]) => name && source)
      .map(([name, version]) => [name, version]),
  )
// What an npm lock file holds: every package's name, and the version of each the manifest itself asks for (the one at
// the top, whatever copy another package holds of its own).
const npmOf = (text) => {
  const packages = JSON.parse(text || '{}').packages || {}
  const { dependencies = {}, devDependencies = {} } = packages[''] || {}
  const names = new Set(Object.keys(packages).filter(Boolean).map((at) => at.split('node_modules/').at(-1)))
  const chosen = new Map(Object.keys({ ...dependencies, ...devDependencies }).map((name) => [name, packages[`node_modules/${name}`]?.version]))
  return { names, chosen }
}
// The dependencies a change adds: each package of the config's lock file (dependencies.lock) at HEAD whose name the
// base's holds none of, a version bump of one there being no new dependency; and each package the web app's manifest
// names that its lock file (dependencies.npm) at the base did not name, with how many others that lock gains, which those
// bring: named one by one, hundreds would hide the ones chosen.
export const dependenciesAdded = (root, cfg, from, tip) => {
  const lock = cfg.dependencies?.lock || 'Cargo.lock'
  const before = lockedOf(blobAt(root, from, lock)?.toString('utf8'))
  const after = lockedOf(blobAt(root, tip, lock)?.toString('utf8'))
  const crates = [...after].filter(([name]) => !before.has(name)).map(([name, version]) => `${name} ${version}`).sort()
  const npm = cfg.dependencies?.npm
  if (!npm) return crates
  const [was, is] = [from, tip].map((rev) => npmOf(blobAt(root, rev, npm)?.toString('utf8')))
  const chosen = [...is.chosen.keys()].filter((name) => !was.chosen.has(name)).sort()
  const others = [...is.names].filter((name) => !was.names.has(name) && !chosen.includes(name)).length
  return [...crates, ...chosen.map((name) => `npm ${name} ${is.chosen.get(name)}`), ...(others ? [`${others} other npm packages (${npm})`] : [])]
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
// lanes that took the same number find it at their gate, which has fetched the base, before it runs anything. The config's
// `decisions` is the records' path, its first group the number.
const decisionClashes = (root, cfg, from) => {
  if (!cfg.decisions) return []
  const re = new RegExp(cfg.decisions)
  const numberOf = (p) => Number(p.match(re)[1])
  const ours = [...new Set(changeOf(root, cfg, from).flatMap((c) => c.files).filter((f) => f.status !== 'D' && re.test(f.path)).map((f) => f.path))]
    .filter((p) => fs.existsSync(path.join(root, p)))
    .sort()
  if (!ours.length) return []
  const held = (git(['ls-tree', '-r', '--name-only', '-z', cfg.base], { cwd: root, allow: true }) || '').split('\0').filter((p) => re.test(p))
  return ours.flatMap((p) =>
    held
      .filter((q) => q !== p && numberOf(q) === numberOf(p))
      .map((q) => `the decision record ${p} takes D-${String(numberOf(p)).padStart(3, '0')}, which ${cfg.base} already holds in ${q}: take the next free number`),
  )
}

// The problems the epic reader finds in the epics of a change to the specs alone (`scripts/dev epic problems`: the
// tree's, or those of the commit `tip`), each `<epic>: <problem>`, set against those it finds in the base the change sits
// on by the reader's key for each, which stays while the words list what changes elsewhere: one the base has not, in any
// epic, touched by the change or not, refuses it, since the epic it is in could be read for no story until a build
// mended it; one the base has too is named. A reader that gives no list refuses as well: silence is never taken for none.
const epicProblems = (root, cfg, from, tip = null) => {
  const read = (at) => {
    const done = launch(root, cfg, ['epic', 'problems', ...(at ? ['--at', at] : [])])
    let out = null
    try {
      out = JSON.parse(done.stdout)
    } catch {}
    if (Array.isArray(out?.problems)) return { all: out.problems.map((p) => ({ key: `${p.epic || p.path}: ${p.key || p.problem}`, said: `${p.epic || p.path}: ${p.problem}` })) }
    const said = out?.not_ready?.join('; ') || (done.stderr || '').trim().split('\n').slice(-3).join(' ') || 'nothing'
    return { failed: `the epic reader gave no list of the epics' problems ${at ? `at ${at === from ? 'the base ' : ''}${at.slice(0, 12)}` : 'at HEAD'} (exit ${done.status}: ${said}), so whether the change breaks one is unknown` }
  }
  const [now, before] = [read(tip), read(from)]
  const failed = [now, before].map((r) => r.failed).filter(Boolean)
  if (failed.length) return { refused: failed, added: [], standing: [] }
  const had = new Set(before.all.map((p) => p.key))
  const of = (held) => now.all.filter((p) => had.has(p.key) === held).map((p) => p.said)
  const added = of(false)
  return { refused: added.map((p) => `the change gives an epic a problem the base has not: ${p}`), added, standing: of(true) }
}

// Two measures of one story as one: its lines, code, tests, deleted and skipped added together.
const sizeOf = (a, b) => {
  const out = { ...a }
  for (const k of ['lines', 'code', 'tests', 'deleted', 'skipped']) out[k] = (a[k] || 0) + (b[k] || 0)
  return out
}

// What a phase must grow by to be named: its own CPU past `threshold` times the same phase's in the base's last gated
// build measured alike, and by `least` CPU seconds at least, so a phase of a second that takes two is no signal (the
// config's checkTime). Its own CPU, the user and system time of its processes as bash's `time` reports them, counts no
// other program's work, so another build's load never raises it (ST80).
const timeCfg = (cfg) => ({ threshold: 1.25, least: 5, ...(cfg.checkTime || {}) })
const round1 = (n) => Math.round(n * 10) / 10
const numberOf = (s) => (s === undefined || String(s).trim() === '' || !Number.isFinite(Number(s)) ? null : Number(s))

// The full check's phases as it wrote their times beside its reports in this run (phases.tsv, one a line: a phase or a
// conformance check, its start and its end in seconds, its own CPU, and for clippy, the build and a share's build of its tests the dependencies and
// the workspace's crates they compiled; scripts/dev and scripts/conformance), each with its wall and its own CPU, in the
// order written; and the dependencies and the crates compiled, by phase (null when no phase counted them). Null when it
// wrote none.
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
    .map(([name, a, b, cpu, , , l0, l1]) => ({
      name,
      seconds: round1(Number(b) - Number(a)),
      cpu: numberOf(cpu) === null ? null : round1(Number(cpu)),
      ...(numberOf(l0) !== null && numberOf(l1) !== null ? { load: { start: Number(l0), end: Number(l1) } } : {}),
    }))
    .filter((r) => Number.isFinite(r.seconds))
  const counted = (i) => {
    const pairs = rows.filter((r) => numberOf(r[i]) !== null).map((r) => [r[0], Number(r[i])])
    return pairs.length ? Object.fromEntries(pairs) : null
  }
  return phases.length ? { phases, compiled: counted(4), crates: counted(5) } : null
}

// The suite of a landed build's report set against: the last of its gates' that measured its phases warm on this
// machine in the power state of this check, whichever worktree it ran in, and did the same kind of work, compiling the workspace's crates (`rust`) or none of them, as this check did: a build
// that compiled none (a loop-only or a spec build) set against one that did would read clippy, the build and the
// doctests as grown on every product build after it.
// A check that runs no Rust phase (scripts/dev check on the loop config's documents alone, or its loop's own files
// alone) runs no tests: it is set only against one of the same class, and one that ran them never against it, whose
// clippy and tests would have nothing to grow from. Its class is read from its phases: the tests ran (every check), or
// the loop's tests' check ran (the loop's own files alone), or neither (documents alone).
const LOOP_CHECK = 'scripts/check.d/loop'
const QUICK = 'tests (no browser)'
const classOfPhases = (phases) => (phases.some((p) => p.name === 'tests' || p.name === QUICK) ? 'all' : phases.some((p) => p.name === LOOP_CHECK) ? 'loop' : 'documents')
const comparable = (r, rust, kind, machine) =>
  [...(Array.isArray(r.suite) ? r.suite : [])]
    .reverse()
    .find((x) => Array.isArray(x?.phases) && sameConditions(x.machine, machine) && x.warm === true && x.rust === rust && classOfPhases(x.phases) === kind) || null

// The base's last gated build: the latest landed story but this one whose report keeps its full check's phases
// measured warm on this machine in the power state `machine` says, doing the same kind of work (a build measured cold, on
// another machine or in another state, is no measure of this one, AC100, AC158e), and whose head the base this change left holds (a build landed after it is not its
// base's), from the reports the clone keeps (P10) and this worktree's records. Null when none does.
export const lastGated = (root, cfg, story, from, machine, rust = true, kind = 'all') => {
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
      .map((f) => readJson(f))
      .filter((r) => r && !oldShape(r) && r.status === 'landed' && r.story !== story && comparable(r, rust, kind, machine) && Number.isFinite(Date.parse(r.at)))
      .filter((r) => /^[0-9a-f]{40}$/.test(String(r.head)) && git(['merge-base', '--is-ancestor', r.head, from], { cwd: root, allow: true }) !== null)
      .sort((a, b) => Date.parse(a.at) - Date.parse(b.at))
      .map((r) => ({ story: r.story, at: r.at, phases: comparable(r, rust, kind, machine).phases, crates: comparable(r, rust, kind, machine).crates || {} }))
      .pop() || null
  )
}

// The phases of this run, where and how they were measured (this checkout; warm when clippy and the build compiled no
// dependency; `rust` when they compiled a crate of the workspace), set against the same phases in the base's last gated
// build measured alike (AC74, AC100): the build they are set against with its phases, and those whose own CPU grew past
// the config's threshold. A phase that counts the workspace's crates it compiled (clippy, the build) is set only against
// the same phase that compiled as many: its CPU scales with them, so a broad change set against a narrow one is no
// growth (`apart`, named, never flagged). A run measured cold, or with no count of what it compiled, is set against
// nothing.
const phasesAgainst = (root, cfg, story, from, reports, since, machine) => {
  const read = phasesOf(reports, since)
  if (!read) return { phases: null }
  const { phases, compiled, crates } = read
  const warm = compiled ? Object.values(compiled).every((n) => n === 0) : null
  const rust = crates ? Object.values(crates).some((n) => n > 0) : null
  const own = { phases, checkout: root, warm, rust, compiled, crates }
  const none = { ...own, against: null, before: null, grew: [], apart: [] }
  if (warm !== true || rust === null) return none
  const last = lastGated(root, cfg, story, from, machine, rust, classOfPhases(phases))
  if (!last) return none
  const { threshold, least } = timeCfg(cfg)
  const grew = []
  const apart = []
  for (const p of phases) {
    const was = last.phases.find((x) => x.name === p.name)
    if (!was || !Number.isFinite(p.cpu) || !Number.isFinite(was.cpu)) continue
    const [mine, theirs] = [crates?.[p.name], last.crates[p.name]]
    if (mine !== undefined && mine !== theirs) {
      apart.push({ name: p.name, crates: mine, before_crates: theirs ?? null })
      continue
    }
    if (p.cpu > was.cpu * threshold && p.cpu - was.cpu >= least) grew.push({ name: p.name, cpu: p.cpu, before: was.cpu })
  }
  return { ...own, against: last.story, before: last.phases, grew, apart }
}

// The test suites' speed as this run of the check measured it: the machine it ran on (machine.json, which the check writes before any phase), whether it ran noisy (a load past the machine's cores when
// the check began: kept, and set against nothing), and each suite (the workspace's, `cargo`, and the loop's) with
// its tests (tests.tsv: a workspace test or a loop test file a line, its wall and own CPU, a loop file's steps), each
// test's share of its suite's CPU, the suite's test
// count (the loop's from its JUnit report, its files apart) and its critical path: the longest test by CPU, which
// bounds the wall of a suite whose tests run side by side, or the longest file of the loop's, whose tests run one
// after another. The browser the workspace's tests share has a line of its own there (`browser`, scripts/with-browser): it
// is that suite's `browser`, its CPU in the suite's and never a test. Nothing when the check wrote no tests.tsv.
const round3 = (n) => Math.round(n * 1000) / 1000
const fresh = (file, since) => {
  try {
    return fs.statSync(file).mtimeMs >= since - 5000 ? fs.readFileSync(file, 'utf8') : null
  } catch {
    return null
  }
}
const stepsOf = (text) =>
  Object.fromEntries(
    String(text || '')
      .split(',')
      .map((x) => x.split(':'))
      .filter(([name, n]) => name && Number.isFinite(Number(n)))
      .map(([name, n]) => [name, Number(n)]),
  )
// The machine the check wrote it ran on; null when it wrote none.
const machineOf = (dir, since) => {
  try {
    return JSON.parse(fresh(path.join(dir, 'machine.json'), since) || 'null')
  } catch {
    return null
  }
}
const speedOf = (dir, since, phases, machine) => {
  const rows = fresh(path.join(dir, 'tests.tsv'), since)
  // Noisy by the load when the check began: its own side-by-side work loads the machine past its cores every run, so
  // the phases' loads are records, never the verdict.
  const noisy = machine && Number.isFinite(machine.cores) && Number.isFinite(machine.load) ? machine.load > machine.cores : null
  if (!rows) return machine ? { machine, noisy } : {}
  const suites = {}
  let browser = null
  for (const [suite, name, wall, cpu, steps] of rows.split('\n').filter(Boolean).map((l) => l.split('\t'))) {
    if (!name || !Number.isFinite(Number(wall)) || !Number.isFinite(Number(cpu))) continue
    const cost = { seconds: Number(wall), cpu: Number(cpu) }
    if (suite === 'browser') {
      browser = cost
      continue
    }
    const test = { name, ...cost, ...(suite === 'loop' ? { steps: stepsOf(steps) } : {}) }
    ;(suites[suite] = suites[suite] || []).push(test)
  }
  const loopCases = fresh(path.join(dir, 'loop.xml'), since) === null ? null : junitCases(path.join(dir, 'loop.xml')).length
  const out = {}
  for (const [name, tests] of Object.entries(suites)) {
    const shared = name === 'cargo' ? browser : null
    const cpu = round3(tests.reduce((n, t) => n + t.cpu, shared?.cpu || 0))
    for (const t of [...tests, ...(shared ? [shared] : [])]) t.share = cpu > 0 ? round3(t.cpu / cpu) : null
    const top = tests.reduce((m, t) => (!m || t.cpu > m.cpu ? t : m), null)
    // The tests that open no browser are a suite of their own, set against no run of them all.
    out[name === 'cargo' && (phases || []).some((p) => p.name === QUICK) ? 'no browser' : name] = {
      count: name === 'loop' && loopCases !== null ? loopCases : tests.length,
      ...(name === 'loop' ? { files: tests.length } : {}),
      cpu,
      critical: { name: top.name, cpu: top.cpu },
      ...(shared ? { browser: shared } : {}),
      tests,
    }
  }
  return { machine, noisy, suites: out }
}
// What the gate says of the run's speed: its machine, the suites' counts and CPU, and a noisy run named.
const speedText = (suite) => {
  const lines = []
  const m = suite.machine
  if (m) lines.push(`  measured on ${m.id} (${m.cpu}, ${m.cores} cores)`)
  if (suite.noisy) lines.push(`  noisy: a load of ${m.load} when the check began, past the machine's ${m.cores} cores: kept, set against nothing, and no flag`)
  for (const [name, x] of Object.entries(suite.suites || {})) {
    lines.push(`  ${name} suite: ${x.count} tests${x.files ? ` in ${x.files} files` : ''}, ${x.cpu} CPU s${x.browser ? `, the browser of the run ${x.browser.cpu} of them` : ''}, critical path ${x.critical.name}`)
  }
  return lines
}

// How the gate says its phases were measured: cold (and what compiled), or with nothing alike to set them against.
const measuredText = (suite) => {
  if (suite.warm === false) {
    const what = Object.entries(suite.compiled || {}).map(([name, n]) => `${name} ${n}`).join(', ')
    return [`  measured cold (dependencies compiled: ${what}): set against none, never flagged as grown`]
  }
  if (suite.warm !== true || suite.rust === null) return ['  measured with no count of the dependencies compiled: set against none, never flagged as grown']
  if (!suite.against) {
    if (powerStateOf(suite.machine) === null) return ["  set against: none: the machine's power state is not known, and a check is set only against one of the same state"]
    const kind = suite.rust ? "compiling the workspace's crates as this check did" : "compiling none of the workspace's crates, as this check did"
    return [`  set against: none: no landed build in the base measured its phases warm on this machine ${kind}, in the same power state`]
  }
  if (!suite.apart?.length) return []
  return [`  compiled another number of the workspace's crates than ${suite.against}'s same phase, not set against it: ${suite.apart.map((a) => `${a.name} (${a.crates} crates, was ${a.before_crates ?? 'uncounted'})`).join(', ')}`]
}

// Whether the epic at HEAD marks the story done, as the epic reader gives it (EP16's AC112: the loop parses no epic's
// Markdown): null when it does, else why not, the reader's own reasons when it gives no story at all (a problem in
// the epic, or a run that failed), which fail the gate as a story not marked done does.
const epicStatus = (root, cfg, said) => {
  const done = launch(root, cfg, ['epic', said.epic || '', '--story', said.story.id])
  let out
  try {
    out = JSON.parse(done.stdout)
  } catch {
    out = null
  }
  if (out?.story) return out.story.status === 'done' ? null : `${said.story.id} is not marked done in its epic`
  const why = out?.not_ready?.length ? out.not_ready.join('; ') : `it exited ${done.status}: ${`${done.stderr || ''}`.trim().split('\n').slice(-3).join(' ')}`
  return `the epic reader at HEAD gives no story ${said.story.id}, so whether it is marked done is unknown: ${why}`
}

// What is owed before a change may land, its checks aside: its gate passed at HEAD, every read owed was made, every finding
// is answered and none waits for David, as the state reads its records (brief.mjs), never as anyone says; and
// origin/main's loop judged it, not the branch's own. `land` asks it, and `ready` says it.
const owing = (root, cfg, dir, tip, s) => {
  const gated = recordAt(dir, 'gate', root, tip)
  const why = []
  if (!gated) why.push(`no gate record for HEAD ${tip.slice(0, 12)}: run gate`)
  else if (!gated.ok) why.push(`the gate failed at HEAD: ${gated.why.join('; ')}`)
  if (!['push', 'ci', 'nix', 'land', 'report', 'done'].includes(s.step)) why.push(`the next step is ${s.step}: ${s.why}`)
  // The branch's own loop (PINAX_LOOP=branch) is for the change that first brings a loop to main alone, or one whose loop
  // is the base's to the byte, which judges as the base's copy would (the loop's own tests run so, ST105).
  const mainHasLoop = Boolean(git(['ls-tree', '--name-only', cfg.base, '--', `${cfg.home}/loop.mjs`], { cwd: root, allow: true }))
  const byBranch = [gated?.loop?.source, loopInfo().source].includes('branch')
  // The loop HEAD holds, which the gate at HEAD ran, against the base's; and the working tree's the same, or the loop
  // that lands it is not the one gated.
  const sameLoop = () =>
    run(['git', 'diff', '--quiet', cfg.base, tip, '--', cfg.home], { cwd: root }).status === 0 &&
    !(git(['status', '--porcelain', '--untracked-files=all', '--', cfg.home], { cwd: root, allow: true }) || '').trim()
  if (mainHasLoop && byBranch && !sameLoop()) why.push(`the branch's own loop ran this: ${cfg.base} has a loop, so run without PINAX_LOOP=branch`)
  return why
}
export const ready = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const tip = head(root)
  const s = state(root, cfg, story)
  const why = owing(root, cfg, recordsOf(root, cfg, story), tip, s)
  if (why.length) return { status: 1, data: { story, ready: false, why }, text: `not ready:\n${why.map((w) => `  - ${w}`).join('\n')}`, story }
  return { data: { story, commit: tip, ready: true }, text: `ready at ${tip.slice(0, 12)}: nothing is owed before it lands but its checks${s.spared ? `\n  ${s.spared}` : ''}`, story }
}

// A change reaches main through a pull request, as one commit (D-026), opened as a draft, so CI runs on it while its
// reviewers read (D-069) and nothing merges it before `land` takes that away: only a HEAD whose gate passed goes, and only
// when the base's tip is under it (else the build rebases and gates first). The story is squashed into one commit on
// the base's tip by an ordinary squash (D-030): `git reset --soft` onto the tip and `git commit`, so commit.gpgsign and
// the hooks apply as to any commit and HEAD is what is pushed; its tree is HEAD's, so the gate's and the
// reviews' records, kept by tree, stand for it. Its title is the story's own as a Conventional Commit, its body what the
// story did (titleOf, describe), its trailers its Story: and every Fixes-story: its commits carry, once each; the pull
// request has the same title and body. The commits it squashes stay reachable under refs/pinax/landed/<id> and are
// recorded (`originals`), so the loop reads the change as those commits after the squash (lib.mjs unsquash). The
// commit goes to the story's branch (story/<id>), and the pull request into the base's branch is opened, or, on a later
// push of the same story (a CI fix, squashed again), its branch replaced with a lease on the head the loop last knew and
// its text brought up to date: the one forced push the loop makes, never to the base. The record names the head, the
// base it left, the branch, the squashed commit and the pull request, which `ci` follows and `land` merges.
export const push = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  if (!recordAt(dir, 'gate', root, tip)?.ok) {
    return { status: 1, text: `not sent: no gate passed at HEAD ${tip.slice(0, 12)}: run gate`, story }
  }
  const changed = dirty(root)
  if (changed.length) refuse(`the tree is not clean, so nothing is pushed: ${changed.join(', ')}`)
  const [remote, ...rest] = String(cfg.base).split('/')
  const into = rest.join('/')
  fetchBase(root, cfg)
  const onto = git(['rev-parse', '--verify', '-q', `${cfg.base}^{commit}`], { cwd: root, allow: true })
  if (!onto) refuse(`no ${cfg.base} here: fetch it (git fetch origin) before the loop runs`)
  if (!isAncestor(root, onto, tip)) {
    return {
      status: 1,
      text: `${cfg.base} has moved past where HEAD left it (now ${onto.slice(0, 12)}): rebase onto it (git rebase ${cfg.base}), gate again, and send`,
      story,
    }
  }
  const raw = commits(root, onto)
  // The story's own commits, a squash an earlier push made read as the commits it stands for.
  const list = unsquash(root, cfg, raw)
  if (!list.length) refuse(`HEAD ${tip.slice(0, 12)} holds nothing past ${cfg.base}: there is nothing to push`)
  // The squashed commit carries this story's trailer alone, so it holds this story's commits alone: another story's
  // commits not yet landed under it (stacked on it, or left by a run that stopped) land on their own first.
  const strays = isSpec(story) ? [] : list.filter((c) => c.story !== story)
  if (strays.length) {
    return {
      status: 1,
      text: `HEAD holds ${strays.length > 1 ? 'commits' : 'a commit'} past ${cfg.base} that ${strays.length > 1 ? 'are' : 'is'} not ${story}'s, which its squashed commit would carry under its trailer: ${strays.map((c) => `${c.sha.slice(0, 12)} ${c.story ? `(${c.story})` : '(no Story:)'} ${c.subject}`).join('; ')}: land ${strays.length > 1 ? 'them' : 'it'} first, or rebuild the branch on ${cfg.base} with the story's commits alone (git cherry-pick), then gate, and send`,
      story,
    }
  }
  const branch = `story/${story}`
  const before = readJson(path.join(dir, 'push.json'))
  const known = before?.branch === branch && /^[0-9a-f]{40}$/.test(String(before.pr_head)) ? before.pr_head : null
  const text = describe(root, cfg, story, dir, tip, list)
  const message = [text.title, '', text.body.trimEnd(), '', ...trailersOf(story, list)].join('\n')
  const sign = signingOf(root)
  // HEAD is the squash already (a push run again, or one whose send failed): it goes as it is, nothing new made.
  const already = raw.length === 1 && raw[0].sha === tip && raw[0].sha !== list[0]?.sha && git(['log', '-1', '--format=%B', tip], { cwd: root }).trimEnd() === message.trimEnd()
  let squash = tip
  if (!already) {
    keepCommits(root, story, tip)
    const reset = run(['git', 'reset', '--soft', '--quiet', onto], { cwd: root })
    if (reset.status !== 0) fault(`git reset --soft ${onto.slice(0, 12)} failed: ${(reset.stderr || reset.error || '').trim()}`)
    const made = run(['git', 'commit', '--quiet', '--cleanup=whitespace', '-F', '-'], { cwd: root, input: `${message}\n` })
    if (made.status !== 0) {
      // A commit that fails (its signature, a hook) leaves the story as it was: HEAD back at its own commits.
      run(['git', 'reset', '--soft', '--quiet', tip], { cwd: root })
      return { status: 1, text: `the squashed commit was not made, so nothing is pushed: git commit${sign.length ? ' (signing it)' : ''} failed: ${`${made.stderr}${made.stdout}`.trim() || made.error}`, story }
    }
    squash = head(root)
    // The squash holds the tree the gate read, or nothing goes: a hook that changed the index made a tree no gate saw.
    if (treeOf(root, squash) !== treeOf(root, tip)) {
      run(['git', 'reset', '--soft', '--quiet', tip], { cwd: root })
      return { status: 1, text: `the squashed commit's tree is not the tree the gate read (a commit hook changed what it holds), so nothing is pushed: HEAD is back at the story's commits, the hook's changes staged; commit them, gate and send again`, story }
    }
  }
  const originals = list.map((c) => ({ sha: c.sha, tree: c.tree, subject: c.subject, story: c.story, fixes: c.fixes, files: c.files, ...(c.lock_adds ? { lock_adds: true } : {}), ...(c.hand ? { hand: c.hand, was: c.was, settled: c.settled } : {}) }))
  const record = {
    ...(before?.branch === branch && before.pr ? { pr: before.pr, pr_head: before.pr_head } : {}),
    head: squash,
    built: already ? before?.built || tip : tip,
    base: onto,
    remote,
    branch,
    squash,
    squash_patch: commitPatch(root, squash),
    // Its message, which a rebase keeps whatever it does to the patch: how the squash is known after a conflict.
    squash_message: git(['log', '-1', '--format=%B', squash], { cwd: root }).trimEnd(),
    tree: treeOf(root, squash),
    subject: text.title,
    // What the merge commit says beside the title (land): the outcome and what changed by area.
    description: text.short,
    signed: Boolean(sign.length),
    originals,
    commits: originals,
    // Written before it is sent: a send that fails leaves the squash named, and push run again sends it as it is.
    pending: true,
    at: now(),
  }
  writeJson(path.join(dir, 'push.json'), record)
  const there = (run(['git', 'ls-remote', remote, `refs/heads/${branch}`], { cwd: root, env: quiet, timeout: 120000 }).stdout.split(/\s/)[0] || '').trim()
  if (there !== squash) {
    // A branch the loop never pushed (no record names it) is not replaced: a lease on its absence refuses it. A head
    // GitHub's own rebase made of the one the loop pushed (its update of the branch, which no record of the loop's may
    // have seen) is replaced as the pushed one is; any other head refuses the lease.
    if (known && there && there !== known) fetchBranch(root, { remote, branch })
    const leased = known && there && there !== known && githubRebase(root, cfg, before, there) ? there : known
    const lease = `--force-with-lease=refs/heads/${branch}:${leased || ''}`
    const done = run(['git', 'push', '--quiet', ...(known ? [lease] : []), remote, `${squash}:refs/heads/${branch}`], { cwd: root, env: quiet, timeout: 300000 })
    if (done.status === null) fault(`git push could not run: ${done.error || done.stderr}`)
    if (done.status !== 0) return { status: 1, text: `the push of ${squash.slice(0, 12)} to ${branch} was refused:\n${done.stderr.trim()}`, story }
  }
  const body = text.body
  const gh = (args, input) => {
    const done = run(['gh', ...args], { cwd: root, input, timeout: 60000 })
    if (done.status === null || done.status === 126 || done.status === 127) fault(`gh ${args[0]} ${args[1]} could not run: ${(done.error || done.stderr).trim()}`)
    return done
  }
  const open = gh(['pr', 'list', '--head', branch, '--base', into, '--state', 'open', '--json', 'number,url,isDraft', '--limit', '1'])
  if (open.status !== 0) fault(`gh pr list failed: ${open.stderr.trim()}`)
  let pr = (JSON.parse(open.stdout || '[]') || [])[0] || null
  if (pr) {
    // One taken out of draft by a landing that then failed, or by hand, is a draft again: nothing merges it before `land`.
    if (pr.isDraft === false) gh(['pr', 'ready', String(pr.number), '--undo'])
    const edited = gh(['pr', 'edit', String(pr.number), '--title', text.title, '--body-file', '-'], body)
    if (edited.status !== 0) return { status: 1, text: `pushed ${branch}, but its pull request #${pr.number} was not brought up to date:\n${edited.stderr.trim()}`, story }
  } else {
    const made = gh(['pr', 'create', '--base', into, '--head', branch, '--title', text.title, '--body-file', '-', '--draft'], body)
    const url = (made.stdout.match(/https?:\/\/\S+\/pull\/\d+/) || [])[0]
    if (made.status !== 0 || !url) return { status: 1, text: `pushed ${branch}, but its pull request was not opened:\n${`${made.stderr}${made.stdout}`.trim()}`, story }
    pr = { number: Number(url.match(/\/pull\/(\d+)$/)[1]), url }
  }
  const { pending: _, ...sent } = record
  const done = { ...sent, pr: { number: pr.number, url: pr.url }, pr_head: squash }
  writeJson(path.join(dir, 'push.json'), done)
  roundBegins(root, cfg, story, dir, squash, onto)
  return {
    data: done,
    text: `pushed ${squash.slice(0, 12)} (${list.length} ${list.length === 1 ? 'commit' : 'commits'} squashed, HEAD now the squash) to ${branch}: pull request #${pr.number} ${pr.url}`,
    story,
    fields: { commit: squash, built: record.built, squash, pr: pr.number },
  }
}

// The rounds of a change: each head of it CI runs on, and what caused it, the first apart: a finding it answers, a job that
// failed at the head before, a base that moved, else a new commit. Its report says them and the tally sums them. A head
// sent again is the round it was.
const ROUNDS = 'rounds.json'
export const roundsOf = (dir) => readJson(path.join(dir, ROUNDS), [])
const roundBegins = (root, cfg, story, dir, sha, onto, { rebase = false } = {}) => {
  const rounds = roundsOf(dir)
  const last = rounds.at(-1)
  if (last?.head === sha) return
  const tree = treeOf(root, sha)
  if (last && last.tree === tree && last.base === onto) return
  const list = isSpec(story) ? specChange(root, cfg)?.commits || [] : changeOf(root, cfg, base(root, cfg), story)
  const ids = list.map((c) => c.sha)
  const causes = []
  if (last && rebase) causes.push('a rebase')
  else if (last) {
    const before = new Set(last.commits)
    const patches = new Set(last.commits.map((x) => commitPatch(root, x)).filter(Boolean))
    const added = list.filter((c) => !before.has(c.sha) && !patches.has(commitPatch(root, c.sha)) && !last.commits.some((x) => rebasedFrom(root, x, c.sha)))
    const fixes = new Set(findingsOf(reviewRecords(root, cfg, story)).map((f) => fixNow(root, list, f.answer)).filter(Boolean))
    const ci = readJson(path.join(dir, 'ci.json'))
    if (added.some((c) => fixes.has(c.sha))) causes.push('a finding')
    if (added.some((c) => !fixes.has(c.sha))) causes.push(ci?.checked === last.head && (ci.ok === false || failedJobs(ci).length) ? 'a failed job' : 'a new commit')
    if (last.base !== onto) causes.push('a rebase')
    if (!causes.length) causes.push('a new commit')
  }
  writeJson(path.join(dir, ROUNDS), [...rounds, { head: sha, tree, base: onto, commits: ids, causes, at: now() }])
}

const quiet = { ...process.env, GIT_TERMINAL_PROMPT: '0' }
const isAncestor = (root, a, b) => run(['git', 'merge-base', '--is-ancestor', a, b], { cwd: root }).status === 0

// The story's trailers on its squashed commit and its merge: Story: (none for a change to the specs alone, which has no
// story) and each Fixes-story: its commits carry, once each, in the order first carried.
const trailersOf = (story, list) => [...(isSpec(story) ? [] : [`Story: ${story}`]), ...[...new Set(list.flatMap((c) => c.fixes || []))].map((s) => `Fixes-story: ${s}`)]

// The flags that sign a commit as `git commit` would: `-S`, with the key user.signingkey names, when commit.gpgsign is
// true; none otherwise.
const signingOf = (root) => {
  if (git(['config', '--bool', 'commit.gpgsign'], { cwd: root, allow: true }) !== 'true') return []
  const key = git(['config', 'user.signingkey'], { cwd: root, allow: true })
  return [key ? `-S${key}` : '-S']
}

const CONVENTIONAL = /^([a-z]+)(?:\(([^)]*)\))?(!)?: (.+)$/
// Whether a story changes what a release holds (D-077): a folder it is made of (the config's release.holds), or one of the
// root's files it is built from too (release.built) with a note of the story's own for who uses Pinax, which one of
// release.unseen's kind is not. One whose notes are all of that kind changes nothing anyone who uses Pinax meets, whatever
// it changed. A note its last commit deleted is none.
const isReleased = (cfg, story, list) => {
  const { holds, built, notes, unseen } = cfg.release
  const left = new Map(list.flatMap((c) => c.files.map((f) => [f.path, f.status])))
  const paths = [...left.keys()]
  const own = `${notes}/${story}.`
  const kinds = paths.filter((p) => p.startsWith(own) && left.get(p) !== 'D').map((p) => p.slice(own.length).split('.')[0])
  const met = kinds.some((kind) => kind !== unseen)
  return paths.some((p) => matches(holds, p)) ? met || !kinds.length : met && paths.some((p) => matches(built, p))
}
// The story's title as a Conventional Commit (D-028): its type by what the story is (a refactor, a story that reshapes
// the tests alone, a change whose code commits are all fixes or all docs, tests committed among them aside, else a feature; a fix or a feature that changes
// nothing a release holds is `build`, which raises no version), marked `!` when a commit of it is (D-077), its scope the one its code
// commits name most (the first among equals), its words the story's title; a change to the specs alone is titled by its
// first commit, which says what it changes.
export const titleOf = (cfg, story, said, list) => {
  if (isSpec(story) || !said.story?.title) return list[0].subject
  const leading = testsCommitOf(cfg, list)
  const code = list.slice(leading?.tests || 0)
  const parts = (code.length ? code : list).map((c) => c.subject.match(CONVENTIONAL)).filter(Boolean)
  const types = parts.map((m) => m[1]).filter((t) => t !== 'test')
  const named = said.story.refactor
    ? 'refactor'
    : testsOnly(cfg, list, said.epic_path)
      ? 'test'
      : types.length && types.every((t) => t === 'fix')
        ? 'fix'
        : types.length && types.every((t) => t === 'docs')
          ? 'docs'
          : 'feat'
  const type = ['feat', 'fix'].includes(named) && !isReleased(cfg, story, list) ? 'build' : named
  const breaks = list.some((c) => c.subject.match(CONVENTIONAL)?.[3])
  const counts = new Map()
  for (const m of parts) if (m[2]) counts.set(m[2], (counts.get(m[2]) || 0) + 1)
  const scope = [...counts].reduce((best, x) => (!best || x[1] > best[1] ? x : best), null)?.[0]
  return `${type}${scope ? `(${scope})` : ''}${breaks ? '!' : ''}: ${said.story.title}`
}

// The story's outcome, from its section of its epic as HEAD holds it: the prose its heading opens with, up to its first
// field, criterion or the line an older story holds on what it matched; the first paragraph, and the list it opens when it ends with a colon.
const outcomeOf = (root, said, tip) => {
  const id = said.story?.id
  const text = said.epic_path && id ? blobAt(root, tip, said.epic_path)?.toString('utf8') : null
  if (!text) return ''
  // By its heading, never the line numbers the brief recorded: a rebase moves them.
  const all = text.split('\n')
  const at = all.findIndex((l) => l.startsWith(`### ${id}:`))
  if (at < 0) return ''
  const end = all.findIndex((l, i) => i > at && /^#{1,3} /.test(l))
  const lines = all.slice(at + 1, end < 0 ? all.length : end)
  const prose = []
  for (const l of lines) {
    if (/^- \*\*/.test(l) || /^Brain's behaviour /.test(l)) break
    prose.push(l)
  }
  const blocks = prose.join('\n').trim().split(/\n\s*\n/).filter(Boolean)
  return [blocks[0], ...(blocks[0]?.trimEnd().endsWith(':') && /^- /.test(blocks[1] || '') ? [blocks[1]] : [])].filter(Boolean).join('\n\n')
}

// What changed, by area: the story's commits grouped by the scope their subjects name, each group's subjects without
// their type and scope, the tests and the code alike.
const areasOf = (list) => {
  const groups = new Map()
  for (const c of list) {
    const m = c.subject.match(CONVENTIONAL)
    const area = m?.[2] || 'other'
    if (!groups.has(area)) groups.set(area, [])
    groups.get(area).push(m ? `${m[4]}${m[1] === 'test' ? ' (tests)' : ''}` : c.subject)
  }
  return [...groups].map(([area, said]) => `- ${area}: ${said.join('; ')}`)
}

// The text of the pull request and the squashed commit (D-028): the title, then a body that says what the story did: its
// outcome and its criteria, what changed by area, the reviews' findings and their answers, its size and risk, and its
// own commits last; and the short description the merge commit carries, the outcome and what changed.
export const describe = (root, cfg, story, dir, tip, list) => {
  const said = isSpec(story) ? {} : readBrief(dir, {}) || {}
  const title = titleOf(cfg, story, said, list)
  const records = reviewRecords(root, cfg, story)
  const noted = notedOf(records).map((f) => f.id)
  const findings = records.flatMap((r) => (r.reviews || []).flatMap((v) => (v.findings || []).map((f) => ({ ...f, kind: v.kind }))))
  const answer = (f) => (f.answer?.fixed ? `fixed in ${String(f.answer.fixed).slice(0, 12)}` : f.answer?.rejected ? `rejected: ${f.answer.rejected}` : noted.includes(f.id) ? 'noted' : 'open')
  const gated = recordAt(dir, 'gate', root, list[list.length - 1].sha)
  const outcome = outcomeOf(root, said, tip)
  const head = isSpec(story) ? `A change to the specs alone (${story}).` : `${story}${said.story?.title ? `: ${said.story.title}` : ''}${said.epic ? ` (${said.epic})` : ''}`
  const changed = ['What changed, by area:', '', ...areasOf(list)]
  const short = [head, ...(outcome ? ['', outcome] : []), '', ...changed].join('\n')
  const body = [
    head,
    ...(outcome ? ['', outcome] : []),
    ...((said.criteria || []).length ? ['', 'Criteria:', '', ...said.criteria.map((c) => `- ${c.label} (${c.tag}): ${c.text}`)] : []),
    '',
    ...changed,
    '',
    `Reviews:${findings.length ? '' : ' no findings'}`,
    ...(findings.length ? ['', ...findings.map((f) => `- ${f.id} (${f.kind}, ${f.severity}) ${f.title}: ${answer(f)}`)] : []),
    ...(isSpec(story) ? [] : ['', `- Size: ${said.story?.size || 'unknown'}${gated?.size ? `, ${gated.size.lines} lines measured` : ''}`, `- Risk: ${said.risk?.level || 'unknown'}`]),
    '',
    'Commits, squashed into this one:',
    '',
    ...list.map((c) => `- ${c.sha.slice(0, 12)} ${c.subject}`),
    '',
  ].join('\n')
  return { title, body, short }
}

// The pull request a story's push opened, as GitHub has it now: its head, its state, its merge commit and whether its
// branch is behind the base. Null when gh cannot say.
const pullOf = (root, number) => {
  const done = run(['gh', 'pr', 'view', String(number), '--json', 'number,url,state,headRefOid,mergeCommit,mergeStateStatus'], { cwd: root, timeout: 60000 })
  if (done.status === null || done.status === 126 || done.status === 127) fault(`gh pr view could not run: ${(done.error || done.stderr).trim()}`)
  if (done.status !== 0) return null
  try {
    return JSON.parse(done.stdout || 'null')
  } catch {
    return null
  }
}

// The pull request merged, once its checks passed at the head it holds (the ci record's, with the push's), with a merge
// commit carrying the story's trailers, so the base's first-parent history names each story. The loop's own guard, the
// ruleset on main aside: it merges only the head CI passed (`--match-head-commit`), and only when that head is on the
// base's tip as fetched now. A branch behind the base (another story merged first), or one whose red was another's that
// the base has fixed since, is rebased by GitHub (`gh pr update-branch --rebase`, the one squashed commit on the base's
// tip, no local rebase and no new gate: CI's full check is the proof, and for a change to the specs alone the epic
// reader's list, asked of the rebased head before the merge), its new head and base recorded, and `next` names
// ci again, then land; GitHub refusing a branch as behind takes the same way. A rebase GitHub cannot make (a conflict)
// sends the build to rebase locally, gate and push again. Once merged, the checkout's branch is reset to the base, and the
// land record names the merge, which the report reads.
export const land = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  const pushed = readJson(path.join(dir, 'push.json'))
  if (!pushed?.pr || pushed.pending || pushed.head !== tip) refuse(`HEAD ${tip.slice(0, 12)} has no pull request: run send`)
  const seen = readJson(path.join(dir, 'ci.json'))
  const current = seen?.head === tip && seen.checked === pushed.pr_head
  // Red as another story's head was, which the base has passed past since: brought onto the base and checked again,
  // never merged on that verdict.
  const redFixed = Boolean(current && seen.ok === null && seen.update)
  if (cfg.ci && !(current && (seen.ok === true || redFixed))) {
    refuse(`the checks of pull request #${pushed.pr.number} have not passed at ${String(pushed.pr_head).slice(0, 12)}: run ci`)
  }
  const s = state(root, cfg, story)
  const owed = owing(root, cfg, dir, tip, s)
  const held = owed.length || s.step === 'land' ? owed : [`the next step is ${s.step}: ${s.why}`]
  if (held.length) return { status: 1, text: `pull request #${pushed.pr.number} is not merged:\n${held.map((w) => `  - ${w}`).join('\n')}`, story }
  const changed = dirty(root)
  if (changed.length) refuse(`the tree is not clean, so nothing is merged: ${changed.join(', ')}`)
  const number = String(pushed.pr.number)
  fetchBase(root, cfg)
  fetchBranch(root, pushed)
  // GitHub rebased the branch since the head ci passed (an update an earlier land gave up waiting for, or one asked
  // elsewhere): its new head recorded and its checks followed, never merged on the old head's verdict.
  const shown = pullOf(root, number)
  if (shown?.state === 'OPEN' && /^[0-9a-f]{40}$/.test(String(shown.headRefOid)) && shown.headRefOid !== pushed.pr_head) {
    // The head GitHub shows may be newer than the fetch above.
    fetchBranch(root, pushed)
    if (!githubRebase(root, cfg, pushed, shown.headRefOid)) refuse(foreignHead(pushed, shown.headRefOid))
    return followRebase(root, cfg, story, dir, pushed, shown.headRefOid, 'was behind')
  }
  const onto = git(['rev-parse', '--verify', '-q', `${cfg.base}^{commit}`], { cwd: root, allow: true })
  const known = Boolean(git(['cat-file', '-e', `${pushed.pr_head}^{commit}`], { cwd: root, allow: true }) !== null)
  if (redFixed || (onto && known && !isAncestor(root, onto, pushed.pr_head))) return updateBranch(root, cfg, story, dir, pushed, redFixed ? 'its red was fixed on' : 'was behind')
  // A change to the specs alone that GitHub rebased sits on a base its gate never read: the two together may break an epic
  // neither breaks alone (a story id each adds), which no check of CI's asks (AC124f).
  if (isSpec(story) && pushed.pr_head !== tip) {
    const { refused } = epicProblems(root, cfg, onto, pushed.pr_head)
    if (refused.length) {
      return {
        status: 1,
        text: `pull request #${number} is not merged: on ${cfg.base} as it is now, ${refused.join('; ')}: rebase onto it here (git rebase ${cfg.base}), mend it in a commit, gate again, and send`,
        story,
      }
    }
  }
  const subject = `${pushed.subject || `Merge ${pushed.branch}`} (#${number})`
  // The merge commit, which `git log --first-parent` shows, says what the story did: its title, a short description, its
  // trailers (D-028); a push recorded before D-028 has its trailers alone.
  const mergeBody = [...(pushed.description ? [pushed.description, ''] : []), ...trailersOf(story, pushed.commits || [])].join('\n')
  // What the closing reviewer noted came after the pull request's text was sent.
  if (notedOf(reviewRecords(root, cfg, story)).length) {
    const { body } = describe(root, cfg, story, dir, tip, pushed.originals || pushed.commits)
    const told = run(['gh', 'pr', 'edit', number, '--body-file', '-'], { cwd: root, input: body, timeout: 60000 })
    if (told.status !== 0) return { status: 1, text: `pull request #${number} is not merged: what the closing reviewer noted could not be put in its text:\n${`${told.stderr}${told.stdout}${told.error || ''}`.trim()}`, story }
  }
  // A draft no more, now that nothing is owed and its very head passed: the one thing between it and the merge.
  const readied = run(['gh', 'pr', 'ready', number], { cwd: root, timeout: 60000 })
  if (readied.status !== 0) return { status: 1, text: `pull request #${number} could not be taken out of draft, so it is not merged:\n${`${readied.stderr}${readied.stdout}${readied.error || ''}`.trim()}`, story }
  const merge = run(['gh', 'pr', 'merge', number, '--merge', '--match-head-commit', pushed.pr_head, '--subject', subject, '--body', mergeBody], { cwd: root, timeout: 120000 })
  if (merge.status === null || merge.status === 126 || merge.status === 127) fault(`gh pr merge could not run: ${(merge.error || merge.stderr).trim()}`)
  const pr = pullOf(root, number)
  if (merge.status !== 0 && pr?.state !== 'MERGED') {
    run(['gh', 'pr', 'ready', number, '--undo'], { cwd: root, timeout: 60000 })
    if (pr?.mergeStateStatus === 'BEHIND') return updateBranch(root, cfg, story, dir, pushed, 'was behind')
    return { status: 1, text: `pull request #${number} was not merged (${pr?.mergeStateStatus || 'its state unknown'}):\n${`${merge.stderr}${merge.stdout}`.trim()}`, story }
  }
  const mergedAt = pr?.mergeCommit?.oid
  if (!/^[0-9a-f]{40}$/.test(String(mergedAt))) fault(`pull request #${number} merged, but gh names no merge commit`)
  fetchBase(root, cfg)
  const record = {
    pr: pushed.pr,
    branch: pushed.branch,
    head: tip,
    // The story's own last commit, which push squashed into HEAD (D-030); HEAD itself for a push recorded before.
    built: pushed.built || tip,
    base: pushed.base,
    squash: pushed.pr_head,
    merge: mergedAt,
    commits: pushed.commits || [],
    at: now(),
  }
  writeJson(path.join(dir, 'land.json'), record)
  // The story's own commits kept reachable in this clone past the reset (refs/pinax/landed/<id>), so no gc takes what
  // the report reads; its pull request and its land record name them by sha and subject besides. Push keeps them as it
  // squashes (D-030); a push recorded before kept nothing.
  if (!Array.isArray(pushed.originals)) keepCommits(root, story, tip)
  const reset = run(['git', 'reset', '--quiet', '--keep', cfg.base], { cwd: root })
  const where = reset.status === 0 ? `the checkout is at ${cfg.base}` : `the checkout could not be reset to ${cfg.base} (${reset.stderr.trim()}): reset it by hand (git reset --keep ${cfg.base})`
  return {
    data: record,
    text: `merged pull request #${number} as ${mergedAt.slice(0, 12)}; ${where}`,
    story,
    fields: { commit: tip, pr: pushed.pr.number, merge: mergedAt },
  }
}

// The story's branch fetched into its remote-tracking ref, so the head GitHub holds is here to read; a fetch that fails
// leaves what was there.
const fetchBranch = (root, pushed) =>
  run(['git', 'fetch', '--quiet', pushed.remote, `+refs/heads/${pushed.branch}:refs/remotes/${pushed.remote}/${pushed.branch}`], { cwd: root, env: quiet, timeout: 120000 })

// GitHub rebases the pull request's one commit onto the base's tip: its new head and the base under it recorded in the
// push record (the base the ci step sets an inherited red against), and `next` names ci again. A rebase GitHub cannot make
// sends the build to rebase here. GitHub cannot sign as the committer, so when commits are signed here the commit it made
// is signed again, its tree, parent, message and dates kept, and sent in its place with a lease (D-028); a signature that
// fails ends the step, the unsigned commit never merged.
const updateBranch = (root, cfg, story, dir, pushed, why) => {
  const number = String(pushed.pr.number)
  const update = run(['gh', 'pr', 'update-branch', number, '--rebase'], { cwd: root, timeout: 120000 })
  if (update.status === null || update.status === 126 || update.status === 127) fault(`gh pr update-branch could not run: ${(update.error || update.stderr).trim()}`)
  if (update.status !== 0) {
    return {
      status: 1,
      text: `pull request #${number} ${why} ${cfg.base}, and GitHub could not rebase it (${`${update.stderr}${update.stdout}`.trim() || 'it gave no reason'}): rebase onto it here (git rebase ${cfg.base}), gate again, and send`,
      story,
    }
  }
  // GitHub takes the update before it has made the rebase: the head it reports changes later, so it is waited for, up
  // to the config's ci.update seconds, looking every ci.poll.
  const bound = cfg.ci?.update || 0
  const until = Date.now() + bound * 1000
  const moved = (pr) => /^[0-9a-f]{40}$/.test(String(pr?.headRefOid)) && pr.headRefOid !== pushed.pr_head
  let after = pullOf(root, number)
  while (!moved(after) && Date.now() < until) {
    run(['sleep', String(Math.max(1, Math.min(cfg.ci?.poll || 15, Math.ceil((until - Date.now()) / 1000))))])
    after = pullOf(root, number)
  }
  if (!moved(after)) {
    return {
      status: 1,
      text: `pull request #${number} ${why} ${cfg.base}: GitHub took the update of its branch, but showed no new head within ${bound} s: send follows the head once GitHub shows it`,
      story,
    }
  }
  // Only GitHub's rebase of the pushed head is followed and signed: a head another hand pushed meanwhile is refused.
  fetchBase(root, cfg)
  fetchBranch(root, pushed)
  if (!githubRebase(root, cfg, pushed, after.headRefOid)) refuse(foreignHead(pushed, after.headRefOid))
  return followRebase(root, cfg, story, dir, pushed, after.headRefOid, why)
}

// The head GitHub's rebase made, recorded as the pushed one with the base under it (the base the ci step sets an
// inherited red against), signed again here when commits are signed here; `next` names ci again. The caller fetched the
// base and the branch, and found the head GitHub's rebase.
const followRebase = (root, cfg, story, dir, pushed, rebased, why) => {
  const number = String(pushed.pr.number)
  const under = git(['rev-parse', '--verify', '-q', `${rebased}^`], { cwd: root, allow: true }) || git(['rev-parse', '--verify', '-q', `${cfg.base}^{commit}`], { cwd: root, allow: true }) || pushed.base
  const signed = resignOf(root, pushed, rebased)
  if (signed.error) {
    return {
      status: 1,
      text: `pull request #${number} ${why} ${cfg.base}: GitHub rebased it, unsigned, and signing it again failed (${signed.error}): rebase onto it here (git rebase ${cfg.base}), gate again, and send`,
      story,
    }
  }
  const to = signed.commit || rebased
  writeJson(path.join(dir, 'push.json'), { ...pushed, base: under, pr_head: to, updated: [...(pushed.updated || []), { from: pushed.pr_head, to, base: under, ...(signed.commit ? { rebased } : {}), at: now() }] })
  roundBegins(root, cfg, story, dir, to, under, { rebase: true })
  return {
    status: 0,
    text: `pull request #${number} ${why} ${cfg.base}: GitHub rebased it, its head now ${to.slice(0, 12)}${signed.commit ? ' (signed again here)' : ''}: its checks are followed`,
    story,
    fields: { commit: pushed.head, pr: pushed.pr.number, updated: to },
  }
}

// Whether `sha` is GitHub's rebase of the head the loop pushed (its update of the branch): one commit, its patch the
// pushed squash's, on a commit the base holds; the parent it sits on, or null. The caller fetched the branch and the base.
const githubRebase = (root, cfg, pushed, sha) => {
  if (!pushed) return null
  const parent = git(['rev-parse', '--verify', '-q', `${sha}^`], { cwd: root, allow: true })
  const want = pushed.squash_patch || commitPatch(root, pushed.squash || pushed.pr_head)
  return parent && want && commitPatch(root, sha) === want && isAncestor(root, parent, cfg.base) ? parent : null
}
const foreignHead = (pushed, sha) =>
  `${pushed.branch} holds ${sha.slice(0, 12)}, which is neither the commit push made (${String(pushed.pr_head).slice(0, 12)}) nor GitHub's rebase of it: ` +
  `nothing pushed there by other hands is followed; put the branch back (git push --force-with-lease=refs/heads/${pushed.branch}:${sha} ${pushed.remote} ${pushed.pr_head}:refs/heads/${pushed.branch}), or build the change into the story and push it again`

// The commit GitHub's rebase made, signed again as `git commit` would sign it and pushed in its place with a lease:
// {commit} when it was, {} when commits are not signed here or it is signed already, {error} when either failed.
const resignOf = (root, pushed, rebased) => {
  const sign = signingOf(root)
  if (!sign.length || git(['log', '-1', '--format=%G?', rebased], { cwd: root, allow: true }) !== 'N') return {}
  const [an, ae, ad, cn, ce, cd] = git(['log', '-1', '--format=%an%x1f%ae%x1f%aI%x1f%cn%x1f%ce%x1f%cI', rebased], { cwd: root }).split('\x1f')
  const made = run(['git', 'commit-tree', ...sign, `${rebased}^{tree}`, '-p', `${rebased}^`, '-F', '-'], {
    cwd: root,
    input: `${git(['log', '-1', '--format=%B', rebased], { cwd: root })}\n`,
    env: { ...process.env, GIT_AUTHOR_NAME: an, GIT_AUTHOR_EMAIL: ae, GIT_AUTHOR_DATE: ad, GIT_COMMITTER_NAME: cn, GIT_COMMITTER_EMAIL: ce, GIT_COMMITTER_DATE: cd },
  })
  if (made.status === null) fault(`git commit-tree could not run: ${made.error || made.stderr}`)
  if (made.status !== 0) return { error: `git commit-tree (signing it) failed: ${(made.stderr || '').trim()}` }
  const commit = made.stdout.trim()
  const sent = run(['git', 'push', '--quiet', `--force-with-lease=refs/heads/${pushed.branch}:${rebased}`, pushed.remote, `${commit}:refs/heads/${pushed.branch}`], { cwd: root, env: quiet, timeout: 300000 })
  if (sent.status !== 0) return { error: `git push failed: ${(sent.stderr || sent.error || '').trim()}` }
  fetchBranch(root, pushed)
  return { commit }
}
// CI on the pushed HEAD, from GitHub's own records through gh: every run made for the commit, followed for the
// config's ci.timeout seconds at most, and passed only
// when each concluded success. A run still going then is reported as still running, and `next` names ci again. Each
// run's jobs are read and shown, queued, running or done (P12); a job that ended before a step of ours ran, with no runner, given
// up on or cancelled, is GitHub's failure and never the change's, so its run is rerun once (`gh run rerun --failed`) and the
// verdict stays open, never "CI failed"; the second time it waits for a person (`stuck`), whose own rerun is followed again. A red run stops the next story until a commit of its own fixes it.
// The head followed is HEAD as `push` sent it, or the change's commit in the base once it landed, pushed by the loop
// or by hand (lib.mjs landing). What CI spent is recorded too (AC72): each run's wall, from its start to its last job's
// end, each job's start, end and wall, and whether its compile cache was cold, by its own cache alone (AC99, the
// config's ci.cache): a check job's when its toolchain changed or the lockfile changed a package it held, a package
// job's when its Nix inputs changed, since the base the change left; a run is cold when any of its jobs was.
//
// `since`, given by send, is when it began to follow the head: one look is taken, nothing is waited for, and no run yet is
// no answer until ci.appear seconds have passed since. A failed job's tests are read as soon as it ends, from the reports
// it uploaded, while its run goes on. CI's first run of the change, once it ended, is kept past every later one
// (CI_FIRST): the time the change adds is read from it.
//
// `older`, given by send before it pushes over the head the pull request holds, looks at that head's runs, whatever HEAD
// is: nothing is rerun there, and what its first run measured so far is kept, since the push ends it (D-069).
export const ci = async (_args = [], { since = null, older = false } = {}) => {
  const root = top()
  const cfg = config()
  if (!cfg.ci) refuse('the config names no CI')
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const pushed = readJson(path.join(dir, 'push.json'))
  const at = older ? pushed.head : head(root)
  const tip = (() => {
    if (pushed?.head === at && !pushed.pending) return at
    const from = base(root, cfg)
    const here = isSpec(story) ? specChange(root, cfg)?.id === story : changeOf(root, cfg, from).some((c) => c.story === story)
    // The change is still on the branch: in the base only if pushed by hand, as it is or as the same patches.
    if (here) {
      fetchBase(root, cfg)
      return landedAs(root, cfg, at)
    }
    // None of it left since the base: the story landed, its CI followed at the head that landed.
    return landing(root, cfg, story)?.head || null
  })()
  if (!tip) refuse(`HEAD ${at.slice(0, 12)} is not pushed: run push`)
  // A head pushed as a pull request: its checks are the runs of the head the pull request holds now (the squashed
  // commit, or the one GitHub rebased it to), read from GitHub, and the push record follows that head.
  const viaPr = pushed?.pr && pushed.head === tip ? pushed.pr : null
  let checked = tip
  if (viaPr) {
    const pr = pullOf(root, viaPr.number)
    if (!/^[0-9a-f]{40}$/.test(String(pr?.headRefOid))) fault(`gh names no head of pull request #${viaPr.number}`)
    checked = pr.headRefOid
    if (checked !== pushed.pr_head) {
      // A head the loop did not record is followed only as a rebase of the head it pushed (GitHub's update of the
      // branch): one commit, its patch the same, on a commit the base holds. Anything else pushed to the story's branch
      // was neither gated nor reviewed, and is never followed to a merge.
      fetchBase(root, cfg)
      fetchBranch(root, pushed)
      const parent = githubRebase(root, cfg, pushed, checked)
      if (!parent) refuse(foreignHead(pushed, checked))
      writeJson(path.join(dir, 'push.json'), { ...pushed, pr_head: checked, base: parent })
      roundBegins(root, cfg, story, dir, checked, parent, { rebase: true })
    }
  }
  const before = readJson(path.join(dir, 'ci.json'))
  // The runs rerun for a job that never ran, each with the attempt it was at: a later attempt shows the rerun.
  const reran = before?.head === tip ? (before.reran || []).map((x) => (typeof x === 'object' ? x : { id: x, attempt: null })) : []
  const started = Date.now()
  const bound = cfg.ci.timeout || 3000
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
  // CI's runs alone (ci.workflow), asked of GitHub so: a commit of the base also carries the Mac package's, which
  // nothing waits for and none reruns, more of them each hour it stays the tip.
  const list = (commit = checked) => {
    const done = gh(['run', 'list', '--commit', commit, '--workflow', cfg.ci.workflow, '--json', 'databaseId,name,status,conclusion,url,attempt,createdAt,startedAt,updatedAt', '--limit', '50'], call * 1000)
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
  // A completed run's artifacts, downloaded once for each attempt into the story's records (each a folder named as its job uploaded it),
  // or null when it has none or gh cannot give them: each check and loop job uploads its JUnit reports and machine.
  const artifactsOf = (id, attempt, ended) => {
    const into = path.join(dir, 'ci-artifacts', `${id}-${attempt || 1}${ended ? '' : '-so-far'}`)
    // What a run still going has uploaded grows, so it is asked again.
    if (!ended) fs.rmSync(into, { recursive: true, force: true })
    if (!fs.existsSync(into)) {
      const got = gh(['run', 'download', String(id), '--dir', `${into}.part`], call * 1000)
      if (got.status !== 0) {
        fs.rmSync(`${into}.part`, { recursive: true, force: true })
        return null
      }
      fs.renameSync(`${into}.part`, into)
    }
    return into
  }
  // The reports of one job that failed while its run goes on, downloaded once.
  const artifactOf = (id, attempt, job) => {
    const into = path.join(dir, 'ci-artifacts', `${id}-${attempt || 1}-jobs`)
    const one = path.join(into, artifactName(job))
    if (!fs.existsSync(one) && gh(['run', 'download', String(id), '--name', artifactName(job), '--dir', one], call * 1000).status !== 0) fs.rmSync(one, { recursive: true, force: true })
    return into
  }
  // Waits a poll's length, never so long that the looks after it could pass the bound: whether there is time to look
  // again.
  const wait = (until) => {
    if (since !== null) return false
    const left = (Math.min(until, deadline - 2 * call * 1000) - Date.now()) / 1000
    if (left <= 0) return false
    run(['sleep', String(Math.min(poll, left))])
    return true
  }
  const appear = (since ?? started) + (cfg.ci.appear || 180) * 1000
  let runs = list()
  while (runs.length < (cfg.ci.runs || 1) && Date.now() < appear && wait(appear)) runs = list()
  if (!runs.length && since !== null && Date.now() < appear) return { status: 0, data: null, text: '', story }
  if (!runs.length) fault(`no CI run appeared for ${checked.slice(0, 12)}${viaPr ? ` (pull request #${viaPr.number})` : ''} within ${Math.round((Date.now() - (since ?? started)) / 1000)} s`)
  while (runs.some((r) => r.status !== 'completed') && wait(deadline)) runs = list()
  for (const r of runs) {
    const jobs = jobsOf(r.databaseId)
    const badly = (jobs || []).filter((j) => j.status === 'completed' && !GREEN.has(j.conclusion))
    const never = badly.filter((j) => neverRan(cfg, j))
    // One that never ran is none of the change's, and nor is a job that only says it is missing.
    const spared = never.length ? badly.filter((j) => never.includes(j) || (cfg.ci.sums || []).includes(j.name)) : []
    const artifacts = r.status === 'completed' || (older && jobs?.some((j) => j.status === 'completed')) ? artifactsOf(r.databaseId, r.attempt, r.status === 'completed') : null
    r.jobs = (jobs || []).map((j) => {
      const [started, ended] = [stamp(j.startedAt), j.status === 'completed' ? stamp(j.completedAt) : null]
      const cache = cacheOf(cfg, j)
      const bad = badly.includes(j) && j.conclusion !== 'cancelled' && !spared.includes(j)
      const reports = artifacts || (bad ? artifactOf(r.databaseId, r.attempt, j.name) : null)
      const { tests, machine, compiled } = jobTestsOf(reports, j.name)
      return {
        name: j.name,
        status: j.status,
        conclusion: j.conclusion || null,
        state: jobState(cfg, j),
        started,
        ended,
        wall_seconds: secondsBetween(started, ended),
        cache,
        cold: cache === null ? null : cache === 'cold',
        compiled,
        tests,
        ...(bad ? { failed: reports ? failedTests(root, path.join(reports, artifactName(j.name))) : [] } : {}),
        ...(bad && reports ? { cases: casesOf(root, path.join(reports, artifactName(j.name))).filter((c) => c.failed) } : {}),
        machine,
        runner: machine?.kind || null,
      }
    })
    const ends = r.jobs.map((j) => j.ended).filter(Boolean).sort()
    r.wall_seconds = r.status === 'completed' ? secondsBetween(stamp(r.startedAt) || stamp(r.createdAt), ends.pop() || stamp(r.updatedAt)) : null
    // A run that ended badly only because a job never ran: no verdict on the change.
    r.starved = r.status === 'completed' && r.conclusion !== 'success' && never.length > 0 && spared.length === badly.length
  }
  keepCiFailures(root, dir, checked, runs)
  const running = runs.filter((r) => r.status !== 'completed')
  const starved = runs.filter((r) => r.starved)
  const failed = runs.filter((r) => r.status === 'completed' && r.conclusion !== 'success' && !r.starved)
  // Each starved run rerun once, its failed jobs alone; a run that starves again on a later attempt waits for a
  // person, and one whose rerun has not shown yet (its attempt unchanged) is only waited for.
  const again = []
  const pending = []
  for (const r of older ? [] : starved) {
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
  // What failed, each job by its name with its failed tests, which the next gate runs.
  const broken = failedJobs({ runs })
  const why = failed.map((r) => {
    const jobs = r.jobs.filter((j) => j.failed).map(jobText)
    return `${r.name} ${r.conclusion} (${r.url})${jobs.length ? `: ${jobs.join('; ')}` : ''}`
  })
  const noRunners = starved.flatMap((r) => r.jobs.filter((j) => NEVER.includes(j.state)).map((j) => `${r.name} / ${j.name}${j.state === NO_RUNNER ? ' (no runner)' : ''}`))
  // A red run stacked on another story's pushed head whose same jobs failed there is that run's, not this one's
  // (AC94): the verdict waits for the base's CI to pass again at a commit that holds this head, and the record follows
  // this head all the while.
  const left = failed.length ? (pushed?.head === tip ? pushed.base : leftOf(root, story, tip)) : null
  const inherited = left ? inheritedRed(root, story, left, failed, list, jobsOf) : null
  let passedAt = null
  if (inherited) {
    fetchBase(root, cfg)
    const top = git(['rev-parse', '--verify', '-q', `${cfg.base}^{commit}`], { cwd: root, allow: true })
    // A pull request's head never reaches the base (D-026): the base passing past the head it was stacked on is the
    // verdict, and `land` finds the branch behind and has GitHub rebase it, its checks then followed again.
    const under = viaPr ? left : tip
    const holds = top && top !== under && run(['git', 'merge-base', '--is-ancestor', under, top], { cwd: root }).status === 0
    const there = holds ? list(top) : []
    if (there.length && there.every((r) => r.status === 'completed' && r.conclusion === 'success')) passedAt = top
  }
  // A red run is a verdict as soon as it ends, whatever else still runs; a run still going, or one rerun for a job
  // that never ran, leaves the verdict open.
  // A pull request's red that was another's, the base passed past it since, is no pass: its own head never ran on the
  // fixed base, so `land` has GitHub rebase it there and ci follows the new head (`update`).
  const update = Boolean(viaPr && inherited && passedAt)
  const ok = failed.length ? (inherited ? (passedAt && !update ? true : null) : false) : running.length || starved.length ? null : true
  const open = ok !== null
    ? null
    : update
      ? `failed as at ${inherited.head.slice(0, 12)}, ${inherited.by}'s head (${inherited.jobs.join(', ')} failed there too), and ${cfg.base}'s CI has passed since at ${passedAt.slice(0, 12)}: run land, which has GitHub rebase pull request #${viaPr.number} onto it, then ci follows its new head`
    : inherited
      ? `failed as at ${inherited.head.slice(0, 12)}, ${inherited.by}'s pushed head (${inherited.jobs.join(', ')} failed there too): ${inherited.by}'s run to answer, not this one's; waiting for the base's CI to pass again at a commit that holds ${tip.slice(0, 12)}: run ci again`
      : starved.length
      ? again.length
        ? `${noRunners.join(', ')} never ran, again after a rerun, which is GitHub's failure and none of the change's: wait, or ask for it by hand (${again.map((r) => `gh run rerun ${r.databaseId} --failed`).join('; ')}), then run ci again`
        : pending.length
          ? `${noRunners.join(', ')} never ran; its run was rerun once, its new attempt not shown yet: run ci again`
          : `${noRunners.join(', ')} never ran, so its run was rerun once: run ci again`
      : `still running after ${Math.round((Date.now() - started) / 1000)} s: run ci again`
  // The run's compile cache: cold when any job's was, warm when every job that read one found it, unknown when none did.
  const known = runs.flatMap((r) => r.jobs).filter((j) => j.cold !== null)
  const cache = { cold: known.length ? known.some((j) => j.cold) : null }
  // Each head of the story CI ran red on is kept past the fix that follows it (AC93): the report names them.
  const red = [...new Set([...(before?.red || []), ...(before && before.head !== tip && before.ok === false ? [before.head] : [])])]
  const record = {
    head: tip,
    ...(viaPr ? { checked, pr: viaPr.number } : {}),
    ok,
    running: running.length > 0 || starved.length > 0,
    open,
    starved: noRunners,
    ...(ok === null && again.length && !running.length && !pending.length ? { stuck: open.replace('run ci again', 'send again') } : {}),
    reran,
    why,
    failed: [...new Set(broken.flatMap((j) => j.failed))].sort(),
    red,
    ...(inherited ? { inherited, passed_at: passedAt } : {}),
    ...(update ? { update } : {}),
    cache,
    runs,
    at: now(),
  }
  for (const j of runs.flatMap((r) => r.jobs)) delete j.cases
  writeJson(path.join(dir, 'ci.json'), record)
  const first = readJson(path.join(dir, CI_FIRST))
  const measured = (rs) => rs.some((r) => r.jobs.some((j) => j.tests?.length))
  const better = !first || (older && first.head === checked) || (first.ended !== false && !measured(first.runs) && measured(runs))
  const ended = !running.length && !starved.length
  if ((ended || older) && better) writeJson(path.join(dir, CI_FIRST), { head: checked, ended, runs, at: now() })
  const verdict =
    ok === true ? `passed${passedAt ? ` at ${passedAt.slice(0, 12)}, the base's head, past ${inherited.by}'s red at ${inherited.head.slice(0, 12)}` : ''}` : ok === false ? 'failed' : open
  const text = [
    `CI at ${tip.slice(0, 12)}${viaPr ? ` (pull request #${viaPr.number} at ${checked.slice(0, 12)})` : ''}: ${verdict}`,
    ...runs.flatMap((r) => [
      `  ${r.name}: ${r.conclusion || r.status} ${r.url}${r.wall_seconds !== null ? `, ${r.wall_seconds} s` : ''}${runCacheText(r)}`,
      ...r.jobs.map((j) => `    ${j.name}: ${j.state}${j.wall_seconds !== null ? `, ${j.wall_seconds} s` : ''}${j.cache ? `, cache ${j.cache}` : ''}${j.compiled === null ? '' : `, ${j.compiled} dependencies compiled`}`),
    ]),
  ].join('\n')
  return { status: ok === false ? 1 : 0, data: record, text, story, fields: { commit: tip, ok, running: record.running } }
}

// The tests that failed in CI, kept against the same job's later pass at the same head, asked for again by hand (or, for one
// that never ran beside it, by this step).
const keepCiFailures = (root, dir, checked, runs) => {
  for (const r of runs) {
    const run = `run ${r.databaseId} ${r.attempt || 1}`
    const green = r.jobs.filter((j) => j.conclusion === 'success').map((j) => j.name)
    const failed = r.jobs.flatMap((j) => (j.cases || []).map((c) => ({ ...c, job: j.name })))
    keepFailures(root, dir, { tree: treeOf(root, checked), where: 'CI', run, failed, passed: (x) => Boolean(x.job) && green.includes(x.job) })
  }
}

// A CI job's tests as its artifact holds them: `junit-<its name>`, every run of characters but letters and
// digits a `-`, as ci.yml names it. Each workspace test's wall from cargo.xml (its binary and name), each loop test
// file's from loop.xml (the sum of its tests', which run one after another), the machine it ran on, and the dependencies
// its phases compiled (phases.tsv), none when its compile cache held all it needs. CI gives no
// per-test CPU worth comparing; its walls are set only against runs of the same runner kind. Nulls when the job
// uploaded none.
const artifactName = (job) => `junit-${String(job).replace(/[^A-Za-z0-9]+/g, '-').replace(/^-|-$/g, '')}`
const jobTestsOf = (artifacts, job) => {
  const at = artifacts && path.join(artifacts, artifactName(job))
  if (!at || !fs.existsSync(at)) return { tests: null, machine: null, compiled: null }
  const tests = junitCases(path.join(at, 'cargo.xml')).map((c) => ({ suite: 'cargo', name: `${c.classname} ${c.name}`, seconds: c.seconds }))
  const files = new Map()
  for (const c of junitCases(path.join(at, 'loop.xml'))) {
    const file = path.basename(c.file || 'unknown')
    files.set(file, Math.round(((files.get(file) || 0) + (c.seconds || 0)) * 1000) / 1000)
  }
  tests.push(...[...files].map(([name, seconds]) => ({ suite: 'loop', name, seconds })))
  const counts = phasesOf(at, 0)?.compiled
  return { tests, machine: readJson(path.join(at, 'machine.json')) || null, compiled: counts ? Object.values(counts).reduce((a, b) => a + b, 0) : null }
}

// A time GitHub gives, or null: an unset one (a job not ended reads 0001-01-01) is none.
const stamp = (s) => {
  const t = Date.parse(s || '')
  return Number.isFinite(t) && t > Date.parse('2000-01-01T00:00:00Z') ? new Date(t).toISOString() : null
}
const secondsBetween = (a, b) => (a && b ? Math.max(0, Math.round((Date.parse(b) - Date.parse(a)) / 100) / 10) : null)

// The base a change left, `tip` holding it: the parent of the story's first commit `tip` holds. Null when none is.
const leftOf = (root, story, tip) => {
  const shas = storyCommits(root, story, tip)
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
  const by = storyOf(root, left)
  if (!by || by === story) return null
  const ours = [...new Set(failed.flatMap((r) => failingJobs(r, r.jobs.filter((j) => !NEVER.includes(j.state)))))]
  const theirs = new Set(
    list(left)
      .filter((r) => r.status === 'completed' && r.conclusion !== 'success')
      .flatMap((r) => failingJobs(r, jobsOf(r.databaseId))),
  )
  return ours.length && ours.every((n) => theirs.has(n)) ? { head: left, by, jobs: ours } : null
}

// A run's cache as the ci step shows it: cold in the jobs named, else partial in those, else warm, or nothing when no
// job's is known.
const runCacheText = (r) => {
  const known = r.jobs.filter((j) => j.cache)
  if (!known.length) return ''
  const named = (kind) => known.filter((j) => j.cache === kind).map((j) => j.name)
  if (named('cold').length) return `, cache cold in ${named('cold').join(', ')}`
  return named('partial').length ? `, cache partial in ${named('partial').join(', ')}` : ', cache warm'
}

// What a job's compile cache restored, read from the job's own steps, never predicted (ST80): CI's check jobs run, after
// rust-cache's restore, one of three steps the config's ci.cacheStep names (`compile cache: warm|partial|cold`), the
// others skipped: warm on an exact hit (its cache-hit output), partial when a previous cache came back under a new key
// (the target directory restored without it), cold when nothing did. Null for a job with no such step: the package
// jobs read Cachix, which says nothing of the kind, and the loop's jobs compile nothing.
const cacheOf = (cfg, j) => {
  const re = new RegExp(cfg.ci?.cacheStep || '^compile cache: (warm|partial|cold)$')
  const ran = (j.steps || []).map((s) => String(s.name || '').match(re)).find((m, i) => m && j.steps[i].conclusion === 'success')
  return ran ? ran[1] : null
}

// A job's state as the ci step shows it: queued (waiting for a runner), running, done with its conclusion, or not run,
// for want of a runner or as GitHub set it up. One that never ran ended before a step of ours began: GitHub's own steps (the
// config's ci.setUp) are none of ours.
const NO_RUNNER = 'not run: no runner'
const NEVER = [NO_RUNNER, 'not run: ended before its first step']
const neverRan = (cfg, j) =>
  j.status === 'completed' && !GREEN.has(j.conclusion) && !(j.steps || []).some((s) => !new RegExp(cfg.ci.setUp).test(s.name) && ['in_progress', 'completed'].includes(s.status) && s.conclusion !== 'skipped')
const jobState = (cfg, j) =>
  neverRan(cfg, j) ? NEVER[(j.steps || []).length ? 1 : 0] : j.status === 'completed' ? `done ${j.conclusion || ''}`.trim() : j.status === 'in_progress' ? 'running' : 'queued'

export { git }
