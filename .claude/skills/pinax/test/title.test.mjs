// The build loop's offline tests of what push and land say and sign (D-028): the story's own title as a Conventional
// Commit, and the squashed commit signed as `git commit` would sign it, through a stand-in for gpg, never a real agent:
// `scripts/dev test .claude/skills/pinax/test/title.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, world, landStory, reviewBy } from './harness.mjs'
import { stepNext } from './harness-next.mjs'
import { commitWith } from './harness-ci.mjs'
import { titleOf } from '../loop/push.mjs'

const gh = (w) => fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8')
const remoteHead = (w) => w.sh(['git', 'rev-parse', 'refs/heads/story/ST01'], w.remote)

test("a story whose code commits are all fixes is titled fix, by the scope most of its files are under, with the story's own title", () => {
  const w = world('title-fix', { at: 'tested' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'fix(views): a first part')
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() { }\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'fix(new): the thing')
  w.commit({ 'crates/pinax-new/src/b.rs': 'pub fn b() {}\n' }, 'fix(new): the other thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'a1')
  reviewBy(w, w.records, 'closing', 'c1')
  assert.equal(w.loop('push').status, 0)
  assert.match(gh(w), /^pr create --base main --head story\/ST01 --title fix\(new\): A thing --body-file - --draft$/m)
  assert.match(fs.readFileSync(path.join(w.fake, 'pr-body'), 'utf8'), /^- views: a first part\n- new: the thing; the other thing$/m, 'what changed, by area')
})

// A stand-in for gpg as git calls it (`--status-fd=2 -bsau <key>` to sign, `--verify` for %G?): its arguments logged, a
// signature made of nothing that differs at each call (as a real one does), and the status lines git looks for; every
// signature verifies; `fail` makes signing refuse.
const fakeGpg = (w, fail = false) => {
  const file = path.join(w.fake, 'gpg')
  const calls = `${w.fake}/gpg-calls`
  const verify = "printf '[GNUPG:] NEWSIG\\n[GNUPG:] GOODSIG 0000 stand-in\\n[GNUPG:] VALIDSIG 0000 2026-01-01 0 4 0 1 8 00 0000\\n[GNUPG:] TRUST_ULTIMATE 0 pgp\\n'"
  const sign = fail
    ? 'echo "gpg: signing failed: No secret key" >&2\nexit 2\n'
    : `printf '\\n[GNUPG:] SIG_CREATED D 1 8 00 1 X\\n' >&2\nprintf -- '-----BEGIN PGP SIGNATURE-----\\n\\nstand-in %s\\n-----END PGP SIGNATURE-----\\n' "$(wc -l < ${calls})"\n`
  fs.writeFileSync(file, `#!/usr/bin/env bash\necho "$*" >> ${calls}\ncat > /dev/null\ncase " $* " in *" --verify "*) ${verify}; exit 0 ;; esac\n${sign}`, { mode: 0o755 })
  w.sh(['git', 'config', 'commit.gpgsign', 'true'])
  w.sh(['git', 'config', 'gpg.program', file])
}

test('with commit.gpgsign on, the squashed commit is signed with the key user.signingkey names, and a push run again sends nothing new', () => {
  const w = world('sign-on', { at: 'ready' })
  fakeGpg(w)
  w.sh(['git', 'config', 'user.signingkey', 'ABCD1234'])
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  const squash = remoteHead(w)
  assert.match(w.sh(['git', 'cat-file', 'commit', squash], w.remote), /^gpgsig -----BEGIN PGP SIGNATURE-----$/m, 'signed')
  assert.match(fs.readFileSync(path.join(w.fake, 'gpg-calls'), 'utf8'), /-bsau ABCD1234/, "with the key user.signingkey names")
  assert.equal(JSON.parse(fs.readFileSync(path.join(w.records, 'push.json'), 'utf8')).signed, true)
  assert.equal(w.sh(['git', 'log', '-1', '--format=%G?', squash]), 'G')
  const signings = () => fs.readFileSync(path.join(w.fake, 'gpg-calls'), 'utf8').split('\n').filter((l) => / -bsau /.test(l)).length
  const before = signings()
  assert.equal(w.loop('push').status, 0)
  assert.equal(signings(), before, 'nothing signed again')
  assert.equal(remoteHead(w), squash, 'the signed commit the branch holds is kept, though a new signature would differ')
})

test("when GitHub rebases a branch behind the base, land signs GitHub's unsigned commit again and sends it in its place", () => {
  const w = world('sign-rebased', { at: 'ready', config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  fakeGpg(w)
  assert.equal(w.loop('push').status, 0)
  assert.equal(w.loop('ci').status, 0)
  w.land({ 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): another lane')
  const first = w.loop('land')
  assert.equal(first.status, 0, first.out + first.err)
  assert.match(first.out, /GitHub rebased it, its head now [0-9a-f]{12} \(signed again here\): its checks are followed/)
  const head = remoteHead(w)
  const updated = JSON.parse(fs.readFileSync(path.join(w.records, 'push.json'), 'utf8')).updated[0]
  assert.equal(updated.to, head)
  assert.notEqual(updated.rebased, head, "GitHub's commit replaced")
  assert.equal(w.sh(['git', 'log', '-1', '--format=%G?', updated.rebased]), 'N', "GitHub's rebase is unsigned")
  assert.equal(w.sh(['git', 'log', '-1', '--format=%G?', head]), 'G')
  assert.equal(w.sh(['git', 'rev-parse', `${head}^{tree}`, `${head}^`], w.remote), w.sh(['git', 'rev-parse', `${updated.rebased}^{tree}`, `${updated.rebased}^`], w.remote))
  assert.equal(stepNext(w, 0, 'ci').step, 'land')
  assert.equal(w.loop('land').status, 0)
})

test('the title says what the story is: a refactor, tests alone, docs alone; a spec change keeps its first commit', () => {
  const cfg = JSON.parse(fs.readFileSync(new URL('../loop/config.json', import.meta.url), 'utf8'))
  const c = (subject, ...paths) => ({ subject, files: paths.map((p) => ({ path: p, status: 'M' })) })
  const said = (story) => ({ story: { title: 'A thing', ...story }, epic_path: 'docs/design/epics/ep01-a.md' })
  const tests = c('test(kernel): the thing works', 'tests/tests/a.rs')
  assert.equal(titleOf(cfg, 'ST01', said({ refactor: 'its output' }), [c('refactor(views): one source', 'crates/pinax-views/src/lib.rs')]), 'refactor(views): A thing')
  assert.equal(titleOf(cfg, 'ST01', said(), [tests, c('test(kernel): more', 'tests/tests/b.rs', 'docs/design/epics/ep01-a.md')]), 'test(kernel): A thing')
  assert.equal(titleOf(cfg, 'ST01', said(), [tests, c('docs(build): the manual', 'docs/manual.md')]), 'docs(build): A thing')
  assert.equal(titleOf(cfg, 'ST01', said(), [tests, c('fix(new): x', 'crates/a.rs'), c('feat(new): y', 'crates/b.rs')]), 'feat(new): A thing')
  assert.equal(titleOf(cfg, 'spec-abc', { story: {} }, [c('docs(build): ST33 says what', 'docs/design/epics/ep14.md'), c('docs(build): more', 'docs/x.md')]), 'docs(build): ST33 says what')
})

const CONFIG = JSON.parse(fs.readFileSync(new URL('../loop/config.json', import.meta.url), 'utf8'))
// The title of a story of these commits, each its subject and the files it changed (`-<file>` for one it deleted).
const titled = (...commits) => titledAs({}, ...commits)
const titledAs = (story, ...commits) =>
  titleOf(
    CONFIG,
    'ST01',
    { story: { title: 'A thing', ...story }, epic_path: 'docs/design/epics/ep01-a.md' },
    commits.map(([subject, ...files]) => ({ subject, files: files.map((f) => (f.startsWith('-') ? { path: f.slice(1), status: 'D' } : { path: f, status: 'A' })) })),
  )

test('ac192h: a story that changes nothing a release holds is sent as build, by its scope and its own title', () => {
  const w = world('ac192h-sent', { at: 'tested' })
  w.commit({ 'site/index.md': 'a page\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(site): the thing')
  const gated = w.loop('gate')
  assert.equal(gated.status, 0, gated.out + gated.err)
  reviewBy(w, w.records, 'general', 'a1')
  reviewBy(w, w.records, 'closing', 'c1')
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.out + pushed.err)
  assert.match(gh(w), /^pr create --base main --head story\/ST01 --title build\(site\): A thing --body-file - --draft$/m)
  assert.equal(w.sh(['git', 'log', '-1', '--format=%s', remoteHead(w)]), 'build(site): A thing', 'the commit a version follows from')
})

test('ac192h: each folder a release holds keeps the type of the story that changes it, and what it does not hold keeps none', () => {
  for (const held of ['crates/pinax-kernel/src/lib.rs', 'web/src/app.tsx', 'skills/pinax/SKILL.md', 'nix/module.nix', 'nix/hooks/session-start.sh', 'web/package-lock.json', 'crates/pinax-cli/Cargo.toml']) {
    assert.equal(titled(['feat(a): x', held]), 'feat(a): A thing', held)
    assert.equal(titled(['fix(a): x', 'AGENTS.md'], ['fix(a): y', held, 'site/a.md']), 'fix(a): A thing', `${held} among others`)
    assert.equal(titled(['feat(a): x', `-${held}`]), 'feat(a): A thing', `${held} deleted`)
  }
  for (const other of ['AGENTS.md', 'site/web/a.md', '.claude/skills/pinax/loop/gate.mjs', 'scripts/dev', 'tests/src/lib.rs', '.github/workflows/ci.yml', 'tools/archcheck/src/main.rs', 'xtask/src/main.rs', 'docs/a.md', 'web.md']) {
    assert.equal(titled(['feat(a): x', other]), 'build(a): A thing', other)
    assert.equal(titled(['fix(a): x', other]), 'build(a): A thing', other)
    assert.equal(titled(['feat(a): x', other, 'changelog.d/ST01.new.md']), 'build(a): A thing', `${other}, whatever note it wrote`)
  }
})

test('ac192h: a story that changes a manifest, a lock file or the flake alone keeps its type when it wrote a note for who uses Pinax', () => {
  for (const built of ['Cargo.toml', 'Cargo.lock', 'flake.nix', 'flake.lock']) {
    for (const kind of ['new', 'changed', 'fixed', 'removed']) assert.equal(titled(['fix(a): x', built, 'AGENTS.md', `changelog.d/ST01.${kind}.md`]), 'fix(a): A thing', `${built}, ${kind}`)
    assert.equal(titled(['feat(a): x', built, 'changelog.d/ST01.changed.md']), 'feat(a): A thing', built)
    assert.equal(titled(['fix(a): x', built]), 'build(a): A thing', `${built}, no note`)
    assert.equal(titled(['fix(a): x', built, 'changelog.d/ST01.internal.md']), 'build(a): A thing', `${built}, a note that nobody who uses Pinax meets it`)
    assert.equal(titled(['fix(a): x', built, 'changelog.d/ST02.fixed.md']), 'build(a): A thing', `${built}, another story's note`)
    assert.equal(titled(['fix(a): x', built, 'changelog.d/ST01.fixed.md'], ['fix(a): y', '-changelog.d/ST01.fixed.md']), 'build(a): A thing', `${built}, a note taken back`)
  }
  // The root's own alone: the tests' manifest or the site's lock file is built into nothing.
  for (const other of ['tests/Cargo.toml', 'site/package-lock.json']) assert.equal(titled(['fix(a): x', other, 'changelog.d/ST01.fixed.md']), 'build(a): A thing', other)
})

test('ac192h: what is titled feat for want of one type is build too when nothing a release holds changed', () => {
  assert.equal(titled(['feat(a): x', 'scripts/dev'], ['docs(a): y', 'docs/a.md']), 'build(a): A thing')
  assert.equal(titled(['fix(a): x', 'scripts/dev'], ['docs(a): y', 'docs/a.md']), 'build(a): A thing')
  assert.equal(titled(['ci(a): x', '.github/workflows/ci.yml']), 'build(a): A thing')
})

test('ac192h: a type that raises no version stays as it is', () => {
  assert.equal(titledAs({ refactor: 'its output' }, ['refactor(a): x', 'scripts/dev']), 'refactor(a): A thing')
  assert.equal(titled(['docs(a): x', 'AGENTS.md']), 'docs(a): A thing')
  assert.equal(titled(['test(a): x', 'tests/tests/a.rs'], ['test(a): y', 'tests/tests/b.rs', 'docs/design/epics/ep01-a.md']), 'test(a): A thing')
})

test('ac192i: a story with a commit marked ! is titled with !, wherever the mark is, and one with none is not', () => {
  assert.equal(titled(['test(gate): x', 'tests/tests/a.rs'], ['fix(gate)!: y', 'crates/a.rs'], ['fix(gate): z', 'crates/b.rs']), 'fix(gate)!: A thing')
  assert.equal(titled(['feat(gate): y', 'crates/a.rs'], ['fix(gate)!: z', 'crates/b.rs']), 'feat(gate)!: A thing')
  assert.equal(titled(['feat!: y', 'crates/a.rs']), 'feat!: A thing')
  assert.equal(titled(['test(gate)!: x', 'tests/tests/a.rs'], ['fix(gate): y', 'crates/a.rs']), 'fix(gate)!: A thing', 'on the tests alone')
  assert.equal(titled(['docs(gate)!: x', 'docs/a.md']), 'docs(gate)!: A thing')
  assert.equal(titledAs({ refactor: 'its output' }, ['refactor(gate)!: x', 'crates/a.rs']), 'refactor(gate)!: A thing')
  assert.equal(titled(['fix(gate)!: y', 'scripts/dev']), 'build(gate)!: A thing')
  assert.equal(titled(['fix(gate): stop! now: y', 'crates/a.rs']), 'fix(gate): A thing')
})

test('ac192i: the mark reaches the pull request and the commit that is sent', () => {
  const w = world('ac192i-sent', { at: 'tested' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'fix(gate)!: the thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'a1')
  reviewBy(w, w.records, 'closing', 'c1')
  assert.equal(w.loop('push').status, 0)
  assert.match(gh(w), /--title fix\(gate\)!: A thing --body-file/)
  assert.equal(w.sh(['git', 'log', '-1', '--format=%s', remoteHead(w)]), 'fix(gate)!: A thing')
})

test('ac254a: a story is merged as Merge #n: its title without its type, its scope and its mark, and its own commit and its pull request keep them', () => {
  const w = world('ac254a-marked', { at: 'tested' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'fix(gate)!: the thing')
  commitWith(w, { 'crates/pinax-new/src/b.rs': 'pub fn b() {}\n' }, 'fix(gate): the other thing', 'Story: ST01\nFixes-story: ST02')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'a1')
  reviewBy(w, w.records, 'closing', 'c1')
  assert.equal(w.loop('push').status, 0)
  landStory(w)
  const said = (rev, format) => w.sh(['git', 'log', '-1', `--format=${format}`, rev], w.remote)
  assert.match(said('main', '%B'), /^Merge #5: A thing\n\nST01: A thing \(EP1\)\n\nWhat the thing does\.\n\nWhat changed, by area:\n\n- kernel: the thing works \(tests\)\n- gate: the thing; the other thing\n\nStory: ST01\nFixes-story: ST02\n*$/, 'the merge')
  assert.equal(said('main^2', '%s'), 'fix(gate)!: A thing', "the story's own commit")
  assert.match(gh(w), /^pr create .* --title fix\(gate\)!: A thing --body-file/m, 'the pull request')
  assert.doesNotMatch(gh(w), /^pr edit .*--title (?!fix\(gate\)!: A thing )/m, 'never titled again')
})

test('land merges a push recorded before D-028, with no description, with its title and trailers alone', () => {
  const w = world('land-no-description', { at: 'pushed', config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  const file = path.join(w.records, 'push.json')
  const { description, ...pushed } = JSON.parse(fs.readFileSync(file, 'utf8'))
  assert.ok(description)
  fs.writeFileSync(file, JSON.stringify(pushed))
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('land').status, 0)
  assert.match(w.sh(['git', 'log', '-1', '--format=%B', 'main'], w.remote), /^Merge #5: A thing\n\nStory: ST01\n*$/)
})

test('a signature that fails ends the push with its message, and nothing unsigned is pushed in its place', () => {
  const w = world('sign-fails', { at: 'ready' })
  const tip = w.sh(['git', 'rev-parse', 'HEAD'])
  fakeGpg(w, true)
  const pushed = w.loop('push')
  assert.equal(pushed.status, 1, pushed.out + pushed.err)
  assert.match(pushed.out, /the squashed commit was not made, so nothing is pushed: git commit \(signing it\) failed: .*signing failed: No secret key/s)
  // An ordinary commit that fails leaves the story as it was (D-030): HEAD at its own commits, nothing staged.
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD']), tip, "HEAD back at the story's own commits")
  assert.equal(w.sh(['git', 'status', '--porcelain']), '', 'nothing left staged')
  assert.equal(w.sh(['git', 'ls-remote', w.remote, 'refs/heads/story/ST01']), '', 'no branch pushed')
})

test("a commit hook that changes what the squash holds ends the push: only the tree the gate read is sent", () => {
  const w = world('hook-changes-tree', { at: 'ready' })
  const tip = w.sh(['git', 'rev-parse', 'HEAD'])
  const hook = path.join(w.work, '.git', 'hooks', 'pre-commit')
  fs.mkdirSync(path.dirname(hook), { recursive: true })
  fs.writeFileSync(hook, '#!/bin/sh\necho formatted > formatted.txt\ngit add formatted.txt\n', { mode: 0o755 })
  const pushed = w.loop('push')
  assert.equal(pushed.status, 1, pushed.out + pushed.err)
  assert.match(pushed.out, /the squashed commit's tree is not the tree the gate read \(a commit hook changed what it holds\), so nothing is pushed/)
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD']), tip, "HEAD back at the story's own commits")
  assert.equal(w.sh(['git', 'ls-remote', w.remote, 'refs/heads/story/ST01']), '', 'no branch pushed')
})

test('a story whose notes say that nobody who uses Pinax meets it is sent as build, whatever folder it changed', () => {
  for (const type of ['feat', 'fix']) {
    assert.equal(titled([`${type}(a): x`, 'web/package-lock.json', 'changelog.d/ST01.internal.md']), 'build(a): A thing')
    assert.equal(titled([`${type}(a): x`, 'web/src/app.tsx', 'changelog.d/ST01.internal.md', 'changelog.d/ST01.fixed.md']), `${type}(a): A thing`, 'one of its notes is for who uses Pinax')
    assert.equal(titled([`${type}(a): x`, 'web/src/app.tsx', 'changelog.d/ST02.internal.md']), `${type}(a): A thing`, "another story's note")
    assert.equal(titled([`${type}(a): x`, 'web/src/app.tsx', 'changelog.d/ST01.internal.md'], [`${type}(a): y`, '-changelog.d/ST01.internal.md']), `${type}(a): A thing`, 'a note taken back')
  }
})

test('a story of fixes is a fix, though tests were committed after its first fix', () => {
  const tests = ['test(a): t', 'tests/tests/a.rs']
  assert.equal(titled(tests, ['fix(a): x', 'crates/a.rs'], tests, ['fix(a): y', 'crates/b.rs']), 'fix(a): A thing')
  assert.equal(titled(tests, ['fix(a): x', 'crates/a.rs'], tests, ['feat(a): y', 'crates/b.rs']), 'feat(a): A thing')
})
