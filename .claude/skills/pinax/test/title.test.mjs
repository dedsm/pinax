// The build loop's offline tests of what push and land say and sign (D-028): the story's own title as a Conventional
// Commit, and the squashed commit signed as `git commit` would sign it, through a stand-in for gpg, never a real agent:
// `scripts/dev test .claude/skills/pinax/test/title.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { EPIC, RED, world, pushStory, reviewBy, nextOf } from './harness.mjs'
import { titleOf } from '../loop/gate.mjs'

const gh = (w) => fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8')
const remoteHead = (w) => w.sh(['git', 'rev-parse', 'refs/heads/story/ST01'], w.remote)

test("a story whose code commits are all fixes is titled fix, by the scope they name most, with the story's own title", () => {
  const w = world('title-fix')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn ac1_works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  reviewBy(w, w.records, 'tests', 't1')
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'fix(views): a first part')
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() { }\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'fix(new): the thing')
  w.commit({ 'crates/pinax-new/src/b.rs': 'pub fn b() {}\n' }, 'fix(new): the other thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'a1')
  reviewBy(w, w.records, 'audit', 'au1')
  assert.equal(w.loop('ready').status, 0)
  assert.equal(w.loop('push').status, 0)
  assert.match(gh(w), /^pr create --base main --head story\/ST01 --title fix\(new\): A thing --body-file -$/m)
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
  const w = world('sign-on')
  pushStory(w, { push: false })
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
  const w = world('sign-rebased', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushStory(w, { push: false })
  fakeGpg(w)
  assert.equal(w.loop('push').status, 0)
  assert.equal(w.loop('ci').status, 0)
  w.land({ 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }, 'feat(kernel): another lane')
  const first = w.loop('land')
  assert.equal(first.status, 0, first.out + first.err)
  assert.match(first.out, /GitHub rebased it, its head now [0-9a-f]{12} \(signed again here\): run ci, then land again/)
  const head = remoteHead(w)
  const updated = JSON.parse(fs.readFileSync(path.join(w.records, 'push.json'), 'utf8')).updated[0]
  assert.equal(updated.to, head)
  assert.notEqual(updated.rebased, head, "GitHub's commit replaced")
  assert.equal(w.sh(['git', 'log', '-1', '--format=%G?', updated.rebased]), 'N', "GitHub's rebase is unsigned")
  assert.equal(w.sh(['git', 'log', '-1', '--format=%G?', head]), 'G')
  assert.equal(w.sh(['git', 'rev-parse', `${head}^{tree}`, `${head}^`], w.remote), w.sh(['git', 'rev-parse', `${updated.rebased}^{tree}`, `${updated.rebased}^`], w.remote))
  assert.equal(w.loop('ci').status, 0)
  assert.equal(nextOf(w).step, 'land')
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

test('land merges a push recorded before D-028, with no description, with its subject and trailers alone', () => {
  const w = world('land-no-description', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushStory(w)
  const file = path.join(w.records, 'push.json')
  const { description, ...pushed } = JSON.parse(fs.readFileSync(file, 'utf8'))
  assert.ok(description)
  fs.writeFileSync(file, JSON.stringify(pushed))
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('land').status, 0)
  assert.match(w.sh(['git', 'log', '-1', '--format=%B', 'main'], w.remote), /^feat\(new\): A thing \(#5\)\n\nStory: ST01\n*$/)
})

test('a signature that fails ends the push with its message, and nothing unsigned is pushed in its place', () => {
  const w = world('sign-fails')
  pushStory(w, { push: false })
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

test("a commit hook that changes what the squash holds ends the push: only the tree ready read is sent", () => {
  const w = world('hook-changes-tree')
  pushStory(w, { push: false })
  const tip = w.sh(['git', 'rev-parse', 'HEAD'])
  const hook = path.join(w.work, '.git', 'hooks', 'pre-commit')
  fs.mkdirSync(path.dirname(hook), { recursive: true })
  fs.writeFileSync(hook, '#!/bin/sh\necho formatted > formatted.txt\ngit add formatted.txt\n', { mode: 0o755 })
  const pushed = w.loop('push')
  assert.equal(pushed.status, 1, pushed.out + pushed.err)
  assert.match(pushed.out, /the squashed commit's tree is not the tree ready read \(a commit hook changed what it holds\), so nothing is pushed/)
  assert.equal(w.sh(['git', 'rev-parse', 'HEAD']), tip, "HEAD back at the story's own commits")
  assert.equal(w.sh(['git', 'ls-remote', w.remote, 'refs/heads/story/ST01']), '', 'no branch pushed')
})
