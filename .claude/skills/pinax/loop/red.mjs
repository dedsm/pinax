// red.mjs: the proof that a story's tests failed before its code. At the tests commit, which holds test paths alone,
// the tests it adds or changes run once, through the launcher: from pytest's own JUnit report, at least one fails on
// an assertion, none errors (a collection or setup error is not red) and none fails while it is set up (red.setup);
// one already passing is listed, never
// refused. A run that fails while its report shows no failure or error is the loop's fault (exit 3), never a verdict.
// A check's fixture case is red when the check's fixtures fail. The record names the commit and its tree, so anyone
// can run the proof again from the history, and a tests commit reworded, or rebased as it was, keeps it. Before any test runs, the fast checks
// the config names (precheck.red: the commit messages, the lint) run on the tests commit: what they refuse is named,
// no test runs, and it is not red, so a message is fixed before red proves the commit it would rewrite. A story that reshapes the tests alone (lib.mjs testsOnly) has no red: it is refused.
// A refactor (its Refactor field, index.md) whose tests all pass on the code as it is has no red, and red says so
// rather than failing it (exit 0, its record's `refactor` true); one whose tests commit holds a failing test is red as
// any story; one with no tests commit is refused, its gate next.
//
// It runs where HEAD is the tests commit; when the branch has moved on, in a worktree of that commit of its own beside
// the checkout, removed after.
import fs from 'node:fs'
import { createRequire } from 'node:module'
import path from 'node:path'
import {
  base,
  commits,
  config,
  currentStory,
  dirty,
  fault,
  git,
  head,
  launch,
  now,
  patchOf,
  precheck,
  readBrief,
  readJson,
  recordsOf,
  refuse,
  run,
  saidOf,
  testsCommitOf,
  testsOnly,
  top,
  writeJson,
} from './lib.mjs'

const sax = createRequire(import.meta.url)('./vendor/sax.cjs')

// pytest's JUnit report, read with a real XML parser (sax, vendored beside this file: node has none of its own), never
// pytest's printed text, so a test is counted whatever its name holds. Each testcase gives its failures and errors,
// each with the exception's first line; one with neither, and not skipped, passed. A failure on an assertion shows
// `assert …`, AssertionError or pytest's own Failed. Each test is named by its node id where its module is one of the
// paths run, so the proof can be run again from the record.
//
// What counts as a failure on an assertion is the config's (red.assertion, a regular expression over the failure's
// type, message and text): for Rust under nextest, a test that compiled, ran and panicked. By default, pytest's: `assert …`, AssertionError or Failed.
//
// A failure raised while the test was being set up (red.setup: what was being set up, and a regular expression over
// the failure's text, Pinax's harness's own panics: its sandbox, git identity, GnuPG home, the binary) is neither: it
// proves nothing of the code, so it is kept apart, named by what it was setting up, and the run is not red.
const report = (file, paths, cfg) => {
  const assertionRe = cfg.red.assertion ? new RegExp(cfg.red.assertion, 'm') : null
  const setupRules = (cfg.red.setup || []).map((r) => ({ what: r.what, re: new RegExp(r.match, 'm') }))
  const modules = paths.map((p) => [p.replace(/\.py$/, '').replaceAll('/', '.'), p])
  const nodeId = (classname, name) => {
    const found = modules.find(([m]) => classname === m || classname.startsWith(`${m}.`))
    if (!found) return classname ? `${classname}::${name}` : name
    const inner = classname.slice(found[0].length + 1)
    return [found[1], ...(inner ? inner.split('.') : []), name].join('::')
  }
  const firstLine = (outcome) => (outcome.message || outcome.text).trim().split('\n')[0]
  const out = { failed: [], errors: [], setup: [], passed: [] }
  const parser = sax.parser(true)
  let current = null
  let inside = null
  parser.onopentag = ({ name, attributes }) => {
    if (name === 'testcase') {
      current = { test: nodeId(attributes.classname || '', attributes.name || ''), outcomes: [] }
    } else if (current && ['failure', 'error', 'skipped'].includes(name)) {
      inside = { kind: name, type: attributes.type || '', message: attributes.message || '', text: '' }
      current.outcomes.push(inside)
    }
  }
  parser.ontext = parser.oncdata = (text) => {
    if (inside) inside.text += text
  }
  parser.onclosetag = (name) => {
    if (inside && name === inside.kind) inside = null
    if (name !== 'testcase' || !current) return
    for (const o of current.outcomes) {
      const message = firstLine(o)
      if (o.kind === 'error') out.errors.push({ test: current.test, message })
      if (o.kind === 'failure') {
        const whole = `${o.type}\n${o.message}\n${o.text}`
        const setup = setupRules.find((r) => r.re.test(whole))
        if (setup) {
          const line = whole.split('\n').find((l) => setup.re.test(l)) || message
          out.setup.push({ test: current.test, what: setup.what, message: line.trim() })
          continue
        }
        const assertion = assertionRe
          ? assertionRe.test(whole)
          : /^(assert\b|AssertionError\b|Failed\b|Failed:)/.test(message)
        out.failed.push({ test: current.test, assertion, message })
      }
    }
    if (!current.outcomes.length) out.passed.push(current.test)
    current = null
  }
  parser.write(fs.readFileSync(file, 'utf8')).close()
  return out
}

