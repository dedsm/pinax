// The build loop's offline tests of what `scripts/dev check` runs on a change of the loop's own files, alone or with documents (the loop
// config's loopOwn): the loop's tests and the checks that read documents, no Rust phase, driven with a stand-in cargo in
// planted clones, as CI runs it. `scripts/dev test .claude/skills/pinax/test/loop-class.test.mjs`, and every file of
// the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { envOf, GIT_ENV, changeTree, everyCheck, RUST_PHASES } from './harness-check.mjs'

const has = (t, rel) => fs.existsSync(path.join(t.work, rel))

// The loop's own files, as the class names them: its README, the rules, its epic.
const OWN = {
  '.claude/skills/pinax/README.md': '# The build loop\n',
  'AGENTS.md': '# Pinax: rules for agents\n',
  'docs/design/epics/ep16-build-loop.md': '# EP16: The build loop\n\nA story.\n',
}
const FAILING = `import { test } from 'node:test'\nimport assert from 'node:assert/strict'\ntest('two fails', () => assert.equal(1, 2))\n`

// What touches.mjs --class answers here, the verdict scripts/dev check and CI act on: its first line.
const classOf = (t, ...args) =>
  spawnSync('node', ['.claude/skills/pinax/loop/touches.mjs', '--class', ...args], { cwd: t.work, env: envOf(t.dir, GIT_ENV), encoding: 'utf8' }).stdout.split('\n')[0]

