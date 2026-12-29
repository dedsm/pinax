// red.mjs: the proof that a story's tests failed before its code. At the tests commit, which holds test paths alone,
// the tests it adds or changes run once, through the launcher: from the JUnit report it writes (nextest's, and node's
// for the loop's own tests), at least one fails on an assertion, none errors and none fails while it is set up
// (red.setup); one already passing is listed, never refused. A run that fails while its report shows no failure or
// error is the loop's fault (exit 3), never a verdict. The record names the commit and its tree, so anyone can run the
// proof again from the history, and a tests commit reworded, or rebased as it was, keeps it. A story that reshapes the
// tests alone (lib.mjs testsOnly) has no red: it is refused.
// A refactor (its Refactor field, index.md) whose tests all pass on the code as it is has no red, and red says so
// rather than failing it (exit 0, its record's `refactor` true); one whose tests commit holds a failing test is red as
// any story; one with no tests commit is refused, its gate next.
// Each `test` criterion naming the story, as its brief has them, needs a test named for it (`ac<n>_…`, lib.mjs namedFor)
// that failed on an assertion: a criterion none proves red is named, and the run is not red (D-028).
//
// It runs where HEAD is the tests commit; when the branch has moved on, in a worktree of that commit of its own beside
// the checkout, removed after.
//
// A test corrected for a critical or high finding of the tests reviewer once code has begun is proved there too: the tree
// red was proved on, holding none of the code, with the test paths as the correction has them.
import fs from 'node:fs'
import { createRequire } from 'node:module'
import path from 'node:path'
import {
  base,
  blobAt,
  changeOf,
  commitPatch,
  correctionFile,
  config,
  currentStory,
  dirty,
  fault,
  git,
  head,
  launch,
  namedFor,
  now,
  patchOf,
  readBrief,
  recordsOf,
  refuse,
  sameChange,
  strayPaths,
  testsCommitOf,
  testsOnly,
  top,
  unprovenFixes,
  writeJson,
} from './lib.mjs'
import { reviewRecords, testsFindings } from './review-state.mjs'

const sax = createRequire(import.meta.url)('./vendor/sax.cjs')

