// push.mjs: the push, which squashes a gated change into one commit and opens its pull request as a draft, with its title
// and its description; and `ready`, which says what is owed before it may land.
import path from 'node:path'
import {
  blobAt,
  commitPatch,
  commits,
  config,
  currentStory,
  dirty,
  fault,
  fetchBase,
  git,
  head,
  isSpec,
  keepCommits,
  matches,
  now,
  readBrief,
  readJson,
  recordAt,
  recordsOf,
  refuse,
  run,
  testsCommitOf,
  testsOnly,
  top,
  treeOf,
  unsquash,
  writeJson,
} from './lib.mjs'
import { fetchBranch, githubRebase, isAncestor, quiet, roundBegins, signingOf, trailersOf } from './pull-request.mjs'
import { notedOf, owing, reviewRecords, state } from './review-state.mjs'

export const ready = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const tip = head(root)
  const s = state(root, cfg, story)
  const why = owing(root, cfg, recordsOf(root, cfg, story), tip, s)
  if (why.length) return { status: 1, data: { story, ready: false, why }, text: `not ready:\n${why.map((w) => `  - ${w}`).join('\n')}`, story }
  return { data: { story, commit: tip, ready: true }, text: `ready at ${tip.slice(0, 12)}: nothing is owed before it lands but its checks${s.spared ? `\n  ${s.spared}` : ''}`, story }
}

// A change reaches main through a pull request, as one commit (D-026), opened as a draft, so CI runs on it while its
// reviewers read (D-069) and nothing merges it before `land` takes that away: only a HEAD whose gate passed goes, and only
// when the base's tip is under it (else the build rebases and gates first). The story is squashed into one commit on
// the base's tip by an ordinary squash (D-030): `git reset --soft` onto the tip and `git commit`, so commit.gpgsign and
// the hooks apply as to any commit and HEAD is what is pushed; its tree is HEAD's, so the gate's and the
// reviews' records, kept by tree, stand for it. Its title is the story's own as a Conventional Commit, its body what the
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
  if (!recordAt(dir, 'gate', root, tip)?.ok) {
    return { status: 1, text: `not sent: no gate passed at HEAD ${tip.slice(0, 12)}: run gate`, story }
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
      text: `${cfg.base} has moved past where HEAD left it (now ${onto.slice(0, 12)}): rebase onto it (git rebase ${cfg.base}), gate again, and send`,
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
      text: `HEAD holds ${strays.length > 1 ? 'commits' : 'a commit'} past ${cfg.base} that ${strays.length > 1 ? 'are' : 'is'} not ${story}'s, which its squashed commit would carry under its trailer: ${strays.map((c) => `${c.sha.slice(0, 12)} ${c.story ? `(${c.story})` : '(no Story:)'} ${c.subject}`).join('; ')}: land ${strays.length > 1 ? 'them' : 'it'} first, or rebuild the branch on ${cfg.base} with the story's commits alone (git cherry-pick), then gate, and send`,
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
    // The squash holds the tree the gate read, or nothing goes: a hook that changed the index made a tree no gate saw.
    if (treeOf(root, squash) !== treeOf(root, tip)) {
      run(['git', 'reset', '--soft', '--quiet', tip], { cwd: root })
      return { status: 1, text: `the squashed commit's tree is not the tree the gate read (a commit hook changed what it holds), so nothing is pushed: HEAD is back at the story's commits, the hook's changes staged; commit them, gate and send again`, story }
    }
  }
  const originals = list.map((c) => ({ sha: c.sha, tree: c.tree, subject: c.subject, story: c.story, fixes: c.fixes, files: c.files, ...(c.lock_adds ? { lock_adds: true } : {}), ...(c.hand ? { hand: c.hand, was: c.was, settled: c.settled } : {}) }))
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
    // What the merge commit says under its title (land): the outcome and what changed by area.
    description: text.short,
    signed: Boolean(sign.length),
    originals,
    commits: originals,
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
  const open = gh(['pr', 'list', '--head', branch, '--base', into, '--state', 'open', '--json', 'number,url,isDraft', '--limit', '1'])
  if (open.status !== 0) fault(`gh pr list failed: ${open.stderr.trim()}`)
  let pr = (JSON.parse(open.stdout || '[]') || [])[0] || null
  if (pr) {
    // One taken out of draft by a landing that then failed, or by hand, is a draft again: nothing merges it before `land`.
    if (pr.isDraft === false) gh(['pr', 'ready', String(pr.number), '--undo'])
    const edited = gh(['pr', 'edit', String(pr.number), '--title', text.title, '--body-file', '-'], body)
    if (edited.status !== 0) return { status: 1, text: `pushed ${branch}, but its pull request #${pr.number} was not brought up to date:\n${edited.stderr.trim()}`, story }
  } else {
    const made = gh(['pr', 'create', '--base', into, '--head', branch, '--title', text.title, '--body-file', '-', '--draft'], body)
    const url = (made.stdout.match(/https?:\/\/\S+\/pull\/\d+/) || [])[0]
    if (made.status !== 0 || !url) return { status: 1, text: `pushed ${branch}, but its pull request was not opened:\n${`${made.stderr}${made.stdout}`.trim()}`, story }
    pr = { number: Number(url.match(/\/pull\/(\d+)$/)[1]), url }
  }
  const { pending: _, ...sent } = record
  const done = { ...sent, pr: { number: pr.number, url: pr.url }, pr_head: squash }
  writeJson(path.join(dir, 'push.json'), done)
  roundBegins(root, cfg, story, dir, squash, onto)
  return {
    data: done,
    text: `pushed ${squash.slice(0, 12)} (${list.length} ${list.length === 1 ? 'commit' : 'commits'} squashed, HEAD now the squash) to ${branch}: pull request #${pr.number} ${pr.url}`,
    story,
    fields: { commit: squash, built: record.built, squash, pr: pr.number },
  }
}

