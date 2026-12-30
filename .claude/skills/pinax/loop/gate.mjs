// gate.mjs: the gate, once per commit. It asks first where the base is:
// a HEAD still to be sent that does not hold its tip is refused before anything runs, and so is a change whose decision
// record takes a number the base holds. Then, on a clean tree: the formatter
// changes nothing; a check with something to build or test has its turn on the machine (turns.mjs); the quick check passes (scripts/dev check --no-browser: clippy, the conformance checks and every test of
// the workspace that opens no browser), each failed check named with what it found, read from its own report, and what it
// spent recorded (its wall, and each phase's wall and own CPU, set against the same phase in the base's last gated build
// measured alike); the tests the story adds or changes pass, with those that failed at the last gate and in CI; the size
// is measured, the story is marked done in its epic (as the epic reader gives it at HEAD), and every test path changed
// since the red commit is listed, fixtures and the harness named as such. The whole suites, those of the done check too,
// are CI's, on the head that lands (D-069). A record per tree, which every later step reads: `push` sends only a HEAD whose
// gate passed (push.mjs), `ci` watches what CI makes of it (ci.mjs), and `land` merges it (land.mjs).
import fs from 'node:fs'
import path from 'node:path'
import { epicProblems } from './epic-problems.mjs'
import {
  allRecords,
  base,
  blobAt,
  changeOf,
  classOf,
  config,
  correctedWhy,
  currentStory,
  declarationTable,
  dirty,
  fetchBase,
  gatesOf,
  git,
  head,
  isLoopRead,
  isSpec,
  junitCases,
  junitFailures,
  launch,
  loopInfo,
  measure,
  now,
  oldShape,
  readBrief,
  readJson,
  recordFile,
  recordsOf,
  redHeadIn,
  refuse,
  saidOf,
  sameChange,
  sharedDir,
  testsCommitOf,
  testsOnly,
  top,
  treeOf,
  unprovenFixes,
  unprovenOf,
  unprovenWhy,
  writeJson,
} from './lib.mjs'
import { keepFailures } from './now-and-then.mjs'
import { LOOP_CHECK, QUICK, loudIn, noisyIn, powerStateOf, sameConditions } from './records.mjs'
import { dueBriefs, gapText, glossaryGap } from './review-brief.mjs'
import { behind, fixBase, reviewRecords, testsFindings } from './review-state.mjs'
import { SAID, casesOf, failedTests, keepSaid } from './test-reports.mjs'
import { takeTurn } from './turns.mjs'

