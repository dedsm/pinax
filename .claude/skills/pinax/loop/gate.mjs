// gate.mjs: the gate, once per commit, and what a pull request and a landing ask of it. On a clean tree: the formatter
// changes nothing, the full check passes, each failed check named with what
// it found, read from its own report, and what it spent recorded (its CPU seconds and wall time, with the machine's
// load, and each phase's wall, set against the same phase in the base's last gated build measured alike: in this
// checkout, warm, under a load within the config's bound), each command of the done check exits 0 (the full check run once, and a test command whose every file the
// check's own JUnit reports name counted from it, P35), the size is measured, the story is marked done in its epic (as the epic reader gives it at HEAD), and every test path changed since the red commit is listed, fixtures and the harness named as such. A
// record per commit, which `ready` reads with the review records: `push` sends only a HEAD whose ready record names
// its gate record and a settled review, squashed into one commit and opened as a pull request, `ci` watches what CI
// makes of it, and `land` merges it.
import fs from 'node:fs'
import path from 'node:path'
import { sameCheckout } from './records.mjs'
import { dueBriefs, fixBase, gapText, glossaryGap, reviewRecords, state } from './brief.mjs'
import {
  allRecords,
  blobAt,
  base,
  changeOf,
  commitPatch,
  classOf,
  commits,
  config,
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
  landedAs,
  landing,
  launch,
  loopInfo,
  matches,
  measure,
  junitFailures,
  junitNames,
  junitCases,
  now,
  ownPatch,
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
  sharedDir,
  specChange,
  storyCommits,
  oldShape,
  storyOf,
  unprovenOf,
  unprovenWhy,
  top,
  writeJson,
} from './lib.mjs'

