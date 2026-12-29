// pull-request.mjs: a story's pull request as GitHub holds it, and whether its head is one the loop made, with how its
// commits are signed and the trailers they carry, and the
// rounds of a change: what the push, CI and the landing share.
import path from 'node:path'
import {
  base,
  changeOf,
  commitPatch,
  fault,
  fixNow,
  git,
  isSpec,
  now,
  readJson,
  rebasedFrom,
  run,
  specChange,
  treeOf,
  writeJson,
} from './lib.mjs'
import { failedJobs, findingsOf, reviewRecords } from './review-state.mjs'

export const quiet = { ...process.env, GIT_TERMINAL_PROMPT: '0' }
export const isAncestor = (root, a, b) => run(['git', 'merge-base', '--is-ancestor', a, b], { cwd: root }).status === 0

// The pull request a story's push opened, as GitHub has it now: its head, its state, its merge commit and whether its
// branch is behind the base. Null when gh cannot say.
export const pullOf = (root, number) => {
  const done = run(['gh', 'pr', 'view', String(number), '--json', 'number,url,state,headRefOid,mergeCommit,mergeStateStatus'], { cwd: root, timeout: 60000 })
  if (done.status === null || done.status === 126 || done.status === 127) fault(`gh pr view could not run: ${(done.error || done.stderr).trim()}`)
  if (done.status !== 0) return null
  try {
    return JSON.parse(done.stdout || 'null')
  } catch {
    return null
  }
}

// The story's branch fetched into its remote-tracking ref, so the head GitHub holds is here to read; a fetch that fails
// leaves what was there.
export const fetchBranch = (root, pushed) =>
  run(['git', 'fetch', '--quiet', pushed.remote, `+refs/heads/${pushed.branch}:refs/remotes/${pushed.remote}/${pushed.branch}`], { cwd: root, env: quiet, timeout: 120000 })

// Whether `sha` is GitHub's rebase of the head the loop pushed (its update of the branch): one commit, its patch the
// pushed squash's, on a commit the base holds; the parent it sits on, or null. The caller fetched the branch and the base.
export const githubRebase = (root, cfg, pushed, sha) => {
  if (!pushed) return null
  const parent = git(['rev-parse', '--verify', '-q', `${sha}^`], { cwd: root, allow: true })
  const want = pushed.squash_patch || commitPatch(root, pushed.squash || pushed.pr_head)
  return parent && want && commitPatch(root, sha) === want && isAncestor(root, parent, cfg.base) ? parent : null
}
export const foreignHead = (pushed, sha) =>
  `${pushed.branch} holds ${sha.slice(0, 12)}, which is neither the commit push made (${String(pushed.pr_head).slice(0, 12)}) nor GitHub's rebase of it: ` +
  `nothing pushed there by other hands is followed; put the branch back (git push --force-with-lease=refs/heads/${pushed.branch}:${sha} ${pushed.remote} ${pushed.pr_head}:refs/heads/${pushed.branch}), or build the change into the story and push it again`

// The story's trailers on its squashed commit and its merge: Story: (none for a change to the specs alone, which has no
// story) and each Fixes-story: its commits carry, once each, in the order first carried.
export const trailersOf = (story, list) => [...(isSpec(story) ? [] : [`Story: ${story}`]), ...[...new Set(list.flatMap((c) => c.fixes || []))].map((s) => `Fixes-story: ${s}`)]

// The flags that sign a commit as `git commit` would: `-S`, with the key user.signingkey names, when commit.gpgsign is
// true; none otherwise.
export const signingOf = (root) => {
  if (git(['config', '--bool', 'commit.gpgsign'], { cwd: root, allow: true }) !== 'true') return []
  const key = git(['config', 'user.signingkey'], { cwd: root, allow: true })
  return [key ? `-S${key}` : '-S']
}

// The rounds of a change: each head of it CI runs on, and what caused it, the first apart: a finding it answers, a job that
// failed at the head before, a base that moved, else a new commit. Its report says them and the tally sums them. A head
// sent again is the round it was.
const ROUNDS = 'rounds.json'
export const roundsOf = (dir) => readJson(path.join(dir, ROUNDS), [])
export const roundBegins = (root, cfg, story, dir, sha, onto, { rebase = false } = {}) => {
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