const prove = (where, cfg, paths) => {
  const tests = new RegExp(cfg.red.tests)
  const pyTests = paths.filter((p) => tests.test(p) && fs.existsSync(path.join(where, p)))
  // The arguments that ask the test runner for its JUnit report (pytest's --junitxml=<file>, scripts/dev's --junit
  // <file>), and the exit statuses that say the tests did not build: a verdict (not red), never the loop's fault.
  const junitArgs = (file) => (cfg.red.junit || ['--junitxml={file}']).map((a) => a.replaceAll('{file}', file))
  const buildFailed = new Set(cfg.red.buildFailed || [])
  const checks = []
  for (const p of paths) {
    for (const rule of cfg.red.fixtures || []) {
      const m = p.match(new RegExp(rule.match))
      if (m) checks.push(rule.check.replace(/\{(\d)\}/g, (_, i) => m[Number(i)]))
    }
  }
  const out = { commands: [], failed: [], errors: [], setup: [], passed: [] }
  if (pyTests.length) {
    // The report goes under .run/, which the launcher keeps writable; a stale one is never read.
    const junit = cfg.red.report || path.join('.run', 'red', 'junit.xml')
    fs.rmSync(path.join(where, junit), { force: true })
    const args = [...cfg.commands.test, ...junitArgs(junit), ...pyTests]
    const done = launch(where, cfg, args)
    out.commands.push({ command: args.join(' '), exit: done.status })
    const tail = `${done.stdout}\n${done.stderr}`.trim().slice(-500)
    let s
    if (buildFailed.has(done.status) && !fs.existsSync(path.join(where, junit))) {
      out.errors.push({ test: 'the build', message: `the tests did not build (exit ${done.status}): ${tail.split('\n').filter((l) => /^error/.test(l)).slice(0, 3).join(' | ') || tail.slice(-200)}` })
      return out
    }
    try {
      s = report(path.join(where, junit), pyTests, cfg)
    } catch (e) {
      const why = e.message.split('\n')[0]
      fault(`the test run (exit ${done.status}) left no report red can read at ${junit}: ${why}\n${tail}`)
    }
    // A run that fails with nothing failing in its report broke outside the tests: the loop's fault, never a verdict.
    if (done.status !== 0 && !s.failed.length && !s.errors.length && !s.setup.length) {
      fault(`the test run exited ${done.status} while its report shows no failure or error:\n${tail}`)
    }
    out.failed.push(...s.failed)
    out.errors.push(...s.errors)
    out.setup.push(...s.setup)
    out.passed.push(...s.passed)
  }
  for (const id of [...new Set(checks)]) {
    const args = ['check', id, '--fixtures']
    const done = launch(where, cfg, args)
    const text = `${done.stdout}\n${done.stderr}`
    out.commands.push({ command: args.join(' '), exit: done.status })
    if (done.status !== 0 && /^(FAIL\b|no such check\b)/m.test(text)) {
      out.failed.push({ test: `${id} fixtures`, assertion: true, message: (text.match(/^(FAIL.*|no such check.*)$/m) || [''])[0] })
    } else if (done.status === 0) out.passed.push(`${id} fixtures`)
    else out.errors.push({ test: `${id} fixtures`, message: text.trim().slice(-300) })
  }
  return out
}