// The reports a whole check writes of the suites the change calls: the workspace's, unless it is of documents or of the
// loop's own files alone, which no Rust phase reads; and the loop's, when it touches the loop's paths.
const suitesOf = (cfg, mine) => {
  const files = [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))]
  return [...(classOf(cfg, files) === 'all' ? ['cargo.xml'] : []), ...(files.some((p) => matches(cfg.loopPaths || [], p) && !matches(cfg.generated || [], p)) ? ['loop.xml'] : [])]
}
const wroteReport = (reports, name, since) => {
  const file = path.join(reports, name)
  return fs.existsSync(file) && fs.statSync(file).mtimeMs >= since - 1000
}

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
  // The whole suites run at the story's first gate and at the one ready asks for, on the tree that is pushed; a gate
  // between them runs what the story adds or changes and what failed last (D-062). A change to the specs alone has no
  // suite of its own to leave out.
  const before = gatesOf(dir)
  const whole = spec || !before.some((g) => g.full !== false) || state(root, cfg, story, { gate: { ok: true, full: false } }).step === 'gate'

  const fmt = launch(root, cfg, cfg.commands.fmt)
  const touched = dirty(root)
  if (fmt.status !== 0) why.push(`the formatter exited ${fmt.status}`)
  if (touched.length) why.push(`the formatter changed ${touched.join(', ')}: commit what it wrote, then gate again`)

  const since = Date.now()
  // The full check writes the JUnit reports of the tests it runs into the config's folder (checkReports), where the
  // failures are named from and the done check reads what it ran.
  const reports = path.join(root, cfg.checkReports.dir)
  const full = `${cfg.launcher} ${cfg.commands.check.join(' ')}`
  const tests = `${cfg.launcher} ${cfg.commands.test.join(' ')} `
  // A done command that is the full check with the flake's checks is that check run with them: the one run is the
  // gate's, and no second run of the whole check follows it. The flake's checks end that run, which fails when they do.
  const withFlake = `${full} ${cfg.commands.nix.join(' ')}`
  const flake = whole && (said.done_commands || []).includes(withFlake)
  const checkArgs = [...cfg.commands.check, ...(whole ? [] : cfg.commands.noTests), ...cfg.checkReports.args.map((a) => a.replaceAll('{dir}', cfg.checkReports.dir)), ...(flake ? cfg.commands.nix : [])]
  const check = launch(root, cfg, checkArgs)
  // What the full check took, measured as it runs, so no one times the suite by hand: its wall, and each phase's wall
  // and own CPU as the check wrote them. The machine's CPU and load are no measure of the change (ST80).
  const suite = { wall_seconds: Math.round(Date.now() - since) / 1000, ...phasesAgainst(root, cfg, story, from, reports, since) }
  if (whole) Object.assign(suite, speedOf(reports, since, suite.phases))
  const late = lateOf(suite.phases)
  if (late) suite.late = { seconds: late.seconds, cpu: late.cpu }
  const checks = checksOf(root)
  if (check.status !== 0) {
    const failed = junitFailures(reports, since, { checks })
    const part = partFailed(check, failed)
    why.push(...saidOf(failed), ...(part ? [part] : failed.length ? [] : [`the full check failed (exit ${check.status})`]))
  }
  // A failure ends every part of the check still running, and a suite writes its report whole or not at all: a failed
  // check that left a suite the change calls without its report ran no whole suites, and the next gate runs them again.
  const ranWhole = whole && (check.status === 0 || suitesOf(cfg, mine).every((name) => wroteReport(reports, name, since)))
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
    return { status: ran.status, failed: failedTests(root, at, 0) }
  }
  const paths = whole ? null : partOf(root, cfg, mine, before.at(-1)?.failed || [])
  const part = paths?.length ? runTests(paths, 'the tests of the story') : null
  // One that ended early names what it saw fail beside what failed before it, which it may not have run.
  const failed = whole ? [...new Set([...failedTests(root, reports, since), ...(ranWhole ? [] : before.at(-1)?.failed || [])])] : part ? (part.status !== 0 && !part.failed.length ? before.at(-1)?.failed || [] : part.failed) : []

  // What the check's own reports of this run name, read once: a done command whose every test file they name was run
  // and passed by the check at this commit, and is counted from it (P35).
  const checked = check.status === 0 ? junitNames(reports, since) : null
  const done = []
  // The done check is the whole suites' or a test of the story: a gate between runs it no more than those.
  for (const command of whole ? said.done_commands || [] : []) {
    if (command === full) {
      done.push({ command, exit: check.status, reused: true })
      continue
    }
    if (command === withFlake) {
      done.push({ command, exit: check.status, reused: true })
      if (check.status !== 0) why.push(`the done check's \`${command}\` exited ${check.status}`)
      continue
    }
    const files = checked && command.startsWith(tests) ? testFilesOf(root, command.slice(tests.length).split(' ')) : null
    if (files && files.length && files.every((f) => namedIn(root, cfg, checked, f))) {
      done.push({ command, exit: check.status, reused: true, files })
      continue
    }
    const none = files ? files.filter((f) => ranNone(root, cfg, checked, f)) : []
    if (none.length) {
      done.push({ command, exit: null, files })
      why.push(`the done check's \`${command}\` names ${none.join(', ')}, of which the full check ran no test`)
      continue
    }
    const said = `the done check's \`${command}\``
    if (command.startsWith(tests)) {
      done.push({ command, exit: runTests(command.slice(tests.length).split(' '), said).status })
      continue
    }
    const ran = launch(root, cfg, command.split(' ').slice(1))
    done.push({ command, exit: ran.status })
    if (ran.status !== 0) why.push(`${said} exited ${ran.status}`)
  }

  // A story that reshapes the tests alone has no red: the full suite passing here is its proof.
  const only = !spec && testsOnly(cfg, mine, said.epic_path)
  // After a red CI run, the story up to its red head and the fix since the base HEAD left: another lane's commits a
  // rebase put between them are not the story's (AC93).
  const redAt = spec ? null : redHeadIn(dir, mine, tip, root)
  const size = redAt ? sizeOf(measure(root, cfg, from, said.story.size, { testsOnly: only, to: redAt }), measure(root, cfg, fixBase(root, cfg, redAt) || redAt, said.story.size, { testsOnly: only })) : measure(root, cfg, from, said.story.size, { testsOnly: only })
  const testsCommit = testsCommitOf(cfg, mine, dir, (sha) => ownPatch(root, from, sha))
  const red = testsCommit && !only ? testsCommit.red : null
  // A refactor (its Refactor field) has no red when its tests commit, if it has one, held tests that passed on the code
  // as it was (red's record says so); a failing one made it red as any story.
  const refactor = !spec && said.story.refactor ? said.story.refactor : null
  const noRed = refactor && (!testsCommit?.tests || red?.refactor)
  if (!spec && !only && !noRed && (!red || !red.ok)) why.push('the tests commit is not proven red')
  const unproven = spec || only || noRed ? null : unprovenOf(mine, testsCommit)
  if (unproven) why.push(unprovenWhy(unproven, testsCommit))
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
  why.push(...decisionClashes(root, cfg, from))
  // A change to the specs alone leaves every epic as readable as its base had it (AC124f).
  const epics = spec ? epicProblems(root, cfg, from) : null
  if (epics) why.push(...epics.refused)

  // A change to the loop's paths runs the loop's tests in the check (scripts/check.d/loop): a passing check that wrote no
  // loop.xml skipped them, which stands only when no loop path changed.
  if (whole && check.status === 0) {
    // A file generated from elsewhere (the declaration's table) is no change of the loop (P54).
    const touched = [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))].filter((p) => matches(cfg.loopPaths || [], p) && !matches(cfg.generated || [], p)).sort()
    if (touched.length && !wroteReport(reports, 'loop.xml', since)) {
      why.push(`the full check ran none of the loop's tests (it wrote no ${cfg.checkReports.dir}/loop.xml), and the change touches the loop's paths: ${touched.join(', ')}: run them in it`)
    }
  }

  const ok = why.length === 0
  const record = {
    commit: tip,
    tree: treeOf(root, tip),
    story,
    ok,
    why,
    // Whether the whole suites ran; when not, the tests that did; and the tests that failed, which the next gate runs.
    full: ranWhole,
    ...(whole ? {} : { tests: paths }),
    failed,
    fmt: { exit: fmt.status, changed: touched },
    check: { exit: check.status, flake, tail: `${check.stdout}\n${check.stderr}`.trim().split('\n').slice(-15) },
    suite: whole ? suite : null,
    done,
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
  // Gated again on a tree whose gate ran the whole suites: that one's record is kept in this one's, the whole run made
  // and measured.
  const over = ranWhole ? null : before.filter((g) => g.full !== false && g.tree === record.tree).pop()
  if (over) record.whole = over
  writeJson(recordFile(dir, 'gate', root, tip), record)
  // A passing gate writes the briefs of the reviewers then due, which `next` names, and says how to start each: the build
  // starts them in one message, with no call of `review brief` between.
  const briefed = ok ? dueBriefs(root, cfg, story) : []
  const text = [
    `gate at ${tip.slice(0, 12)}: ${ok ? 'passed' : 'failed'}`,
    ...why.map((w) => `  - ${w}`),
    ...(only ? ['  the story changes the tests alone: no red, its test lines measured as its code'] : []),
    ...(kept.grown.length ? [`  black-box test files a refactor added lines to, removing none: ${kept.grown.join(', ')}: for the reviewer, each a test of the fix the swap makes`] : []),
    ...(noRed ? [`  a refactor with no red: ${testsCommit?.tests ? 'its tests passed on the code as it was' : 'it has no tests commit'}; it keeps every black-box test and golden it did not add`] : []),
    `  size: ${size.lines} lines, code and tests together (${size.deleted} deleted)`,
    `  test paths changed since the red commit: ${tests_changed.join(', ') || 'none'}`,
    `  published files changed, the glossary unchanged: ${gapText(glossary_gap) || 'none'}${glossary_gap.length ? ': a fact for the reviewer, never a refusal; say in the glossary what changes, if a published word does (AGENTS.md rule 7)' : ''}`,
    `  dependencies added: ${dependencies_added.join(', ') || 'none'}${dependencies_added.length ? ': a fact for the general reviewer, who judges whether one the workspace already has does the job (AGENTS.md rule 10)' : ''}`,
    ...(epics?.standing.length ? [`  problems the epics already had with the base, which refuse nothing here: ${epics.standing.join('; ')}`] : []),
    ...(whole ? [] : [`  not the whole suites: formatting, clippy, the conformance checks and ${paths.join(', ') || 'no test, the story changing none'}`]),
    `  the ${whole ? 'full ' : ''}check${flake ? " with the flake's checks" : ''}: ${suite.wall_seconds} s wall${late ? `, ${late.seconds} s of it (${late.cpu ?? '?'} CPU s) the tests run again with late answers, ${round1(suite.wall_seconds - late.seconds)} s without them` : ''}`,
    `  its phases: ${suite.phases ? suite.phases.map((p) => `${p.name} ${p.seconds} s wall${p.cpu === null ? '' : `, ${p.cpu} CPU s`}`).join('; ') : `not recorded: the check wrote no ${cfg.checkReports.dir}/phases.tsv`}`,
    ...(whole && suite.phases ? measuredText(suite) : []),
    ...(whole ? speedText(suite) : []),
    ...(suite.grew?.length ? [`  phases grown past ${Math.round(timeCfg(cfg).threshold * 100)}% of ${suite.against}'s own CPU: ${suite.grew.map((g) => `${g.name} ${g.cpu} CPU s (was ${g.before} CPU s)`).join(', ')}`] : []),
    ...(briefed.length ? ['', `reviewers due, their briefs written (start ${briefed.length > 1 ? 'them in one message' : 'it'}, then review record):`, ...briefed] : []),
  ].join('\n')
  return { status: ok ? 0 : 1, data: record, text, story, fields: { commit: tip, tree: record.tree, ok, full_check: ranWhole, ...(whole ? { suite } : {}) } }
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
// The tests a run's reports say failed, each as scripts/dev test takes it: a loop test's file, a black-box test in its
// file, a crate's test file, or the crate.
const failedTests = (root, dir, since) => {
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => n.endsWith('.xml') && fs.statSync(path.join(dir, n)).mtimeMs + 1000 >= since)
  } catch {
    return []
  }
  const there = (p) => fs.existsSync(path.join(root, p))
  const pathOf = (c) => {
    if (c.file) return path.relative(root, path.resolve(root, c.file))
    const [pkg, target] = c.classname.split('::')
    const crate = crateOf(root, pkg)
    if (crate && crate !== 'tests') return target && there(`${crate}/tests/${target}.rs`) ? `${crate}/tests/${target}.rs` : crate
    const [file, ...rest] = c.name.replace(/^r#/, '').split('::')
    return rest.length ? `tests/tests/${file}.rs::${rest.join('::')}` : null
  }
  const failed = names.flatMap((n) => junitCases(path.join(dir, n))).filter((c) => c.failed)
  return [...new Set(failed.map(pathOf).filter((p) => p && there(p.split('::')[0])))].sort()
}
// What a gate between runs of the tests: each test file the story adds or changes that HEAD still holds, each crate a
// changed source of which holds unit tests, and the tests that failed last, each by name.
const partOf = (root, cfg, mine, failed) => {
  const tests = new RegExp(cfg.red.tests)
  const there = (p) => fs.existsSync(path.join(root, p))
  const changed = [...new Set(mine.flatMap((c) => (c.hand || c.files).map((f) => f.path)))].filter(there)
  const units = changed
    .filter((p) => !tests.test(p) && /^(?:crates\/[^/]+|tools\/[^/]+|xtask)\/.+\.rs$/.test(p) && /#\[(?:\w+::)?(?:test|rstest)\b|\bproptest!/.test(fs.readFileSync(path.join(root, p), 'utf8')))
    .map((p) => /^(?:crates\/[^/]+|tools\/[^/]+|xtask)/.exec(p)[0])
  const whole = [...new Set([...changed.filter((p) => tests.test(p)), ...units])]
  return [...whole, ...failed.filter((p) => there(p.split('::')[0]) && !whole.includes(p))].sort()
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
// lanes that took the same number find it at their gate, the base fetched first, never after a rebase. The config's
// `decisions` is the records' path, its first group the number.
const decisionClashes = (root, cfg, from) => {
  if (!cfg.decisions) return []
  const re = new RegExp(cfg.decisions)
  const numberOf = (p) => Number(p.match(re)[1])
  const ours = [...new Set(changeOf(root, cfg, from).flatMap((c) => c.files).filter((f) => f.status !== 'D' && re.test(f.path)).map((f) => f.path))]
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
// other program's work, so another lane's load never raises it (ST80).
const timeCfg = (cfg) => ({ threshold: 1.25, least: 5, ...(cfg.checkTime || {}) })
const round1 = (n) => Math.round(n * 10) / 10
const numberOf = (s) => (s === undefined || String(s).trim() === '' || !Number.isFinite(Number(s)) ? null : Number(s))

// The full check's phases as it wrote their times beside its reports in this run (phases.tsv, one a line: a phase or a
// conformance check, its start and its end in seconds, its own CPU, and for clippy and the build the dependencies and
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

// The suite of a landed build's report set against: the last of its gates' that measured its phases warm in `checkout`
// and did the same kind of work, compiling the workspace's crates (`rust`) or none of them, as this check did: a build
// that compiled none (a loop-only or a spec build) set against one that did would read clippy, the build and the
// doctests as grown on every product build after it.
// A check that runs no Rust phase (scripts/dev check on the loop config's documents alone, or its loop's own files
// alone) runs no tests: it is set only against one of the same class, and one that ran them never against it, whose
// clippy and tests would have nothing to grow from. Its class is read from its phases: the tests ran (every check), or
// the loop's tests' check ran (the loop's own files alone), or neither (documents alone).
const LOOP_CHECK = 'scripts/check.d/loop'
const classOfPhases = (phases) => (phases.some((p) => p.name === 'tests') ? 'all' : phases.some((p) => p.name === LOOP_CHECK) ? 'loop' : 'documents')
const comparable = (r, checkout, rust, kind) =>
  [...(Array.isArray(r.suite) ? r.suite : [])]
    .reverse()
    .find((x) => Array.isArray(x?.phases) && sameCheckout(checkout, x.checkout) && x.warm === true && x.rust === rust && classOfPhases(x.phases) === kind) || null

// The base's last gated build: the latest landed story but this one whose report keeps its full check's phases
// measured warm in this checkout, doing the same kind of work (a build measured cold, or in another checkout under its
// own build cache, is no measure of this one, AC100), and whose head the base this change left holds (a build another
// checkout landed after it is not its base's), from the reports the clone keeps (P10) and this worktree's records. Null
// when none does.
export const lastGated = (root, cfg, story, from, rust = true, kind = 'all') => {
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
      .filter((r) => r && !oldShape(r) && r.status === 'landed' && r.story !== story && comparable(r, root, rust, kind) && Number.isFinite(Date.parse(r.at)))
      .filter((r) => /^[0-9a-f]{40}$/.test(String(r.head)) && git(['merge-base', '--is-ancestor', r.head, from], { cwd: root, allow: true }) !== null)
      .sort((a, b) => Date.parse(a.at) - Date.parse(b.at))
      .map((r) => ({ story: r.story, at: r.at, phases: comparable(r, root, rust, kind).phases, crates: comparable(r, root, rust, kind).crates || {} }))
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
// The check's second run of the browser tests, with late answers (scripts/dev's late_phase): how long it takes follows the
// test files the change edits and the wait it adds, so its wall and CPU are told apart from the check's and set against no
// other build's.
export const LATE_PHASE = 'tests with late answers'
const lateOf = (phases) => (phases || []).find((p) => p.name === LATE_PHASE) || null
const phasesAgainst = (root, cfg, story, from, reports, since) => {
  const read = phasesOf(reports, since)
  if (!read) return { phases: null }
  const { phases, compiled, crates } = read
  const warm = compiled ? Object.values(compiled).every((n) => n === 0) : null
  const rust = crates ? Object.values(crates).some((n) => n > 0) : null
  const own = { phases, checkout: root, warm, rust, compiled, crates }
  const none = { ...own, against: null, before: null, grew: [], apart: [] }
  if (warm !== true || rust === null) return none
  const last = lastGated(root, cfg, story, from, rust, classOfPhases(phases))
  if (!last) return none
  const { threshold, least } = timeCfg(cfg)
  const grew = []
  const apart = []
  for (const p of phases.filter((x) => x.name !== LATE_PHASE)) {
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

// The test suites' speed as this run of the check measured it: the machine it ran on and its speed factor
// (machine.json, which the check writes before any phase), whether it ran noisy (a load past the machine's cores when
// the check began: kept, and set against nothing), and each suite (the workspace's, `cargo`, and the loop's) with
// its tests (tests.tsv: a workspace test or a loop test file a line, its wall and own CPU, a loop file's steps), each
// test's CPU also divided by the speed factor (null with no factor), its share of its suite's CPU, the suite's test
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
const speedOf = (dir, since, phases) => {
  const rows = fresh(path.join(dir, 'tests.tsv'), since)
  let machine = null
  try {
    machine = JSON.parse(fresh(path.join(dir, 'machine.json'), since) || 'null')
  } catch {}
  // Noisy by the load when the check began: its own side-by-side work loads the machine past its cores every run, so
  // the phases' loads are records, never the verdict.
  const noisy = machine && Number.isFinite(machine.cores) && Number.isFinite(machine.load) ? machine.load > machine.cores : null
  if (!rows) return machine ? { machine, noisy } : {}
  const factor = Number.isFinite(machine?.speed?.factor) && machine.speed.factor > 0 ? machine.speed.factor : null
  const suites = {}
  let browser = null
  for (const [suite, name, wall, cpu, steps] of rows.split('\n').filter(Boolean).map((l) => l.split('\t'))) {
    if (!name || !Number.isFinite(Number(wall)) || !Number.isFinite(Number(cpu))) continue
    const cost = { seconds: Number(wall), cpu: Number(cpu), cpu_norm: factor ? round3(Number(cpu) / factor) : null }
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
    out[name] = {
      count: name === 'loop' && loopCases !== null ? loopCases : tests.length,
      ...(name === 'loop' ? { files: tests.length } : {}),
      cpu,
      cpu_norm: factor ? round3(cpu / factor) : null,
      critical: { name: top.name, cpu_norm: top.cpu_norm },
      ...(shared ? { browser: shared } : {}),
      tests,
    }
  }
  return { machine, noisy, suites: out }
}
// What the gate says of the run's speed: its machine and factor, the suites' counts and CPU, and a noisy run named.
const speedText = (suite) => {
  const lines = []
  const m = suite.machine
  if (m) lines.push(`  measured on ${m.id} (${m.cpu}, ${m.cores} cores), speed factor ${m.speed?.factor ?? 'unknown'}`)
  if (suite.noisy) lines.push(`  noisy: a load of ${m.load} when the check began, past the machine's ${m.cores} cores: kept, set against nothing, and no flag`)
  for (const [name, x] of Object.entries(suite.suites || {})) {
    lines.push(`  ${name} suite: ${x.count} tests${x.files ? ` in ${x.files} files` : ''}, ${x.cpu} CPU s${x.cpu_norm === null ? '' : ` (${x.cpu_norm} at the factor)`}${x.browser ? `, the browser of the run ${x.browser.cpu} of them` : ''}, critical path ${x.critical.name}`)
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
    const kind = suite.rust ? "compiling the workspace's crates as this check did" : "compiling none of the workspace's crates, as this check did"
    return [`  set against: none: no landed build in the base measured its phases warm in this checkout ${kind}`]
  }
  if (!suite.apart?.length) return []
  return [`  compiled another number of the workspace's crates than ${suite.against}'s same phase, not set against it: ${suite.apart.map((a) => `${a.name} (${a.crates} crates, was ${a.before_crates ?? 'uncounted'})`).join(', ')}`]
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

// The package named by the Cargo.toml above a test file's tests/ folder, and its manifest's one [[test]] target.
const manifestOf = (root, file) => {
  let text = ''
  try {
    text = fs.readFileSync(path.join(root, path.dirname(path.dirname(file)), 'Cargo.toml'), 'utf8')
  } catch {
    return { pkg: null, target: null }
  }
  const pkg = (text.match(/^name\s*=\s*"([^"]+)"/m) || [])[1] || null
  const target = (text.match(/^\[\[test\]\]\s*\nname\s*=\s*"([^"]+)"/m) || [])[1] || null
  return { pkg, target }
}
// The file's name, when the loop config's `oneBinary` says its tests are a module of one test binary (its crate's
// [[test]] target), and that binary.
const moduleOf = (root, cfg, file) => {
  const one = cfg.oneBinary && new RegExp(cfg.oneBinary.files).exec(file)
  if (!one) return null
  const { pkg, target } = manifestOf(root, file)
  return pkg && target ? { binary: `${pkg}::${target}`, module: one[1] } : null
}
// A file named as a Rust keyword is the module `r#<file>`.
const ranModule = (ran, { binary, module }) => [...ran.cases].some((c) => c.startsWith(`${binary}::${module}::`) || c.startsWith(`${binary}::r#${module}::`))
// Whether the full check ran the one binary a test file is a module of, and no test of that file.
const ranNone = (root, cfg, ran, file) => {
  const of = moduleOf(root, cfg, file)
  return Boolean(of) && ran.suites.has(of.binary) && !ranModule(ran, of)
}

// Whether the check's reports name a test file: a node test file by its path, a black-box test file by a test of its
// module in the one binary (`oneBinary`), a Rust test file by the binary nextest names it (its package, from the
// Cargo.toml above its tests/ folder, and its file's name).
const namedIn = (root, cfg, ran, file) => {
  if (file.endsWith('.mjs')) return ran.files.has(path.resolve(root, file))
  const of = moduleOf(root, cfg, file)
  if (of && ranModule(ran, of)) return true
  const { pkg } = manifestOf(root, file)
  return Boolean(pkg) && ran.suites.has(`${pkg}::${path.basename(file, '.rs')}`)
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

// What the push asks: the gate's record for HEAD, passed, and a settled review the state accepts. Written as the
// ready record for HEAD, which `push` looks for.
export const ready = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  const gated = recordAt(dir, 'gate', root, tip)
  const why = []
  if (!gated) why.push(`no gate record for HEAD ${tip.slice(0, 12)}: run gate`)
  else if (!gated.ok) why.push(`the gate failed at HEAD: ${gated.why.join('; ')}`)
  const s = state(root, cfg, story)
  const records = reviewRecords(root, cfg, story).filter((r) => r.settled !== undefined)
  const latest = records[records.length - 1]
  if (!['push', 'ci', 'land', 'report', 'done'].includes(s.step)) why.push(`not ready for review's sake: the next step is ${s.step}: ${s.why}`)
  if (!latest) why.push('no review record')
  // The branch's own loop (PINAX_LOOP=branch) is for the change that first brings a loop to main alone, or one whose loop
  // is the base's to the byte, which judges as the base's copy would (the loop's own tests run so, ST105).
  const mainHasLoop = Boolean(git(['ls-tree', '--name-only', cfg.base, '--', `${cfg.home}/loop.mjs`], { cwd: root, allow: true }))
  const byBranch = [gated?.loop?.source, loopInfo().source].includes('branch')
  // The loop HEAD holds, which the gate at HEAD ran, against the base's; and the working tree's the same, or the loop
  // that runs ready is not the one gated.
  const sameLoop = () =>
    run(['git', 'diff', '--quiet', cfg.base, tip, '--', cfg.home], { cwd: root }).status === 0 &&
    !(git(['status', '--porcelain', '--untracked-files=all', '--', cfg.home], { cwd: root, allow: true }) || '').trim()
  if (mainHasLoop && byBranch && !sameLoop()) why.push(`the branch's own loop ran this: ${cfg.base} has a loop, so run without PINAX_LOOP=branch`)
  for (const r of records.filter((x) => !x.settled)) why.push(`the review of ${r.head.slice(0, 12)} is not settled`)
  // An answer whose fix the branch holds neither by its commit nor by its patch (a rebase dropped or changed it) is
  // stale: answered again before ready, whatever the state says (AC95).
  const list = isSpec(story) ? specChange(root, cfg)?.commits || [] : changeOf(root, cfg, base(root, cfg), story)
  const stale = records.flatMap((r) => (r.reviews || []).flatMap((v) => v.findings || [])).filter((f) => f.answer?.fixed && !fixNow(root, list, f.answer))
  for (const f of stale) why.push(`${f.id}'s fix ${String(f.answer.fixed).slice(0, 12)} is no longer on the branch, by its commit or its patch: answer it again`)
  if (why.length) return { status: 1, data: { story, ready: false, why }, text: `not ready:\n${why.map((w) => `  - ${w}`).join('\n')}`, story }
  const file = recordFile(dir, 'ready', root, tip)
  const record = { commit: tip, tree: treeOf(root, tip), story, gate: path.basename(recordFile(dir, 'gate', root, tip)), review: latest.file, at: now() }
  writeJson(file, record)
  return { data: { ...record, ready: true }, text: `ready at ${tip.slice(0, 12)}: push it${s.spared ? `\n  ${s.spared}` : ''}`, story }
}

// A change reaches main through a pull request, as one commit (D-026): only a HEAD with its ready record goes, and only
// when the base's tip is under it (else the build rebases and gates first). The story is squashed into one commit on
// the base's tip by an ordinary squash (D-030): `git reset --soft` onto the tip and `git commit`, so commit.gpgsign and
// the hooks apply as to any commit and HEAD is what is pushed; its tree is HEAD's, so the gate's, the reviews' and the
// ready record, kept by tree, stand for it. Its title is the story's own as a Conventional Commit, its body what the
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
  if (!recordAt(dir, 'ready', root, tip)) {
    return { status: 1, text: `not ready: no ready record for HEAD ${tip.slice(0, 12)}: run ready`, story }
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
      text: `${cfg.base} has moved past where HEAD left it (now ${onto.slice(0, 12)}): rebase onto it (git rebase ${cfg.base}), gate again, then ready and push`,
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
      text: `HEAD holds ${strays.length > 1 ? 'commits' : 'a commit'} past ${cfg.base} that ${strays.length > 1 ? 'are' : 'is'} not ${story}'s, which its squashed commit would carry under its trailer: ${strays.map((c) => `${c.sha.slice(0, 12)} ${c.story ? `(${c.story})` : '(no Story:)'} ${c.subject}`).join('; ')}: land ${strays.length > 1 ? 'them' : 'it'} first, or rebuild the branch on ${cfg.base} with the story's commits alone (git cherry-pick), then gate, ready and push`,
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
    // The squash holds the tree ready read, or nothing goes: a hook that changed the index made a tree no gate saw.
    if (treeOf(root, squash) !== treeOf(root, tip)) {
      run(['git', 'reset', '--soft', '--quiet', tip], { cwd: root })
      return { status: 1, text: `the squashed commit's tree is not the tree ready read (a commit hook changed what it holds), so nothing is pushed: HEAD is back at the story's commits, the hook's changes staged; commit them, gate, ready and push again`, story }
    }
  }
  const originals = list.map((c) => ({ sha: c.sha, tree: c.tree, subject: c.subject, story: c.story, fixes: c.fixes, files: c.files, ...(c.lock_adds ? { lock_adds: true } : {}) }))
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
    originals: already && Array.isArray(before?.originals) ? before.originals : originals,
    commits: already && Array.isArray(before?.originals) ? before.originals : originals,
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
  const open = gh(['pr', 'list', '--head', branch, '--base', into, '--state', 'open', '--json', 'number,url', '--limit', '1'])
  if (open.status !== 0) fault(`gh pr list failed: ${open.stderr.trim()}`)
  let pr = (JSON.parse(open.stdout || '[]') || [])[0] || null
  if (pr) {
    const edited = gh(['pr', 'edit', String(pr.number), '--title', text.title, '--body-file', '-'], body)
    if (edited.status !== 0) return { status: 1, text: `pushed ${branch}, but its pull request #${pr.number} was not brought up to date:\n${edited.stderr.trim()}`, story }
  } else {
    const made = gh(['pr', 'create', '--base', into, '--head', branch, '--title', text.title, '--body-file', '-'], body)
    const url = (made.stdout.match(/https?:\/\/\S+\/pull\/\d+/) || [])[0]
    if (made.status !== 0 || !url) return { status: 1, text: `pushed ${branch}, but its pull request was not opened:\n${`${made.stderr}${made.stdout}`.trim()}`, story }
    pr = { number: Number(url.match(/\/pull\/(\d+)$/)[1]), url }
  }
  const { pending: _, ...sent } = record
  const done = { ...sent, pr: { number: pr.number, url: pr.url }, pr_head: squash }
  writeJson(path.join(dir, 'push.json'), done)
  return {
    data: done,
    text: `pushed ${squash.slice(0, 12)} (${list.length} ${list.length === 1 ? 'commit' : 'commits'} squashed, HEAD now the squash) to ${branch}: pull request #${pr.number} ${pr.url}`,
    story,
    fields: { commit: squash, built: record.built, squash, pr: pr.number },
  }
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

const CONVENTIONAL = /^([a-z]+)(?:\(([^)]*)\))?!?: (.+)$/
// The story's title as a Conventional Commit (D-028): its type by what the story is (a refactor, a story that reshapes
// the tests alone, a change whose code commits are all fixes or all docs, else a feature), its scope the one its code
// commits name most (the first among equals), its words the story's title; a change to the specs alone is titled by its
// first commit, which says what it changes.
export const titleOf = (cfg, story, said, list) => {
  if (isSpec(story) || !said.story?.title) return list[0].subject
  const leading = testsCommitOf(cfg, list)
  const code = list.slice(leading?.tests || 0)
  const parts = (code.length ? code : list).map((c) => c.subject.match(CONVENTIONAL)).filter(Boolean)
  const types = parts.map((m) => m[1])
  const type = said.story.refactor
    ? 'refactor'
    : testsOnly(cfg, list, said.epic_path)
      ? 'test'
      : types.length && types.every((t) => t === 'fix')
        ? 'fix'
        : types.length && types.every((t) => t === 'docs')
          ? 'docs'
          : 'feat'
  const counts = new Map()
  for (const m of parts) if (m[2]) counts.set(m[2], (counts.get(m[2]) || 0) + 1)
  const scope = [...counts].reduce((best, x) => (!best || x[1] > best[1] ? x : best), null)?.[0]
  return `${type}${scope ? `(${scope})` : ''}: ${said.story.title}`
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
    groups.get(area).push(m ? `${m[3]}${m[1] === 'test' ? ' (tests)' : ''}` : c.subject)
  }
  return [...groups].map(([area, said]) => `- ${area}: ${said.join('; ')}`)
}

// The text of the pull request and the squashed commit (D-028): the title, then a body that says what the story did: its
// outcome and its criteria, what changed by area, the reviews' findings and their answers, its size and risk, and its
// own commits last; and the short description the merge commit carries, the outcome and what changed.
export const describe = (root, cfg, story, dir, tip, list) => {
  const said = isSpec(story) ? {} : readBrief(dir, {}) || {}
  const title = titleOf(cfg, story, said, list)
  const findings = reviewRecords(root, cfg, story).flatMap((r) => (r.reviews || []).flatMap((v) => (v.findings || []).map((f) => ({ ...f, kind: v.kind }))))
  const answer = (f) => (f.answer?.fixed ? `fixed in ${String(f.answer.fixed).slice(0, 12)}` : f.answer?.rejected ? `rejected: ${f.answer.rejected}` : 'open')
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
  if (!pushed?.pr || pushed.pending || pushed.head !== tip) refuse(`HEAD ${tip.slice(0, 12)} has no pull request: run push`)
  const seen = readJson(path.join(dir, 'ci.json'))
  const current = seen?.head === tip && seen.checked === pushed.pr_head
  // Red as another story's head was, which the base has passed past since: brought onto the base and checked again,
  // never merged on that verdict.
  const redFixed = Boolean(current && seen.ok === null && seen.update)
  if (cfg.ci && !(current && (seen.ok === true || redFixed))) {
    refuse(`the checks of pull request #${pushed.pr.number} have not passed at ${String(pushed.pr_head).slice(0, 12)}: run ci`)
  }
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
        text: `pull request #${number} is not merged: on ${cfg.base} as it is now, ${refused.join('; ')}: rebase onto it here (git rebase ${cfg.base}), mend it in a commit, gate again, then ready and push`,
        story,
      }
    }
  }
  const subject = `${pushed.subject || `Merge ${pushed.branch}`} (#${number})`
  // The merge commit, which `git log --first-parent` shows, says what the story did: its title, a short description, its
  // trailers (D-028); a push recorded before D-028 has its trailers alone.
  const mergeBody = [...(pushed.description ? [pushed.description, ''] : []), ...trailersOf(story, pushed.commits || [])].join('\n')
  const merge = run(['gh', 'pr', 'merge', number, '--merge', '--match-head-commit', pushed.pr_head, '--subject', subject, '--body', mergeBody], { cwd: root, timeout: 120000 })
  if (merge.status === null || merge.status === 126 || merge.status === 127) fault(`gh pr merge could not run: ${(merge.error || merge.stderr).trim()}`)
  const pr = pullOf(root, number)
  if (merge.status !== 0 && pr?.state !== 'MERGED') {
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
    text: `merged pull request #${number} as ${mergedAt.slice(0, 12)}; ${where}: write the run's report`,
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
      text: `pull request #${number} ${why} ${cfg.base}, and GitHub could not rebase it (${`${update.stderr}${update.stdout}`.trim() || 'it gave no reason'}): rebase onto it here (git rebase ${cfg.base}), gate again, then ready and push`,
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
      text: `pull request #${number} ${why} ${cfg.base}: GitHub took the update of its branch, but showed no new head within ${bound} s: run land again, which follows the head once GitHub shows it`,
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
      text: `pull request #${number} ${why} ${cfg.base}: GitHub rebased it, unsigned, and signing it again failed (${signed.error}): rebase onto it here (git rebase ${cfg.base}), gate again, then ready and push`,
      story,
    }
  }
  const to = signed.commit || rebased
  writeJson(path.join(dir, 'push.json'), { ...pushed, base: under, pr_head: to, updated: [...(pushed.updated || []), { from: pushed.pr_head, to, base: under, ...(signed.commit ? { rebased } : {}), at: now() }] })
  return {
    status: 0,
    text: `pull request #${number} ${why} ${cfg.base}: GitHub rebased it, its head now ${to.slice(0, 12)}${signed.commit ? ' (signed again here)' : ''}: run ci, then land again`,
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
    }
  }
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
  // A completed run's artifacts, downloaded once into the story's records (each a folder named as its job uploaded it),
  // or null when it has none or gh cannot give them: each check and loop job uploads its JUnit reports and machine.
  const artifactsOf = (id) => {
    const into = path.join(dir, 'ci-artifacts', String(id))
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
  if (!runs.length) fault(`no CI run appeared for ${checked.slice(0, 12)}${viaPr ? ` (pull request #${viaPr.number})` : ''} within ${Math.round((Date.now() - started) / 1000)} s`)
  while (runs.some((r) => r.status !== 'completed') && wait(deadline)) runs = list()
  for (const r of runs) {
    const jobs = jobsOf(r.databaseId)
    const artifacts = r.status === 'completed' ? artifactsOf(r.databaseId) : null
    r.jobs = (jobs || []).map((j) => {
      const [started, ended] = [stamp(j.startedAt), j.status === 'completed' ? stamp(j.completedAt) : null]
      const cache = cacheOf(cfg, j)
      const { tests, machine, late } = jobTestsOf(artifacts, j.name)
      return {
        name: j.name,
        status: j.status,
        conclusion: j.conclusion || null,
        state: jobState(j),
        started,
        ended,
        wall_seconds: secondsBetween(started, ended),
        cache,
        cold: cache === null ? null : cache === 'cold',
        late,
        tests,
        machine,
        runner: machine?.kind || null,
      }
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
    // A pull request's head never reaches the base (D-026): the base passing past the head it was stacked on is the
    // verdict, and `land` finds the branch behind and has GitHub rebase it, its checks then followed again.
    const under = viaPr ? left : tip
    const holds = top && top !== under && run(['git', 'merge-base', '--is-ancestor', under, top], { cwd: root }).status === 0
    const there = holds ? list(top) : []
    if (there.length && there.every((r) => r.status === 'completed' && r.conclusion === 'success')) passedAt = top
  }
  // A red run is a verdict as soon as it ends, whatever else still runs; a run still going, or one rerun for want of a
  // runner, leaves the verdict open.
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
        ? `${noRunners.join(', ')} had no runner again after a rerun: wait, or rerun it by hand (gh run rerun ${again.map((r) => r.databaseId).join(' ')} --failed), then run ci again`
        : pending.length
          ? `${noRunners.join(', ')} had no runner; its run was rerun once, its new attempt not shown yet: run ci again`
          : `${noRunners.join(', ')} had no runner, so its run was rerun once: run ci again`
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
    reran,
    why,
    red,
    ...(inherited ? { inherited, passed_at: passedAt } : {}),
    ...(update ? { update } : {}),
    cache,
    runs,
    at: now(),
  }
  writeJson(path.join(dir, 'ci.json'), record)
  const verdict =
    ok === true ? `passed${passedAt ? ` at ${passedAt.slice(0, 12)}, the base's head, past ${inherited.by}'s red at ${inherited.head.slice(0, 12)}` : ''}` : ok === false ? 'failed' : open
  const text = [
    `CI at ${tip.slice(0, 12)}${viaPr ? ` (pull request #${viaPr.number} at ${checked.slice(0, 12)})` : ''}: ${verdict}`,
    ...runs.flatMap((r) => [
      `  ${r.name}: ${r.conclusion || r.status} ${r.url}${r.wall_seconds !== null ? `, ${r.wall_seconds} s` : ''}${runCacheText(r)}`,
      ...r.jobs.map((j) => `    ${j.name}: ${j.state}${j.wall_seconds !== null ? `, ${j.wall_seconds} s` : ''}${j.cache ? `, cache ${j.cache}` : ''}${j.late ? `, ${j.late.seconds} s of it the tests run again with late answers` : ''}`),
    ]),
  ].join('\n')
  return { status: ok === false ? 1 : 0, data: record, text, story, fields: { commit: tip, ok, running: record.running } }
}

// A CI job's tests as its artifact holds them: `junit-<its name>`, every run of characters but letters and
// digits a `-`, as ci.yml names it. Each workspace test's wall from cargo.xml (its binary and name), each loop test
// file's from loop.xml (the sum of its tests', which run one after another), and the machine it ran on. CI gives no
// per-test CPU worth comparing; its walls are set only against runs of the same runner kind. And what the job's second run
// with late answers took, whose tests are in none of these (null when it made none). Nulls when the job uploaded none.
const artifactName = (job) => `junit-${String(job).replace(/[^A-Za-z0-9]+/g, '-').replace(/^-|-$/g, '')}`
const jobTestsOf = (artifacts, job) => {
  const at = artifacts && path.join(artifacts, artifactName(job))
  if (!at || !fs.existsSync(at)) return { tests: null, machine: null, late: null }
  const tests = junitCases(path.join(at, 'cargo.xml')).map((c) => ({ suite: 'cargo', name: `${c.classname} ${c.name}`, seconds: c.seconds }))
  const files = new Map()
  for (const c of junitCases(path.join(at, 'loop.xml'))) {
    const file = path.basename(c.file || 'unknown')
    files.set(file, Math.round(((files.get(file) || 0) + (c.seconds || 0)) * 1000) / 1000)
  }
  tests.push(...[...files].map(([name, seconds]) => ({ suite: 'loop', name, seconds })))
  const late = lateOf(phasesOf(at, 0)?.phases)
  return { tests, machine: readJson(path.join(at, 'machine.json')) || null, late: late && { seconds: late.seconds, cpu: late.cpu } }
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
  const ours = [...new Set(failed.flatMap((r) => failingJobs(r, r.jobs)))]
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

// A job's state as the ci step shows it: queued (waiting for a runner), running, done with its conclusion, or not run
// for want of a runner (cancelled before any step started).
const NO_RUNNER = 'not run: no runner'
const noRunner = (j) => j.status === 'completed' && j.conclusion === 'cancelled' && (j.steps || []).every((s) => !['in_progress', 'completed'].includes(s.status))
const jobState = (j) =>
  noRunner(j) ? NO_RUNNER : j.status === 'completed' ? `done ${j.conclusion || ''}`.trim() : j.status === 'in_progress' ? 'running' : 'queued'

export { git }