export const gate = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  // A change to the specs alone has no brief: no done check, no red, no story to mark done.
  const spec = isSpec(story)
  const said = spec ? { done_commands: [], story: { size: null } } : readBrief(dir)
  if (!said) refuse(`no brief of ${story}: run brief first`)
  const from = base(root, cfg)
  const mine = changeOf(root, cfg, from, story)
  // Asked first, whatever the tree holds. A refactor may have no test to add, and a story that reshapes the tests alone may
  // say in its first commit that it is done.
  if (!spec && (!mine.length || !(said.story.refactor || testsCommitOf(cfg, mine).tests || testsOnly(cfg, mine, said.epic_path)))) {
    refuse(`the tests of ${story} are not committed yet, so nothing is gated: ${mine.length ? `its first commit, ${mine[0].sha.slice(0, 12)}, holds more than tests` : 'commit them alone, with the Story: trailer'}`)
  }
  const changed = dirty(root)
  if (changed.length) refuse(`the tree is not clean, so nothing is gated: commit or remove ${changed.join(', ')}`)
  const tip = head(root)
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

  // A change no Rust phase reads builds and tests nothing worth a turn. What the check asks (touches.mjs) of the same change.
  const changedFiles = git(['diff', '--no-renames', '--name-only', '-z', `${cfg.base}...HEAD`], { cwd: root }).split('\0').filter(Boolean)
  const turn = classOf(cfg, changedFiles) === 'all' ? await takeTurn(cfg, `${story} in ${root}`) : { waited: null, release: () => {} }
  const { waited } = turn
  if (!turn.release) {
    // No record: this tree was never judged.
    const text = `gate at ${tip.slice(0, 12)}: not run: no turn was free in ${waited.seconds} s, as many checks running as this machine has turns for: ask the gate again`
    return { status: 2, data: { commit: tip, story, ok: false, no_turn: true, waited }, text, story, fields: { commit: tip, ok: false, no_turn: true, waited } }
  }
  const since = Date.now()
  // The check writes the JUnit reports of the tests it runs into the config's folder (checkReports), where the failures
  // are named from.
  const reports = path.join(root, cfg.checkReports.dir)
  let check
  try {
    check = launch(root, cfg, [...cfg.commands.check, ...cfg.commands.quick, ...cfg.checkReports.args.map((a) => a.replaceAll('{dir}', cfg.checkReports.dir))])
  } finally {
    turn.release()
  }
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
    return { status: ran.status, printed: `${ran.stdout}\n${ran.stderr}`, failed: failedTests(root, at), ran: failedTests(root, at, 0, { all: true }), cases: casesOf(root, at) }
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
  const checked = casesOf(root, reports, since)
  for (const [run, cases] of [['check', checked], ['tests', part?.cases || []]]) {
    const passed = (x) => cases.some((c) => !c.failed && c.path === x.path && c.name === x.name)
    keepFailures(root, dir, { tree: treeOf(root, tip), where: 'a gate', run: `${run} ${since}`, failed: cases.filter((c) => c.failed), passed })
  }

  const heard = keepSaid(dir, `gate at ${tip.slice(0, 12)}, ${now()}`, [{ cases: checked }, ...(part ? [part] : [])])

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
    // When it waited for its turn, no part of what the check took.
    ...(waited ? { waited } : {}),
    suite,
    size,
    tests_changed,
    glossary_gap,
    dependencies_added,
    ...(epics ? { epic_problems: { added: epics.added, standing: epics.standing } } : {}),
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
    ...(heard ? [`  what each test that failed said and printed: ${path.relative(root, path.join(dir, SAID))}, its last part`] : []),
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
    ...(mine.some((c) => (c.hand || c.files).some((f) => isLoopRead(cfg, f.path))) ? ["  the loop's own suite, whose paths the change touches, was left out but for the files run by name: CI runs it"] : []),
    ...(waited ? [`  waited ${waited.seconds} s for a turn`] : []),
    `  the check, no browser opened: ${suite.wall_seconds} s wall`,
    `  its phases: ${suite.phases ? suite.phases.map((p) => `${p.name} ${p.seconds} s wall${p.cpu === null ? '' : `, ${p.cpu} CPU s`}`).join('; ') : `not recorded: the check wrote no ${cfg.checkReports.dir}/phases.tsv`}`,
    ...(suite.phases ? measuredText(suite) : []),
    ...speedText(suite),
    ...(suite.grew?.length ? [`  phases grown past ${Math.round(timeCfg(cfg).threshold * 100)}% of ${suite.against}'s own CPU: ${suite.grew.map((g) => `${g.name} ${g.cpu} CPU s (was ${g.before} CPU s)`).join(', ')}`] : []),
    ...(briefed.length ? ['', `${briefed.length > 1 ? 'reviewers' : 'reviewer'} due, ${briefed.length > 1 ? 'their briefs' : 'its brief'} written, which send starts:`, ...briefed] : []),
  ].join('\n')
  return { status: ok ? 0 : 1, data: record, text, story, fields: { commit: tip, tree: record.tree, ok, suite, ...(waited ? { waited } : {}) } }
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
export const phasesOf = (dir, since) => {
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
// A check that runs no Rust phase (scripts/dev check on the loop config's documents, its loop's own files, or both and
// no other) runs no tests: it is set only against one of the same class, and one that ran them never against it, whose
// clippy and tests would have nothing to grow from. Its class is read from its phases: the tests ran (every check), or
// the loop's tests' check ran (the loop's own files, with documents or none: the same phases, but for the checks that
// read documents only, and a phase the other has not is set against nothing), or neither (documents alone).
const classOfPhases = (phases) => (phases.some((p) => p.name === 'tests' || p.name === QUICK) ? 'all' : phases.some((p) => p.name === LOOP_CHECK) ? 'loop' : 'documents')
const comparable = (r, rust, kind, machine) =>
  [...(Array.isArray(r.suite) ? r.suite : [])]
    .reverse()
    .find((x) => Array.isArray(x?.phases) && !noisyIn(x) && sameConditions(x.machine, machine) && x.warm === true && x.rust === rust && classOfPhases(x.phases) === kind) || null

// The base's last gated build: the latest landed story but this one whose report keeps its full check's phases
// measured warm on this machine in the power state `machine` says, doing the same kind of work (a build measured cold, noisy, on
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
// growth (`apart`, named, never flagged). A run measured cold, noisy, or with no count of what it compiled, is set
// against nothing.
const phasesAgainst = (root, cfg, story, from, reports, since, machine) => {
  const read = phasesOf(reports, since)
  if (!read) return { phases: null }
  const { phases, compiled, crates } = read
  const warm = compiled ? Object.values(compiled).every((n) => n === 0) : null
  const rust = crates ? Object.values(crates).some((n) => n > 0) : null
  const own = { phases, checkout: root, warm, rust, compiled, crates }
  const none = { ...own, against: null, before: null, grew: [], apart: [] }
  if (warm !== true || rust === null || noisyIn({ machine, phases })) return none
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

// The test suites' speed as this run of the check measured it: the machine it ran on (machine.json, which the check writes before any phase), whether it ran noisy (a load past the machine's cores as
// the check began or as its tests ended: kept, and set against nothing), and each suite (the workspace's, `cargo`, and the loop's) with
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
  const noisy = machine && Number.isFinite(machine.cores) && Number.isFinite(machine.load) ? noisyIn({ machine, phases }) : null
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
  if (suite.noisy) lines.push(`  noisy: ${loudIn(suite).map((x) => `a load of ${x.load} when ${x.when}`).join(' and ')}, past the machine's ${m.cores} cores: kept, set against nothing, and no flag`)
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
  // The line that says it is noisy says it is set against nothing.
  if (suite.noisy) return []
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
