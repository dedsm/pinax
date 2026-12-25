// The build loop's offline tests of push's squash onto the base and the story's branch it replaces (D-026):
// `scripts/dev test .claude/skills/pinax/test/squash.test.mjs`, and every file of the folder in scripts/check.d/loop.
// The world each test builds is harness.mjs's; its gh's pull request lives on the world's remote.
import assert from 'node:assert/strict'
import path from 'node:path'
import { test } from 'node:test'
import { world, pushStory, reviewBy, nextOf } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { fast, remoteRev } from './harness-ci.mjs'

test('push refuses a HEAD the base has moved past, sending the build to rebase and gate; then it squashes onto the new tip', () => {
  const w = world('push-moved', { ...fast, at: 'ready' })
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  const refused = w.loop('push')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out, /origin\/main has moved past where HEAD left it .*git rebase origin\/main\), gate again, then ready and push/)
  assert.throws(() => remoteRev(w, 'refs/heads/story/ST01'), 'nothing pushed')
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  assert.equal(nextOf(w).step, 'gate')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('ready').status, 0)
  assert.equal(w.loop('push').status, 0)
  assert.equal(remoteRev(w, 'refs/heads/story/ST01^'), remoteRev(w, 'main'), "squashed onto the base's new tip")
})

test("a later push replaces the story's branch only with a lease on the head the loop last knew", () => {
  const w = world('push-lease', { ...fast, at: 'pushed' })
  const first = remoteRev(w, 'refs/heads/story/ST01')
  // Pushed again from the same HEAD: the same squashed commit, nothing sent.
  const again = w.loop('push')
  assert.equal(again.status, 0, again.out + again.err)
  assert.equal(remoteRev(w, 'refs/heads/story/ST01'), first, 'the same HEAD on the same base squashes to the same commit')
  // Someone else moves the branch: the lease refuses to replace what the loop never saw.
  const other = path.join(path.dirname(w.work), 'other-lease')
  w.sh(['git', 'clone', '-q', '-b', 'story/ST01', w.remote, other], path.dirname(w.work))
  w.sh(['git', 'commit', '-q', '--allow-empty', '-m', 'chore: not the loop'], other)
  w.sh(['git', 'push', '-q', 'origin', 'story/ST01'], other)
  const moved = remoteRev(w, 'refs/heads/story/ST01')
  w.sh(['git', 'commit', '-q', '--amend', '--no-edit', '--date=2026-12-20T01:00:00Z'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g2')
  assert.equal(w.loop('ready').status, 0)
  const refused = w.loop('push')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out, /to story\/ST01 was refused/)
  assert.equal(remoteRev(w, 'refs/heads/story/ST01'), moved, 'the branch is left as it was')
  assert.equal(remoteRev(w, 'main'), w.sh(['git', 'rev-parse', 'origin/main']), 'main untouched')
})

test("push squashes the story's own commits alone: one of another story, or of none, under HEAD is refused", () => {
  const w = world('push-strays', fast)
  w.write('crates/pinax-kernel/src/other.rs', 'pub fn other() {}\n')
  w.sh(['git', 'add', 'crates/pinax-kernel/src/other.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'feat(kernel): another story, not landed', '-m', 'Why.', '-m', 'Story: ST09'])
  const stray = w.sh(['git', 'rev-parse', 'HEAD'])
  pushStory(w, { push: false })
  const refused = w.loop('push')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out, new RegExp(`${stray.slice(0, 12)} \\(ST09\\) feat\\(kernel\\): another story, not landed`))
  assert.throws(() => remoteRev(w, 'refs/heads/story/ST01'), 'nothing pushed')
})

test("a squash rebased here through a conflict is still read as the story's commits: gated again, never a dead end", () => {
  const w = world('land-conflict-squash', { ...fast, at: 'pushed' })
  assert.equal(w.loop('ci').status, 0)
  // Another lane changes the story's own file; GitHub cannot rebase the pull request, so land names the local path.
  w.land({ 'crates/pinax-new/src/lib.rs': 'pub fn other() {}\n' }, 'feat(new): another lane')
  w.answers({ 'pr-update.exit': '1' })
  const land = w.loop('land')
  assert.equal(land.status, 1)
  assert.match(land.out, /rebase onto it here \(git rebase origin\/main\), gate again, then ready and push/)
  w.sh(['git', 'fetch', '-q', 'origin'])
  assert.throws(() => w.sh(['git', 'rebase', '-q', 'origin/main']), 'the rebase meets the conflict')
  w.write('crates/pinax-new/src/lib.rs', 'pub fn other() {}\npub fn new() {}\n')
  w.sh(['git', 'add', 'crates/pinax-new/src/lib.rs'])
  w.sh(['git', '-c', 'core.editor=true', 'rebase', '--continue'])
  let next = nextOf(w)
  assert.equal(next.step, 'gate', `the squash, its patch changed, is the story's commits still: ${next.why}`)
  next = gateNext(w)
  assert.deepEqual(next.kinds, ['closing'], `what a conflict settled by hand changed is read: ${next.why}`)
  reviewBy(w, w.records, 'closing', 'c9')
  next = gateNext(w)
  assert.equal(next.step, 'push', next.why)
})