// The loop's tests and the checks that read documents ran, and nothing of the Rust phases nor tools; what it left out
// said, each on a line that says why. `checks`: the conformance checks that note they ran.
const loopOnly = (t, done, why, checks = ['archcheck']) => {
  assert.equal(done.status, 0, `${why}: ${done.all}`)
  // The loop's tests' report, which the gate reads for a change of the loop's paths, and none of the workspace's tests.
  assert.ok(has(t, 'junit/loop.xml'), `${why}: the loop's tests write loop.xml`)
  assert.ok(!has(t, 'junit/cargo.xml'), `${why}: no cargo.xml`)
  for (const c of done.cargo) {
    assert.match(c, /^(build|run)\b.*-p archcheck\b/, `${why}: cargo yields archcheck alone: ${done.cargo}`)
    assert.doesNotMatch(c, /pinax-cli|--workspace/, `${why}: ${c}`)
  }
  assert.deepEqual(done.tests, [], `${why}: no test of the workspace`)
  assert.ok(done.loop.includes('one'), `${why}: the loop's tests run: ${done.loop}\n${done.all}`)
  assert.deepEqual(done.checks, checks, `${why}: the checks that read it run, tools does not`)
  assert.match(done.all, /== scripts\/check\.d\/prose$/m, `${why}: prose runs`)
  for (const p of ['formatting', 'clippy', 'tests', 'doctests']) assert.ok(!done.phases.includes(p), `${why}: no ${p} phase: ${done.phases}`)
  assert.ok(done.phases.includes('scripts/check.d/loop'), `${why}: the loop's tests timed: ${done.phases}`)
  const said = done.all.split('\n').filter((l) => /left out/.test(l) && /the loop's own files alone/.test(l)).join('\n')
  for (const what of ['formatting', 'clippy', 'build', 'tests', 'doctests', 'check.d/tools']) {
    assert.ok(said.includes(what), `${why}: says it left out ${what} because the change touches the loop's own files alone: ${done.all}`)
  }
  assert.doesNotMatch(done.all, /documents alone/, `${why}: not the documents' class`)
}

test("ac108b: scripts/dev check on a change of the loop's own files alone runs the loop's tests, prose and archcheck and no Rust phase, saying what it left out and why", () => {
  const t = changeTree('loop-own-alone')
  t.commit(OWN, 'docs(build): the loop')
  assert.match(classOf(t), /^loop: /)
  loopOnly(t, t.check(), 'against where HEAD left origin/main')
  // CI's form: the range a push made.
  loopOnly(t, t.check('--since', 'HEAD~1'), 'the range since HEAD~1')
  // The loop's own files changed in the working tree alone, tracked or not.
  t.write('.claude/skills/pinax/README.md', '# The build loop, edited\n')
  t.write('.claude/agents/reader.md', '# A reader\n')
  loopOnly(t, t.check(), 'the working tree')
  // A share but the first runs nothing of it, and says so.
  const share = t.check('--tests-share', '2/2')
  assert.equal(share.status, 0, share.all)
  assert.deepEqual([share.cargo, share.checks, share.loop], [[], [], []], share.all)
  assert.match(share.all, /share 2\/2: .*left out: the change touches the loop's own files alone/)
  // The loop's tests decide its status: a failing one fails it.
  t.write('.claude/skills/pinax/test/two.test.mjs', FAILING)
  const failed = t.check()
  assert.notEqual(failed.status, 0, `a failing loop test fails the check: ${failed.all}`)
  assert.match(failed.all, /two fails/)
})

test("ac108b: the class is the loop config's, and a change of the loop's own files beside any other file runs every check", () => {
  const t = changeTree('loop-own-beside')
  assert.match(classOf(t), /^all: /, 'a change of nothing')
  // Beside a crate file in the working tree, tracked or not, the loop's own files committed.
  t.commit(OWN, 'docs(build): the loop')
  t.write('crates/pinax-kernel/src/new.rs', 'pub fn new() {}\n')
  everyCheck(t.check(), "the loop's own files committed, an untracked crate file beside them")
  assert.match(classOf(t, '--since', 'HEAD~1'), /^all: /, 'the working tree counts with --since')
  fs.rmSync(path.join(t.work, 'crates/pinax-kernel/src/new.rs'))
  t.write('crates/pinax-kernel/src/lib.rs', 'pub fn kernel() {}\n// edited\n')
  everyCheck(t.check('--since', 'HEAD~1'), "the loop's own files committed, a tracked crate file edited beside them")
  // Beside a crate file committed.
  t.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): a change')
  everyCheck(t.check(), "the loop's own files beside a crate file")
  everyCheck(t.check('--since', 'HEAD~2'), "the loop's own files beside a crate file, since HEAD~2")
  t.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  const beside = (files, why) => {
    t.commit({ 'AGENTS.md': `# Pinax: rules, ${why}\n`, ...files }, `chore: ${why}`)
    assert.match(classOf(t, '--since', 'HEAD~1'), /^all: /, why)
  }
  beside({ 'scripts/dev': `${fs.readFileSync(path.join(t.work, 'scripts/dev'), 'utf8')}# a comment\n` }, 'scripts/dev')
  beside({ '.github/workflows/ci.yml': 'name: ci\n' }, "CI's workflow")
  beside({ '.claude/skills/pinax/loop/declaration.json': '{}\n' }, "the declaration's table, which archcheck generates")
  beside({ 'Cargo.lock': 'version = 4\n' }, "Cargo's lock")
  beside({ 'flake.nix': '{ }\n' }, 'the flake')
  // The documents alone are their own class, the loop's own files alone theirs.
  t.commit({ 'docs/design/decisions/d-099-a-product-choice.md': '# D-099: A product choice, kept\n' }, 'docs: a decision')
  assert.match(classOf(t, '--since', 'HEAD~1'), /^documents: /)
  t.commit({ '.claude/skills/pinax/README.md': '# The loop, again\n' }, 'docs(build): the loop')
  assert.match(classOf(t, '--since', 'HEAD~1'), /^loop: /)
  // Where it cannot tell what the change touches, every check runs.
  assert.match(classOf(t, '--since', '0123456789abcdef0123456789abcdef01234567'), /^all: /, 'a base it cannot read')

  // With --since, the range given and not origin/main's: a crate commit origin/main does not hold, then the loop's own
  // files, since that commit.
  const r = changeTree('loop-own-since')
  r.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): a change')
  r.commit(OWN, 'docs(build): the loop')
  loopOnly(r, r.check('--since', 'HEAD~1'), 'since the crate commit')
  everyCheck(r.check(), 'against origin/main, the crate commit within it')
  // A crate file moved into the class is a change of the crate.
  r.sh(['git', 'mv', 'crates/pinax-kernel/src/lib.rs', '.claude/moved.rs'])
  r.commit({}, 'chore: a crate file moved')
  assert.match(classOf(r, '--since', 'HEAD~1'), /^all: /, "a crate file moved into the loop's own files")

  // The class follows the list the config declares.
  const d = changeTree('loop-own-declared', (cfg) => Object.assign(cfg, { loopOwn: ['AGENTS.md'] }))
  d.commit({ 'AGENTS.md': '# Rules\n' }, 'docs: the rules')
  loopOnly(d, d.check(), 'a file the config names')
  d.commit({ '.claude/skills/pinax/README.md': '# The loop, again\n' }, 'docs(build): the loop')
  everyCheck(d.check(), 'a file the config no longer names')
})