export const CONVENTIONAL = /^([a-z]+)(?:\(([^)]*)\))?(!)?: (.+)$/
// Whether a story changes what a release holds (D-077): a folder it is made of (the config's release.holds), or one of the
// root's files it is built from too (release.built) with a note of the story's own for who uses Pinax, which one of
// release.unseen's kind is not. One whose notes are all of that kind changes nothing anyone who uses Pinax meets, whatever
// it changed. A note its last commit deleted is none.
const isReleased = (cfg, story, list) => {
  const { holds, built, notes, unseen } = cfg.release
  const left = new Map(list.flatMap((c) => c.files.map((f) => [f.path, f.status])))
  const paths = [...left.keys()]
  const own = `${notes}/${story}.`
  const kinds = paths.filter((p) => p.startsWith(own) && left.get(p) !== 'D').map((p) => p.slice(own.length).split('.')[0])
  const met = kinds.some((kind) => kind !== unseen)
  return paths.some((p) => matches(holds, p)) ? met || !kinds.length : met && paths.some((p) => matches(built, p))
}
// The folder a file is in, as a scope names it: the loop's paths, a crate by its name, else the folder at the root.
const areaOf = (cfg, file) =>
  matches(cfg.loopPaths || [], file) ? 'loop' : (/^(?:crates|tools)\/(?:pinax-)?([^/]+)\//.exec(file) || /^\.?([^/]+)\//.exec(file))?.[1]
// The scope most files of the change are under (the first among equals), what every story writes, its epic and its note,
// aside. A commit's files are under the scope it names; where that is the title's type again, each is under its folder's.
const scopeOf = (cfg, type, parts) => {
  const every = [`${cfg.epics}/`, `${cfg.release.notes}/`]
  const under = new Map()
  const put = (scope, files) => under.set(scope, new Set([...(under.get(scope) || []), ...files]))
  for (const { scope, files } of parts) {
    const own = files.map((f) => f.path).filter((p) => !every.some((e) => p.startsWith(e)))
    if (scope && scope !== type) put(scope, own)
    else if (scope) for (const p of own) if (![undefined, type].includes(areaOf(cfg, p))) put(areaOf(cfg, p), [p])
  }
  return [...under].reduce((best, x) => (!best || x[1].size > best[1].size ? x : best), null)?.[0]
}
// The story's title as a Conventional Commit (D-028): its type by what the story is (a refactor, a story that reshapes
// the tests alone, a change that mends, a fix among its code commits and no feature, one whose code commits are all docs, tests
// committed among them aside, else a feature; a fix or a feature that changes
// nothing a release holds is `build`, which raises no version), marked `!` when a commit of it is (D-077), its scope what
// most of it changes (scopeOf), its words the story's title; a change to the specs alone is titled by its
// first commit, which says what it changes.
export const titleOf = (cfg, story, said, list) => {
  if (isSpec(story) || !said.story?.title) return list[0].subject
  const leading = testsCommitOf(cfg, list)
  const code = list.slice(leading?.tests || 0)
  const parts = (code.length ? code : list).flatMap((c) => {
    const m = c.subject.match(CONVENTIONAL)
    return m ? [{ type: m[1], scope: m[2], files: c.files }] : []
  })
  const types = parts.map((p) => p.type).filter((t) => t !== 'test')
  const named = said.story.refactor
    ? 'refactor'
    : testsOnly(cfg, list, said.epic_path)
      ? 'test'
      : types.includes('fix') && !types.includes('feat')
        ? 'fix'
        : types.length && types.every((t) => t === 'docs')
          ? 'docs'
          : 'feat'
  const type = ['feat', 'fix'].includes(named) && !isReleased(cfg, story, list) ? 'build' : named
  const breaks = list.some((c) => c.subject.match(CONVENTIONAL)?.[3])
  const scope = scopeOf(cfg, type, parts)
  return `${type}${scope ? `(${scope})` : ''}${breaks ? '!' : ''}: ${said.story.title}`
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
    groups.get(area).push(m ? `${m[4]}${m[1] === 'test' ? ' (tests)' : ''}` : c.subject)
  }
  return [...groups].map(([area, said]) => `- ${area}: ${said.join('; ')}`)
}