// The run's JUnit report (nextest's, node's), read with a real XML parser (sax, vendored beside this file: node has
// none of its own), never the runner's printed text, so a test is counted whatever its name holds. Each testcase gives
// its failures and errors, each with its first line; one with neither, and not skipped, passed. Each test is named by
// its class and its name (`pinax-spec::spec::story::<test>`, `test::<test>`).
//
// What counts as a failure on an assertion is the config's (red.assertion, a regular expression over the failure's
// type, message and text): a Rust test that compiled, ran and panicked; a loop test's AssertionError.
//
// A failure raised while the test was being set up (red.setup: what was being set up, and a regular expression over
// the failure's text, Pinax's harness's own panics: its sandbox, git identity, GnuPG home, the binary) is neither: it
// proves nothing of the code, so it is kept apart, named by what it was setting up, and the run is not red.
const report = (file, cfg) => {
  const assertionRe = new RegExp(cfg.red.assertion, 'm')
  const setupRules = (cfg.red.setup || []).map((r) => ({ what: r.what, re: new RegExp(r.match, 'm') }))
  const nameOf = (classname, name) => (classname ? `${classname}::${name}` : name)
  const firstLine = (outcome) => (outcome.message || outcome.text).trim().split('\n')[0]
  const out = { failed: [], errors: [], setup: [], passed: [] }
  const parser = sax.parser(true)
  let current = null
  let inside = null
  parser.onopentag = ({ name, attributes }) => {
    if (name === 'testcase') {
      current = { test: nameOf(attributes.classname || '', attributes.name || ''), outcomes: [] }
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
        out.failed.push({ test: current.test, assertion: assertionRe.test(whole), message })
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
  const files = paths.filter((p) => tests.test(p) && fs.existsSync(path.join(where, p)))
  // The arguments that ask the launcher's test step for its JUnit report (`--junit <file>`), and the exit statuses
  // that say the tests did not build: a verdict (not red), never the loop's fault.
  const junitArgs = (file) => cfg.red.junit.map((a) => a.replaceAll('{file}', file))
  const buildFailed = new Set(cfg.red.buildFailed || [])
  const out = { commands: [], failed: [], errors: [], setup: [], passed: [] }
  if (!files.length) return out
  // A stale report is never read.
  const junit = cfg.red.report
  fs.rmSync(path.join(where, junit), { force: true })
  const args = [...cfg.commands.test, ...junitArgs(junit), ...files]
  const done = launch(where, cfg, args)
  out.commands.push({ command: args.join(' '), exit: done.status })
  const tail = `${done.stdout}\n${done.stderr}`.trim().slice(-500)
  if (buildFailed.has(done.status) && !fs.existsSync(path.join(where, junit))) {
    out.errors.push({ test: 'the build', message: `the tests did not build (exit ${done.status}): ${tail.split('\n').filter((l) => /^error/.test(l)).slice(0, 3).join(' | ') || tail.slice(-200)}` })
    return out
  }
  let s
  try {
    s = report(path.join(where, junit), cfg)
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
  return out
}

// `where` a worktree of `commit` of its own beside the checkout, removed once `work` has run in it.
const beside = (root, commit, work) => {
  const tree = `${root}-red-${commit.slice(0, 8)}`
  // Only a copy of its own goes: a folder there that git does not list as a worktree is someone else's.
  const listed = (git(['worktree', 'list', '--porcelain'], { cwd: root, allow: true }) || '').split('\n')
  if (listed.includes(`worktree ${tree}`)) git(['worktree', 'remove', '--force', tree], { cwd: root, allow: true })
  else if (fs.existsSync(tree)) refuse(`${tree} is there and is no worktree of this clone: move it, then run red again`)
  git(['worktree', 'prune'], { cwd: root, allow: true })
  git(['worktree', 'add', '--detach', '-q', tree, commit], { cwd: root })
  try {
    return work(tree)
  } finally {
    git(['worktree', 'remove', '--force', tree], { cwd: root, allow: true })
  }
}

// The corrections made since the code began, proved red over the tests commit that holds the proof: its tree with every
// test path as the last of them has it, the test files they change run (all the story's, when they change none but a
// fixture or the harness). One that failed at red and passes there now is no longer proven, nor is a criterion whose
// tests that failed at red were all in those files, when none named for it fails there any more.
const proveFixes = (root, cfg, story, dir, proven, owed, criteria) => {
  const last = owed.at(-1)
  const tests = new RegExp(cfg.testPaths)
  const changed = (git(['diff', '--no-renames', '--name-only', '-z', proven.sha, last.sha], { cwd: root }) || '').split('\0').filter((p) => p && tests.test(p))
  const runs = new RegExp(cfg.red.tests)
  const touched = [...new Set(owed.flatMap((c) => c.files.map((f) => f.path)))].filter((p) => runs.test(p))
  const own = touched.length ? touched : proven.paths
  const plain = (text) => text.replaceAll('\\', '')
  const elsewhere = plain(proven.paths.filter((p) => runs.test(p) && !own.includes(p)).map((p) => blobAt(root, proven.sha, p)?.toString('utf8') || '').join('\n'))
  const inOwn = (f) => !elsewhere.includes(plain(String(f.test).split('::').pop()))
  const proof = beside(root, proven.sha, (where) => {
    for (const p of changed) {
      const held = git(['cat-file', '-e', `${last.sha}:${p}`], { cwd: root, allow: true }) !== null
      git(held ? ['checkout', '-q', last.sha, '--', p] : ['rm', '-q', '--ignore-unmatch', '--', p], { cwd: where })
    }
    return prove(where, cfg, own)
  })
  const onAssertion = proof.failed.filter((f) => f.assertion)
  const failedOnce = new Set((proven.red?.failed || []).map((f) => f.test))
  const passes = proof.passed.filter((t) => failedOnce.has(t))
  const broken = [...proof.errors, ...proof.setup]
  const shown = (label, tests) => tests.some((f) => namedFor(label, f.test))
  const before = (proven.red?.failed || []).filter((f) => f.assertion)
  const gone = criteria.map((c) => c.label).filter((label) => shown(label, before.filter(inOwn)) && !shown(label, before.filter((f) => !inOwn(f))) && !shown(label, onAssertion))
  const ok = onAssertion.length > 0 && !broken.length && !passes.length && !gone.length
  const names = owed.map((c) => c.sha.slice(0, 12)).join(', ')
  const why = broken.length
    ? `${broken.length} errored or failed in their setup: ${broken.map((e) => e.test).join(', ')}`
    : passes.length
      ? `${passes.join(', ')} failed at red and ${passes.length > 1 ? 'pass' : 'passes'} there as corrected`
      : gone.length
        ? `no test named for ${gone.join(', ')} fails there any more, as one did at red`
        : `${onAssertion.length || 'none'} failed on an assertion`
  for (const c of owed) writeJson(correctionFile(dir, c.sha), { commit: c.sha, patch: commitPatch(root, c.sha), over: proven.sha, story, ok, why, ...proof, at: now() })
  const text = [`red of ${names} on the tree of ${proven.sha.slice(0, 12)}, none of the code in it: ${ok ? 'red' : 'not red'}: ${why}${ok ? '' : ': correct it in another commit, and answer the finding again with that one'}`, ...onAssertion.map((f) => `  failed: ${f.test}`)].join('\n')
  return { status: ok ? 0 : 1, data: { story, commits: owed.map((c) => c.sha), over: proven.sha, ok, why, ...proof }, text, story, fields: { commit: last.sha, ok } }
}

export const red = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const from = base(root, cfg)
  const mine = changeOf(root, cfg, from, story)
  if (!mine.length) refuse(`no commit of ${story} yet: commit its tests alone, with the Story: trailer`)
  const said = readBrief(recordsOf(root, cfg, story))
  if (testsOnly(cfg, mine, said?.epic_path)) {
    refuse(`${story} changes the tests alone, its epic aside: it has no red, since no test should fail: run gate`)
  }
  const testsCommit = testsCommitOf(cfg, mine)
  // A refactor (its Refactor field) changes no behaviour: its tests, when it has any, pin what it keeps.
  const refactor = said?.story?.refactor || null
  if (refactor && !testsCommit.tests) refuse(`${story} is a refactor with no tests commit: it has no red, its guard the black-box tests already there: run gate`)
  // A tests commit holds tests alone, or tests with the manifests that only add the packages they use (P26).
  const strays = strayPaths(cfg, testsCommit)
  if (strays.length) {
    refuse(`the tests commit ${testsCommit.sha.slice(0, 12)} holds paths that are not tests: ${strays.join(', ')}${strays.some((p) => /(^|\/)Cargo\.(toml|lock)$/.test(p)) ? ' (a tests commit may add packages to Cargo.lock, changing none it holds, with root [workspace.dependencies] entries that only test crates use)' : ''}`)
  }
  // Once the tests commits the story opens with are proved, what is owed is a correction made since the code began.
  const dir = recordsOf(root, cfg, story)
  const proven = testsCommitOf(cfg, mine, dir, (r, sha) => sameChange(root, from, r, sha))
  const owed = proven.red?.ok && proven.index === proven.count - 1 ? unprovenFixes(root, cfg, dir, mine, proven, testsFindings(reviewRecords(root, cfg, story))) : []
  if (owed.length) return proveFixes(root, cfg, story, dir, proven, owed, (said?.criteria || []).filter((c) => c.tag === 'test'))
  // Every test path the leading tests commits hold, run as the last of them has it.
  const paths = testsCommit.paths
  const here = head(root) === testsCommit.sha
  const changed = here ? dirty(root) : []
  if (changed.length) refuse(`the tree is not clean: ${changed.join(', ')}`)
  const proof = here ? prove(root, cfg, paths) : beside(root, testsCommit.sha, (where) => prove(where, cfg, paths))
  const onAssertion = proof.failed.filter((f) => f.assertion)
  // Each `test` criterion of the brief needs a test named for it that failed on an assertion (D-028); a refactor's are
  // kept, never proven red. One whose named tests all pass already is no refusal, since a criterion an earlier story made
  // true has nothing left to fail: red names it, and the tests reviewer judges whether it was true or its tests assert
  // nothing new.
  const criteria = refactor ? [] : (said?.criteria || []).filter((c) => c.tag === 'test')
  const failing = (c) => onAssertion.some((f) => namedFor(c.label, f.test))
  const passing = criteria.filter((c) => !failing(c) && proof.passed.some((t) => namedFor(c.label, t))).map((c) => c.label)
  const unproven = criteria.filter((c) => !failing(c) && !passing.includes(c.label)).map((c) => c.label)
  const why = proof.errors.length
    ? `${proof.errors.length} errored: ${proof.errors.map((e) => e.test).join(', ')}`
    : proof.setup.length
    ? `${proof.setup.length} failed in ${proof.setup.length === 1 ? 'its' : 'their'} setup: ${[...new Set(proof.setup.map((f) => f.what))].join(', ')}`
    : onAssertion.length
      ? unproven.length
        ? `no test named for ${unproven.join(', ')} failed on an assertion: name each test for the criterion it proves (\`${unproven[0].toLowerCase()}_…\`), one at least failing for each`
        : `${onAssertion.length} failed on an assertion`
      : proof.failed.length
        ? 'none failed on an assertion'
        : 'none failed'
  const ok = onAssertion.length > 0 && proof.errors.length === 0 && proof.setup.length === 0 && unproven.length === 0
  // A refactor's tests that all pass on the code as it is prove what it must keep: no red, and no verdict against it.
  const kept = Boolean(refactor) && !ok && !proof.failed.length && !proof.errors.length && !proof.setup.length && proof.passed.length > 0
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
    unproven,
    passing,
    ...proof,
    at: now(),
  }
  writeJson(path.join(recordsOf(root, cfg, story), `red-${testsCommit.sha}.json`), record)
  const text = [
    kept
      ? `red at ${testsCommit.sha.slice(0, 12)}: a refactor with no red: ${record.why.replace(/^a refactor: /, '')}, as a refactor's should (the gate holds it to the black-box tests and goldens already there)`
      : `red at ${testsCommit.sha.slice(0, 12)}: ${ok ? 'red' : 'not red'}: ${why}`,
    ...onAssertion.map((f) => `  failed: ${f.test}`),
    ...passing.map((l) => `  ${l}: its tests pass already, none failed: the tests reviewer judges whether it was true before this story or its tests assert nothing new`),
    ...proof.failed.filter((f) => !f.assertion).map((f) => `  failed, not on an assertion: ${f.test}: ${f.message}`),
    ...proof.errors.map((e) => `  errored: ${e.test}: ${e.message}`),
    ...proof.setup.map((f) => `  failed in its setup (${f.what}): ${f.test}: ${f.message}`),
    ...(proof.passed.length ? [`  already passing: ${proof.passed.length} (${proof.passed.slice(0, 5).join(', ')}${proof.passed.length > 5 ? ', …' : ''})`] : []),
  ].join('\n')
  return { status: ok || kept ? 0 : 1, data: record, text, story, fields: { commit: testsCommit.sha, ok, refactor: kept } }
}