// No Rust phase and none of the loop's tests, by the reason given, while prose and archcheck run.
const noTests = (t, done, reason, why, checks = ['archcheck']) => {
  assert.equal(done.status, 0, `${why}: ${done.all}`)
  for (const p of RUST_PHASES) assert.ok(!done.phases.includes(p), `${why}: no ${p} phase: ${done.phases}`)
  assert.ok(!has(t, 'junit/cargo.xml'), `${why}: no cargo.xml`)
  assert.deepEqual(done.tests, [], `${why}: no test of the workspace`)
  assert.deepEqual(done.loop, [], `${why}: none of the loop's tests: ${done.all}`)
  assert.ok(!has(t, 'junit/loop.xml'), `${why}: no loop.xml`)
  assert.deepEqual(done.checks, checks, `${why}: the checks that read it run, tools does not`)
  assert.match(done.all, /== scripts\/check\.d\/prose$/m, `${why}: prose runs`)
  assert.match(done.all, reason, `${why}: says the loop's tests were skipped, and why`)
  const said = done.all.split('\n').filter((l) => /left out/.test(l) && /the loop's own files alone/.test(l)).join('\n')
  for (const what of ['formatting', 'clippy', 'build', 'tests', 'doctests', 'check.d/tools']) {
    assert.ok(said.includes(what), `${why}: says it left out ${what} because the change touches the loop's own files alone: ${done.all}`)
  }
}

test("ac178a: a change that touches of the loop's paths its epic alone runs none of the loop's tests, says why, and any other path of the loop beside it runs them all", () => {
  const t = changeTree('loop-epic-alone')
  const EPIC = 'docs/design/epics/ep16-build-loop.md'
  const why = /loop's tests skipped: [^\n]*none of the loop's tests reads/
  t.commit({ [EPIC]: '# EP16: The build loop\n\nA story.\n' }, 'docs(build): a story')
  noTests(t, t.check(), why, 'against where HEAD left origin/main')
  noTests(t, t.check('--since', 'HEAD~1'), why, 'the range since HEAD~1')
  // Beside the proposals list, which is none of the loop's paths: a decision on a proposal, as a retro commits it.
  const proposals = JSON.parse(fs.readFileSync(path.join(t.work, '.claude/skills/pinax/loop/config.json'), 'utf8')).proposals
  t.write(proposals, '{ "proposals": [] }\n')
  noTests(t, t.check(), why, 'beside the proposals list')
  fs.rmSync(path.join(t.work, proposals))
  // Beside a crate file every other check runs, and still none of the loop's tests.
  t.write('crates/pinax-kernel/src/new.rs', 'pub fn new() {}\n')
  const crate = t.check()
  everyCheck(crate, 'beside a crate file')
  assert.deepEqual(crate.loop, [], crate.all)
  assert.match(crate.all, why)
  fs.rmSync(path.join(t.work, 'crates/pinax-kernel/src/new.rs'))
  // Each document of the loop its tests do read, and any other of its paths, runs them all.
  for (const rel of ['docs/design/epics/index.md', 'docs/design/epics/_template.md', 'AGENTS.md', '.claude/skills/pinax/README.md', '.github/tools.env']) {
    t.write(rel, 'Changed.\n')
    const said = spawnSync('scripts/check.d/loop', [], { cwd: t.work, env: envOf(t.dir, GIT_ENV), encoding: 'utf8' })
    assert.equal(said.status, 0, said.stderr)
    assert.match(said.stdout, /one passes/, `${rel}: ${said.stdout}`)
    fs.rmSync(path.join(t.work, rel))
  }
})

test("ac113b: a change of the proposals list alone runs no Rust phase and none of the loop's tests, saying what it left out and why", () => {
  const t = changeTree('loop-own-proposals-alone')
  const proposals = JSON.parse(fs.readFileSync(path.join(t.work, '.claude/skills/pinax/loop/config.json'), 'utf8')).proposals
  t.commit({ [proposals]: '{ "proposals": [] }\n' }, 'docs(build): a decision on a proposal')
  assert.match(classOf(t), /^loop: /)
  const alone = (done, why) => noTests(t, done, /touches none of the loop's paths/, why)
  alone(t.check(), 'against where HEAD left origin/main')
  alone(t.check('--since', 'HEAD~1'), 'the range since HEAD~1')
  // Edited in the working tree alone, on a base that already holds the first edit.
  t.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  t.write(proposals, '{ "proposals": [], "edited": true }\n')
  alone(t.check(), 'the working tree')
})

// Documents and the loop's own files, one of each kind that a change of the specs of several epics touches.
const BOTH = { ...OWN, 'docs/design/epics/ep03-a.md': '# EP03: A\n\nA story.\n', 'docs/design/decisions/d-099-a-product-choice.md': '# D-099: A product choice, kept\n' }
const SAYS_BOTH = /left out[^\n]*: the change touches documents and the loop's own files alone/

test("AC258a: scripts/dev check on a change of documents and the loop's own files together runs the checks that read either and no Rust phase, saying what it left out and why", () => {
  const t = changeTree('both-kinds')
  // A check that reads documents and none of the loop's own files, on main before the change.
  t.write('scripts/check.d/pictures', '#!/usr/bin/env bash\n# check.d: reads documents\necho pictures >> "$D/checks"\n', 0o755)
  t.sh(['git', 'add', 'scripts/check.d/pictures'])
  t.commit({}, 'build: a check of the pictures')
  t.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  const CHECKS = ['archcheck', 'pictures']
  t.commit(BOTH, 'docs: two epics')
  const committed = t.check()
  loopOnly(t, committed, 'against where HEAD left origin/main', CHECKS)
  assert.match(committed.all, SAYS_BOTH)
  loopOnly(t, t.check('--since', 'HEAD~1'), 'the range since HEAD~1', CHECKS)
  const share = t.check('--tests-share', '2/2')
  assert.equal(share.status, 0, share.all)
  assert.deepEqual([share.cargo, share.checks, share.loop], [[], [], []], share.all)
  assert.match(share.all, SAYS_BOTH)
  // The first share as CI runs it, the loop's tests left to the jobs of their own.
  const first = t.check('--without', 'loop', '--tests-share', '1/2', '--since', 'HEAD~1')
  assert.equal(first.status, 0, first.all)
  assert.deepEqual([first.tests, first.checks, first.loop], [[], CHECKS, []], first.all)
  assert.match(first.all, /== scripts\/check\.d\/prose$/m)
  for (const p of RUST_PHASES) assert.ok(!first.phases.includes(p), `the first share: no ${p} phase: ${first.phases}`)
  // One kind committed, the other in the working tree.
  t.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  t.commit({ 'AGENTS.md': '# Rules, again\n' }, 'docs(build): the rules')
  t.write('docs/design/decisions/d-100-another-choice.md', '# D-100: Another choice\n')
  loopOnly(t, t.check(), 'a document in the working tree', CHECKS)
  // A loop test and the documents' check each decide its status.
  t.write('.claude/skills/pinax/test/two.test.mjs', FAILING)
  assert.notEqual(t.check().status, 0, 'a failing loop test fails the check')
  fs.rmSync(path.join(t.work, '.claude/skills/pinax/test/two.test.mjs'))
  t.write('docs/design/architecture/notes.md', 'Notes, after ST12.\n')
  assert.notEqual(t.check().status, 0, 'a failing prose fails the check')
  fs.rmSync(path.join(t.work, 'docs/design/architecture/notes.md'))
  // Of the loop's paths its epic alone, which none of its tests reads, beside another epic.
  t.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  t.commit({ 'docs/design/epics/ep03-a.md': '# EP03: A\n\nTwo.\n', 'docs/design/epics/ep16-build-loop.md': '# EP16: The build loop\n\nTwo.\n' }, 'docs: a story of each')
  noTests(t, t.check(), /loop's tests skipped: [^\n]*none of the loop's tests reads/, "the loop's epic beside another", CHECKS)
})

test("AC258b: a change of documents, the loop's own files and any other file runs every check, where one of the two kinds and no other runs no Rust phase", () => {
  const t = changeTree('both-kinds-beside')
  t.commit(BOTH, 'docs: two epics')
  loopOnly(t, t.check(), 'both kinds and no other file')
  t.write('crates/pinax-kernel/src/new.rs', 'pub fn new() {}\n')
  everyCheck(t.check(), 'an untracked crate file beside both')
  assert.match(classOf(t, '--since', 'HEAD~1'), /^all: /, 'the working tree counts with --since')
  fs.rmSync(path.join(t.work, 'crates/pinax-kernel/src/new.rs'))
  // One of the loop's paths that is none of its own files, and one generated from elsewhere.
  for (const rel of ['docs/design/epics/_template.md', '.claude/skills/pinax/loop/declaration.json', 'scripts/new', 'README.md']) {
    t.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
    t.commit({ 'AGENTS.md': `# Rules, beside ${rel}\n`, 'docs/design/decisions/d-099-a-product-choice.md': `# D-099: Beside ${rel}\n`, [rel]: '{}\n' }, 'chore: three kinds')
    assert.match(classOf(t), /^all: /, rel)
  }
})