// What a commit says under its title, whole but for its trailers: of the last paragraph, where git reads them, the lines
// that are the loop's own or name who had a hand in it (`…-by:`), since any `Word: text` there is one to git.
const TRAILER = /^(?:Story|Fixes-story|[\w-]+-by):/i
const saidBy = (root, sha) => {
  const said = (git(['log', '-1', '--format=%b', sha], { cwd: root, allow: true }) || '').trim().split(/\n{2,}/)
  const last = said.pop().split('\n').filter((l) => !TRAILER.test(l))
  return [...said, ...(last.length ? [last.join('\n')] : [])].join('\n\n')
}
// Under its commit's line of the list: set in, so no paragraph that opens as a title does is read as a commit of its own
// by what writes the changelog (D-077).
const setIn = (text) => (text ? text.split('\n').map((l) => (l ? `  ${l}` : l)) : [])

// The text of the pull request and the squashed commit (D-028): the title, then a body that says what the story did: its
// outcome and its criteria, what changed by area, the reviews' findings and their answers, its size and risk, and its
// own commits last, each with its body; and the short description the merge commit carries, the outcome and what changed.
export const describe = (root, cfg, story, dir, tip, list) => {
  const said = isSpec(story) ? {} : readBrief(dir, {}) || {}
  const title = titleOf(cfg, story, said, list)
  const records = reviewRecords(root, cfg, story)
  const noted = notedOf(records).map((f) => f.id)
  const findings = records.flatMap((r) => (r.reviews || []).flatMap((v) => (v.findings || []).map((f) => ({ ...f, kind: v.kind }))))
  const answer = (f) => (f.answer?.fixed ? `fixed in ${String(f.answer.fixed).slice(0, 12)}` : f.answer?.rejected ? `rejected: ${f.answer.rejected}` : noted.includes(f.id) ? 'noted' : 'open')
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
    ...list.flatMap((c) => [`- ${c.sha.slice(0, 12)} ${c.subject}`, ...setIn(saidBy(root, c.sha))]),
    '',
  ].join('\n')
  return { title, body, short }
}
