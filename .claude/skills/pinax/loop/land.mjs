// land.mjs: the landing, which merges a pull request once nothing is owed and its checks passed, and has GitHub rebase one
// behind the base, its commit signed again here.
import path from 'node:path'
import { epicProblems } from './epic-problems.mjs'
import {
  config,
  currentStory,
  dirty,
  fault,
  fetchBase,
  git,
  head,
  isSpec,
  keepCommits,
  now,
  readJson,
  recordsOf,
  refuse,
  run,
  top,
  writeJson,
} from './lib.mjs'
import { fetchBranch, foreignHead, githubRebase, isAncestor, pullOf, quiet, roundBegins, signingOf, trailersOf } from './pull-request.mjs'
import { CONVENTIONAL, describe } from './push.mjs'
import { notedOf, owing, reviewRecords, state } from './review-state.mjs'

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
  // The merge commit, which `git log --first-parent` shows, says what the story did: its title without its type and scope,
  // a short description, its trailers (D-028); a push recorded before D-028 has its trailers alone. It is no Conventional
  // Commit, so that the next release's pull request lists the story once, by its own commit (D-077).
  const subject = `Merge #${number}: ${pushed.subject.match(CONVENTIONAL)[4]}`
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