export const red = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const from = base(root, cfg)
  const mine = commits(root, from).filter((c) => c.story === story)
  if (!mine.length) refuse(`no commit of ${story} yet: commit its tests alone, with the Story: trailer`)
  const said = readBrief(recordsOf(root, cfg, story))
  if (testsOnly(cfg, mine, said?.epic_path)) {
    refuse(`${story} changes the tests alone, its epic aside: it has no red, since no test should fail: run gate`)
  }
  const testsCommit = testsCommitOf(cfg, mine)
  // A refactor (its Refactor field) changes no behaviour: its tests, when it has any, pin what it keeps.
  const refactor = said?.story?.refactor || null
  if (refactor && !testsCommit.tests) refuse(`${story} is a refactor with no tests commit: it has no red, its guard the black-box tests already there: run gate`)
  const testPaths = new RegExp(cfg.testPaths)
  const strays = testsCommit.files.filter((f) => !testPaths.test(f.path)).map((f) => f.path)
  if (strays.length) {
    refuse(`the tests commit ${testsCommit.sha.slice(0, 12)} holds paths that are not tests: ${strays.join(', ')}`)
  }
  // Every test path the leading tests commits hold, run as the last of them has it.
  const paths = testsCommit.paths
  let where = root
  let tree = null
  if (head(root) !== testsCommit.sha) {
    // Beside the checkout, as a worktree of its own: its launcher finds what a worktree's finds there (the install
    // config, its own compose project).
    tree = `${root}-red-${testsCommit.sha.slice(0, 8)}`
    // Only a copy of its own goes: a folder there that git does not list as a worktree is someone else's.
    const listed = (git(['worktree', 'list', '--porcelain'], { cwd: root, allow: true }) || '').split('\n')
    if (listed.includes(`worktree ${tree}`)) git(['worktree', 'remove', '--force', tree], { cwd: root, allow: true })
    else if (fs.existsSync(tree)) refuse(`${tree} is there and is no worktree of this clone: move it, then run red again`)
    git(['worktree', 'prune'], { cwd: root, allow: true })
    git(['worktree', 'add', '--detach', '-q', tree, testsCommit.sha], { cwd: root })
    where = tree
  } else {
    const changed = dirty(root)
    if (changed.length) refuse(`the tree is not clean: ${changed.join(', ')}`)
  }
  let proof
  let fast
  try {
    fast = precheck(where, cfg, 'red')
    proof = fast.failures.length ? { commands: [], failed: [], errors: [], setup: [], passed: [] } : prove(where, cfg, paths)
  } finally {
    if (tree) {
      git(['worktree', 'remove', '--force', tree], { cwd: root, allow: true })
      // The copy's own compose project (its containers, network and volumes) goes with it.
      if (cfg.copyCleanup) {
        const name = path.basename(tree).toLowerCase().replace(/[^a-z0-9_-]/g, '-')
        run(cfg.copyCleanup.map((a) => a.replace('{name}', name)), { cwd: root })
      }
    }
  }
  const onAssertion = proof.failed.filter((f) => f.assertion)
  const refused = fast.failures.length
    ? `the fast checks refused the tests commit before any test ran: ${saidOf(fast.failures).join('; ')}`
    : null
  const why = refused
    ? refused
    : proof.errors.length
    ? `${proof.errors.length} errored: ${proof.errors.map((e) => e.test).join(', ')}`
    : proof.setup.length
    ? `${proof.setup.length} failed in ${proof.setup.length === 1 ? 'its' : 'their'} setup: ${[...new Set(proof.setup.map((f) => f.what))].join(', ')}`
    : onAssertion.length
      ? `${onAssertion.length} failed on an assertion`
      : proof.failed.length
        ? 'none failed on an assertion'
        : 'none failed'
  const ok = !refused && onAssertion.length > 0 && proof.errors.length === 0 && proof.setup.length === 0
  // A refactor's tests that all pass on the code as it is prove what it must keep: no red, and no verdict against it.
  const kept = Boolean(refactor) && !ok && !refused && !proof.failed.length && !proof.errors.length && !proof.setup.length && proof.passed.length > 0
  const record = {
    commit: testsCommit.sha,
    tree: testsCommit.tree || null,
    // Its base and its patch-id from there: a rebase that leaves the tests as they were keeps this proof (P11).
    base: from,
    patch: patchOf(root, from, testsCommit.sha),
    story,
    ok,
    why: kept ? `a refactor: its ${proof.passed.length} ${proof.passed.length === 1 ? 'test passes' : 'tests pass'} on the code as it is, so it has no red` : why,
    refactor: kept,
    precheck: fast,
    ...proof,
    at: now(),
  }
  writeJson(path.join(recordsOf(root, cfg, story), `red-${testsCommit.sha}.json`), record)
  const text = [
    kept
      ? `red at ${testsCommit.sha.slice(0, 12)}: a refactor with no red: ${record.why.replace(/^a refactor: /, '')}, as a refactor's should (the gate holds it to the black-box tests and goldens already there)`
      : `red at ${testsCommit.sha.slice(0, 12)}: ${ok ? 'red' : 'not red'}: ${refused ? 'the fast checks refused it before any test ran' : why}`,
    ...fast.failures.flatMap((f) => [`  ${f.check} failed:`, ...f.findings.map((l) => `    ${l}`)]),
    ...onAssertion.map((f) => `  failed: ${f.test}`),
    ...proof.failed.filter((f) => !f.assertion).map((f) => `  failed, not on an assertion: ${f.test}: ${f.message}`),
    ...proof.errors.map((e) => `  errored: ${e.test}: ${e.message}`),
    ...proof.setup.map((f) => `  failed in its setup (${f.what}): ${f.test}: ${f.message}`),
    ...(proof.passed.length ? [`  already passing: ${proof.passed.length} (${proof.passed.slice(0, 5).join(', ')}${proof.passed.length > 5 ? ', …' : ''})`] : []),
  ].join('\n')
  return { status: ok || kept ? 0 : 1, data: record, text, story, fields: { commit: testsCommit.sha, ok, refactor: kept } }
}
