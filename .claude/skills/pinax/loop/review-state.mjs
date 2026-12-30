// review-state.mjs: what a change still owes, read from its commits and its records: its reviews, with their findings and
// answers, the one next step (`next`), and what is owed before it lands. A script, so a new session resumes at the step the
// branch names (AC27).
import fs from 'node:fs'
import path from 'node:path'
import { drawnOf } from './design.mjs'
import {
  LEVELS,
  SEVERE,
  base,
  blobAt,
  byTime,
  changeOf,
  commitPatch,
  config,
  correctedWhy,
  currentStory,
  epicsAt,
  fetchBase,
  fixNow,
  git,
  head,
  isSpec,
  landed,
  landedAs,
  landing,
  loopInfo,
  matches,
  mergedOutside,
  offText,
  options,
  projectDir,
  readJson,
  readLines,
  rebasedFrom,
  recordAt,
  recordsOf,
  redHeadIn,
  requestsOf,
  reviewing,
  riskNow,
  run,
  sameChange,
  specChange,
  splitOf,
  storyCommits,
  strayPaths,
  testsCommitOf,
  testsOnly,
  top,
  treeOf,
  unprovenFixes,
  unprovenOf,
  unprovenWhy,
} from './lib.mjs'
import { REPEAT, repeatsAt } from './now-and-then.mjs'

const ENTRY = `node ${config().home}/loop.mjs`

// The criteria naming the story, by the ids their text opens with, "(ST01, ST38) …" (the config's epic.criteria).
export const criteriaOf = (cfg, out, story) => {
  const re = new RegExp(cfg.epic.criteria)
  return (out.criteria || []).filter((c) => {
    const m = String(c.text || '').match(re)
    return Boolean(m) && m[1].split(/[,\s]+/).includes(story.id)
  })
}

// The reviewers the paths call whatever the risk: each risk row that names a reviewer (the architecture reviewer, on
// the declaration and its check, P14) when a path matches it. Matched on the paths alone, a docs page among them (the
// declaration is one), where the risk leaves the docs out.
export const calledBy = (cfg, paths) => [
  ...new Set((cfg.risk || []).filter((row) => row.reviewer && paths.some((p) => matches(row.paths, p))).map((row) => row.reviewer)),
]

// The story's review records, oldest first: each round of reviewers at one commit, with their findings and answers.
export const reviewRecords = (root, cfg, story) => {
  const dir = recordsOf(root, cfg, story)
  let names = []
  try {
    // Named by the tree reviewed (D-030), or by the commit, as records written before were.
    names = fs.readdirSync(dir).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
  } catch {
    return []
  }
  return names
    .map((n) => ({ file: n, ...readJson(path.join(dir, n), {}) }))
    .sort(byTime)
}
export const findingsOf = (records) => records.flatMap((r) => (r.reviews || []).flatMap((v) => v.findings || []))
// The low findings of the closing reviewer that nothing answered: noted, asking for no answer and holding nothing (D-062).
export const notedOf = (records) => findingsOf(records.map((r) => ({ reviews: (r.reviews || []).filter((v) => v.kind === 'closing') }))).filter((f) => f.severity === 'low' && !f.answer)
// Those that wait for an answer.
export const openOf = (records) => {
  const noted = new Set(notedOf(records))
  return findingsOf(records).filter((f) => !f.answer && !noted.has(f))
}
// The general reviewers' re-rating of the size and the risk from the code, as review recorded it; null before. Of
// several, the one that rates the risk highest (the latest among equals), so a general review briefed again never
// takes away what an earlier one made due (D-007).
export const reratingOf = (records) =>
  records
    .flatMap((r) => (r.reviews || []).filter((v) => v.kind === 'general' && v.rerating))
    .sort((a, b) => LEVELS.indexOf(a.rerating.risk) - LEVELS.indexOf(b.rerating.risk) || byTime(a, b))
    .map((v) => v.rerating)
    .pop() || null
// What the tests reviewer found.
export const testsFindings = (records) => findingsOf(records.map((x) => ({ reviews: (x.reviews || []).filter((v) => v.kind === 'tests') })))

// The commits of a change made after a review record's: those after the commit it was made at, found by its head or,
// through a rebase that left the change as it was, by its patch-id; the whole change when neither finds it, so a
// rebase that altered it asks again rather than less.
// A review made at the change's last commit is found, past a rebase onto a base another lane moved, by that commit's
// own patch-id too: the range from the base then holds the other lane's commits, which no review read (AC93).
const sinceReview = (root, from, list, record) => {
  let at = list.findIndex((c) => c.sha === record.head || (c.stands_for && c.stands_for === record.head))
  // A review kept by its tree (D-030) is of the commit with that tree: its own, or the squash push made of it.
  if (at < 0 && record.tree) at = list.findLastIndex((c) => c.tree === record.tree)
  if (at < 0) at = list.findIndex((c) => sameChange(root, from, record, c.sha))
  if (at < 0 && record.head) {
    const own = commitPatch(root, record.head)
    if (own) at = list.findIndex((c) => commitPatch(root, c.sha) === own)
  }
  return at < 0 ? list : list.slice(at + 1)
}
// Whether a finding `which` takes in was fixed by a commit after `record` (a review; with none, any fixed one is): the
// commit that holds its fix now (fixNow), among the commits after the review.
export const fixedSince = (root, from, list, records, record, which) => {
  const fixes = findingsOf(records).filter((f) => which(f) && f.answer?.fixed).map((f) => fixNow(root, list, f.answer)).filter(Boolean)
  if (!fixes.length) return false
  if (!record) return true
  const after = new Set(sinceReview(root, from, list, record).map((c) => c.sha))
  return fixes.some((sha) => after.has(sha))
}
export const lastWith = (records, kind) => [...records].reverse().find((r) => (r.reviews || []).some((v) => v.kind === kind))

// The reviewers a fix calls again (P27): each one a risk row names whose latest review is followed by a commit that
// touches the row's paths (the architecture reviewer, on the declaration, its check or a decision record), with the
// paths and the head of that review. A commit `spared` takes in calls none.
export const calledAgain = (root, cfg, from, list, records, spared = () => false) => {
  const out = []
  for (const row of (cfg.risk || []).filter((r) => r.reviewer)) {
    if (out.some((a) => a.kind === row.reviewer)) continue
    const last = lastWith(records, row.reviewer)
    if (!last) continue
    const paths = [...new Set(sinceReview(root, from, list, last).filter((c) => !spared(c, row)).flatMap((c) => c.files.map((f) => f.path)))].filter((p) => matches(row.paths, p))
    if (paths.length) out.push({ kind: row.reviewer, head: last.head, paths })
  }
  return out
}

// In a change to the specs alone, the commits that call no reviewer again (AC124g): one that answers low findings and no
// other, whoever made them, and changes none of the paths the reviewer's risk row names as always read again (its
// `always`: the declaration). A commit that answers no finding is read, as a fix of a medium or higher finding is.
export const lowFixes = (root, list, records) => {
  const answers = new Map()
  for (const f of findingsOf(records)) {
    const sha = f.answer?.fixed ? fixNow(root, list, f.answer) : null
    if (sha) answers.set(sha, [...(answers.get(sha) || []), f.severity])
  }
  return (c, row) => (answers.get(c.sha) || ['none']).every((s) => s === 'low') && !c.files.some((f) => matches(row.always || [], f.path))
}

// A kind's latest review, with the record it is in; null before any.
export const latest = (records, kind) =>
  records
    .flatMap((record) => (record.reviews || []).filter((v) => v.kind === kind).map((review) => ({ record, review })))
    .sort((a, b) => byTime(a.review, b.review))
    .pop() || null
// A commit of the change as the branch holds it: itself, or the squash whose conflict a rebase had settled by hand, read
// as a commit of its own (lib.mjs unsquash).
export const heldAs = (c) => (c.hand ? c.settled : c.sha)
export const filesOf = (c) => (c.hand || c.files).map((f) => f.path)
// The commits a brief gives its reviewer, by id: kept with its review, so a later step knows what no reviewer read.
export const commitIds = (list) => list.flatMap((c) => [c.sha, ...[c.stands_for, c.settled].filter(Boolean)])
// The commits of the change a review did not read: those neither in the commits it was given nor, after a rebase, one of
// them with its patch, each it was given and the branch no longer holds standing for one commit that does: a patch it read
// that comes back after its revert is a commit it did not read. A review of the same tree read all up to it (a squash or a reword, D-030); one recorded before the
// commits were kept is placed by its head.
export const unreadOf = (root, from, list, { record, review }) => {
  if (!Array.isArray(review.commits)) return sinceReview(root, from, list, record)
  const at = record.tree ? list.findLastIndex((c) => !c.hand && c.tree === record.tree) : -1
  const ids = new Set(review.commits)
  const rest = list.slice(at + 1).filter((c) => !ids.has(c.stands_for) && !ids.has(c.settled) && (c.hand || !ids.has(c.sha)))
  if (!rest.length) return rest
  const held = new Set(commitIds(list))
  const gone = review.commits.filter((sha) => !held.has(sha)).map((sha) => commitPatch(root, sha))
  return rest.filter((c) => {
    const at = gone.indexOf(commitPatch(root, heldAs(c)) || undefined)
    if (at >= 0) gone.splice(at, 1)
    return at < 0
  })
}

// The commits a rebase made of ones a reviewer was given, the tests reviewer too, or an answer names, each by the commit it
// was: no reviewer's work again but the closing one's, which reads what the rebase made of each (D-069).
export const rebasesOf = (root, list, records) => {
  const given = [...new Set([...records.flatMap((x) => (x.reviews || []).flatMap((v) => v.commits || (v.kind === 'tests' ? [x.head] : []))), ...findingsOf(records).map((f) => f.answer?.fixed).filter(Boolean)])]
  const held = new Set(commitIds(list))
  const gone = given.filter((sha) => !held.has(sha))
  return new Map(
    list.flatMap((c) => {
      if (c.hand) return c.was ? [[c.sha, c.was]] : []
      const was = gone.filter((sha) => rebasedFrom(root, sha, c.sha)).pop()
      return was && commitPatch(root, was) !== commitPatch(root, c.sha) ? [[c.sha, was]] : []
    }),
  )
}

// The commits made after a review: those it did not read, but for what a rebase made of one it did.
const laterThan = (root, from, list, x, rebased) => unreadOf(root, from, list, x).filter((c) => !(x.review.commits || []).includes(rebased.get(c.sha)) && !(c.hand && rebased.has(c.sha)))

// The one round of a build's reviews: the commits a reviewer read once every reviewer those call had read, and the
// change's risk as they and the general reviewer's re-rating make it. A fix after it calls no reviewer the round had none
// of but on the declaration (readsOwed): the closing reviewer asks what that one would have. Until then the round is the whole change, so code written
// after a reviewer run early calls the reviewers its paths name.
export const roundOf = (root, cfg, said, from, mine, after, rebased) => {
  const reviews = after
    .flatMap((record) => (record.reviews || []).filter((v) => !['tests', 'closing'].includes(v.kind)).map((review) => ({ record, review })))
    .sort((a, b) => byTime(a.review, b.review))
  const ran = new Set()
  for (const x of reviews) {
    ran.add(x.review.kind)
    const later = new Set(laterThan(root, from, mine, x, rebased))
    const read = mine.filter((c) => !later.has(c))
    const round = read.length ? calledFor(root, cfg, said, read, after) : null
    if (round?.kinds.every((k) => ran.has(k))) return round
  }
  return calledFor(root, cfg, said, mine, after)
}
// The reviewers a round of these commits calls, and their risk.
const calledFor = (root, cfg, said, commits, after) => {
  const paths = commits.flatMap(filesOf)
  const level = riskNow(root, cfg, said, commits, reratingOf(after)).level
  return {
    commits,
    level,
    // The security reviewer starts beside the general one when the risk is high before any re-rating (as declared, or at a
    // floor the diff's paths or the spec set, which no re-rating lowers); where the general reviewer's re-rating alone
    // makes it high, the level is high only once that review is in, and security comes after it (AC124b).
    kinds: [
      'general',
      ...(touchesDocs(cfg, paths) ? ['docs'] : []),
      ...(level === 'high' ? ['security'] : []),
      // What the browser draws, or the words it is given: a reviewer looks at the screens (D-047).
      ...(drawnOf(cfg, paths).length ? ['design'] : []),
      ...calledBy(cfg, paths),
    ],
  }
}

// What a build still owes a reader once its round's findings are answered (D-062): the closing read, once, of every commit
// some reviewer of the round did not read; after it, of the commits that are neither a fix of its own low
// findings alone nor a change of documents alone, or that fix a finding of its own above low, or that a rebase changed;
// and, of the commits it is
// not given, a reviewer a risk row names for those that touch the row's paths (the declaration, its check, a decision
// record). A commit that changes what such a row says is always read again (its `always`: the declaration) is that
// reviewer's before any closing read, whatever it answers (`before`); one a rebase made of a commit it read is not.
const documentsAlone = (cfg, c) => {
  const tests = new RegExp(cfg.testPaths)
  return filesOf(c).every((p) => !tests.test(p) && (matches(cfg.docsPaths || [], p) || matches(cfg.documents || [], p)))
}
export const readsOwed = (root, cfg, from, mine, after, round, rebased) => {
  const closing = latest(after, 'closing')
  const touches = (c, paths) => filesOf(c).some((p) => matches(paths || [], p))
  // Each reviewer a row names, on the commits that change its `always`, beside those `owes` takes in that touch its paths;
  // none the round still waits for, whose first read is of the whole change.
  const calledOn = (owes) =>
    (cfg.risk || []).filter((row) => row.reviewer).flatMap((row) => {
      const last = latest(after, row.reviewer)
      if (!last && round.kinds.includes(row.reviewer)) return []
      const always = new Set((last ? laterThan(root, from, mine, last, rebased) : mine).filter((c) => touches(c, row.always)))
      const unread = new Set(last ? unreadOf(root, from, mine, last) : mine)
      const commits = mine.filter((c) => always.has(c) || (unread.has(c) && owes(c) && touches(c, row.paths)))
      return commits.length ? [{ kind: row.reviewer, commits, before: always.size > 0, paths: [...new Set(commits.flatMap(filesOf))].filter((p) => matches(row.paths, p)) }] : []
    })
  if (!closing) {
    const read = round.kinds.map((kind) => latest(after, kind)).filter(Boolean)
    const unread = new Set(read.length ? read.flatMap((x) => unreadOf(root, from, mine, x)) : mine)
    return { first: true, commits: mine.filter((c) => unread.has(c) || rebased.has(c.sha)), spared: [], called: calledOn(() => false) }
  }
  const answers = new Map()
  for (const v of after.flatMap((x) => x.reviews || [])) {
    for (const f of v.findings || []) {
      const sha = f.answer?.fixed ? fixNow(root, mine, f.answer) : null
      if (sha) answers.set(sha, [...(answers.get(sha) || []), { own: v.kind === 'closing', low: f.severity === 'low' }])
    }
  }
  const spared = (c) => {
    if (rebased.has(c.sha)) return false
    const fixes = answers.get(c.sha) || []
    if (fixes.some((f) => f.own && !f.low)) return false
    return documentsAlone(cfg, c) || (fixes.length > 0 && !c.hand && fixes.every((f) => f.own))
  }
  const since = unreadOf(root, from, mine, closing)
  const commits = since.filter((c) => !spared(c))
  const given = after.flatMap((x) => (x.reviews || []).filter((v) => v.kind === 'closing').flatMap((v) => v.read || []))
  const asked = new Set(unreadOf(root, from, mine, { record: {}, review: { commits: given } }))
  return { first: false, commits, spared: since.filter((c) => !commits.includes(c)), called: calledOn((c) => asked.has(c) && !commits.includes(c)) }
}

// The answers whose fix the branch holds no more (dropped, or amended where it stood; one a rebase changed is held):
// stale, answered again before ready (AC95), a change to the specs alone's as a story's. Null when none is.
const staleOf = (root, list, all) => {
  const stale = all.filter((f) => f.answer?.fixed && !fixNow(root, list, f.answer))
  if (!stale.length) return null
  return go(
    'fix',
    `stale ${stale.length > 1 ? 'answers' : 'answer'}: ${stale.map((f) => `${f.id}'s fix ${f.answer.fixed.slice(0, 12)}`).join(', ')}, which the branch no longer holds: answer ${stale.length > 1 ? 'each' : 'it'} again with the commit that fixes it now, or in writing`,
    `${ENTRY} review answer ${stale[0].id} --fixed <commit>`,
  )
}

// Whether the change touches the docs, so the docs part of the review is due.
// The specs are skipped.
export const touchesDocs = (cfg, paths) =>
  paths.some((p) => matches(cfg.docsPaths || [], p) && !matches(cfg.docsSkip || [], p))

// A step that starts reviewers names their kinds too (`kinds`, in the order they are started), each a brief the next step
// writes beforehand: the gate writes them all.
const go = (step, why, run = null, kinds = null) => {
  const out = { step, why, run: run || (step === 'stop' ? null : `${ENTRY} ${step === 'review-tests' ? 'review run' : step}`) }
  const named = kinds || (step === 'review-tests' ? ['tests'] : null)
  return named?.length ? { ...out, kinds: named } : out
}
// From a passed gate on, one command does what is owed until something comes back to the build (send.mjs, D-069): each
// step it takes is still named, so a build sees where its change is.
const SEND = `${ENTRY} send`
// The reviewers owed, each kind passed by the site that calls it.
const reviewGo = (why, kinds) => go('review', why, SEND, kinds)

// Whether HEAD is what the story's pull request was made from, as its push recorded it; null otherwise.
export const sentAt = (dir, tip) => {
  const pushed = readJson(path.join(dir, 'push.json'))
  return pushed?.pr && !pushed.pending && pushed.head === tip ? pushed : null
}
// CI's record of the very head the pull request holds; null before it is looked at.
export const ciAt = (dir, pushed) => {
  const ci = readJson(path.join(dir, 'ci.json'))
  return ci && ci.head === pushed.head && ci.checked === pushed.pr_head ? ci : null
}
// The jobs that failed in a CI record's runs, a run still going among them; none of a run that ended badly only for jobs that never ran.
export const failedJobs = (ci) => (ci?.runs || []).flatMap((r) => (r.starved ? [] : (r.jobs || []).filter((j) => j.failed)))
// A failed job as a line says it: its name, and its failed tests.
export const jobText = (j) => `${j.name} failed${j.failed?.length ? `: ${j.failed.join(', ')}` : ''}`
// What of a done check's `--nix` CI does not run (the launcher's macPaths command), and its record at a head, kept by the
// head's tree: null when the story asks none.
export const macPathsDue = (cfg, said) => (said?.done_commands || []).includes(`${cfg.launcher} ${[...cfg.commands.check, ...cfg.commands.nix].join(' ')}`)
export const MAC_PATHS = 'mac-paths'
const macPathsAt = (root, dir, sha) => recordAt(dir, MAC_PATHS, root, sha)
// What came back of the head that was sent, beside its reviewers' findings: a CI run that failed, and what of `--nix` runs
// here; the jobs that failed so far in a run that has not answered; and which of the two has not answered.
export const answersAt = (root, cfg, dir, story, tip, said) => {
  const pushed = sentAt(dir, tip)
  if (!pushed) return { failed: [], sofar: [], open: [] }
  const ci = cfg.ci ? ciAt(dir, pushed) : null
  const mac = macPathsDue(cfg, said) ? macPathsAt(root, dir, pushed.pr_head) : null
  const repeats = repeatsAt(root, cfg, dir, story, tip)
  const where = String(pushed.pr_head).slice(0, 12)
  return {
    failed: [
      ...(ci?.ok === false ? [`CI failed at ${where}: ${(ci.why || []).join('; ')}`] : []),
      ...(mac && !mac.ok ? [`${cfg.launcher} ${cfg.commands.macPaths.join(' ')} failed at ${where}: ${mac.tail.at(-1) || `exit ${mac.exit}`}`] : []),
      ...repeats.failed,
    ],
    sofar: ci?.ok === null ? failedJobs(ci).map((j) => `CI at ${where}: ${jobText(j)}`) : [],
    open: [...(cfg.ci && (!ci || (ci.ok === null && !ci.update)) ? ['CI'] : []), ...(macPathsDue(cfg, said) && !mac ? [MAC_PATHS] : []), ...(repeats.owed.length ? [REPEAT] : [])],
  }
}
// The step that mends what came back, one list: the open findings and what failed; null with nothing. The round is over
// once its reviewers have answered with a finding open, whatever CI still runs (D-069); with none open, send goes on until CI
// has answered.
const mend = (root, cfg, story, dir, tip, said, open) => {
  const { failed, sofar, open: going } = answersAt(root, cfg, dir, story, tip, said)
  if (!open.length && !failed.length) return null
  const why = [
    ...(open.length ? [`findings open: ${open.map((f) => f.id).join(', ')}: fix each in a commit or answer it in writing`] : []),
    ...[...failed, ...(open.length ? sofar : [])].map((f) => `${f}: fix it in a commit of its own${isSpec(story) ? '' : ` with the Story: ${story} trailer`}`),
  ].join('; ')
  if (going.length && !open.length) return go('ci', `${going.join(' and ')} ${going.length > 1 ? 'have' : 'has'} not answered yet; so far, ${why}`, SEND)
  return go('fix', `${why}; then gate, and send`, open.length ? `${ENTRY} review answer <id>` : 'git commit')
}
// A change not sent yet whose base moved is brought onto it before anyone reads it, so nobody reads it twice;
// one the base already holds by its patches, pushed by hand, has nothing to send.
export const behind = (root, cfg, dir, tip) =>
  sentAt(dir, tip) || run(['git', 'merge-base', '--is-ancestor', cfg.base, tip], { cwd: root }).status === 0 || !/^\+/m.test(run(['git', 'cherry', cfg.base, tip], { cwd: root }).stdout)
    ? null
    : go('rebase', `${cfg.base} has moved past where HEAD left it: rebase onto it, then gate, and send`, `git rebase ${cfg.base}`)

// The gate, once the base was asked where it is: one that moved is named before a check runs on a tree that cannot be sent.
const gateGo = (root, cfg, dir, tip, why) => {
  fetchBase(root, cfg)
  return behind(root, cfg, dir, tip) || go('gate', why)
}

// Why a reviewer is called again: the paths a fix after its review touched.
const againWhy = (a) =>
  `a fix since the ${a.kind} review at ${a.head.slice(0, 12)} changes ${a.paths.join(', ')}: the ${a.kind} reviewer reads the fixes since`

// Whether CI's record leaves the verdict open: a run still going, or one rerun for a job that never ran; why, or null.
const ciOpen = (ci) => (ci.ok === null || (ci.running && ci.ok !== false) ? ci.open || 'still running' : null)

// A red CI run of a head the base holds (pushed there by hand): its fix is one of landed code, a commit of its own carrying
// the story's trailer and Fixes-story:, as the tally counts one, then built as the story is (AC93). A change to the specs
// alone stops for the owner. A pull request's red run is ordinary news, mended with the findings (D-069).
const redCi = (story, where, ci) => {
  const failed = `CI failed at ${where}: ${(ci.why || []).join('; ')}`
  if (isSpec(story)) return go('stop', `${failed}: fix it in a commit of its own before the next story`)
  return go(
    'fix',
    `${failed}: fix it in a commit of its own carrying Story: ${story} and Fixes-story: ${story} (git commit -m … -m "Story: ${story}" --trailer "Fixes-story: ${story}"); then gate, and send`,
    'git commit',
  )
}

// Where the fix of a red head begins: the red head itself when the base HEAD left (its merge-base with the base) is
// under it, as a pull request's red head always is (D-026); else that base, which holds the red head (pushed to the base
// before D-026, or by hand) and, after a rebase onto a base another lane moved, that lane's commits too, so the fix's
// range and its size are its own commits alone (AC93).
export const fixBase = (root, cfg, redAt = null) => {
  const left = git(['merge-base', 'HEAD', cfg.base], { cwd: root, allow: true })
  if (redAt && left && run(['git', 'merge-base', '--is-ancestor', left, redAt], { cwd: root }).status === 0) return redAt
  return left
}

// The last steps, a story's and a spec change's alike (D-026, D-069): the push (the story squashed into one commit on the
// base's tip, its pull request opened as a draft), CI's checks on the pull request's head, what of `--nix` runs here, the
// merge (land), the report. Whether the checks passed is asked of GitHub's runs, never of anyone's word. A pull request
// GitHub rebased (its branch behind the base) has a new head, whose checks are followed before it merges. A change pushed
// to the base by hand, as it is or as the same patches, has landed all the same: its CI and its report are still asked
// for (P11).
const outgoing = (root, cfg, dir, story, tip) => {
  const report = readJson(path.join(dir, 'report.json'))
  if (report && report.status === 'landed' && report.head === tip) return go('done', `${story} landed`, `${ENTRY} health`)
  const pushed = readJson(path.join(dir, 'push.json'))
  const sent = sentAt(dir, tip)
  if (sent) {
    const ci = ciAt(dir, sent)
    const pr = `pull request #${sent.pr.number}`
    const where = String(sent.pr_head).slice(0, 12)
    if (cfg.ci && !ci) return go('ci', `sent as ${pr} (${sent.pr.url}), its head ${where}: its checks are followed`, SEND)
    if (cfg.ci && ci.update && ci.ok === null) return go('land', `CI on ${pr} at ${where}: ${ci.open}`, SEND)
    if (cfg.ci && ciOpen(ci)) return go('ci', `CI on ${pr} at ${where}: ${ciOpen(ci)}`, SEND)
    const { open } = answersAt(root, cfg, dir, story, tip, readJson(path.join(dir, 'brief.json')))
    if (open.length) return go('nix', `the checks of ${pr} passed at ${where}: ${open.join(' and ')} has not answered yet`, SEND)
    return go('land', `the checks of ${pr} passed at ${where}: merge it`, SEND)
  }
  let at = null
  if (pushed?.head === tip && !pushed.pending) at = landed(root, cfg, tip) ? tip : null
  else {
    fetchBase(root, cfg)
    at = landedAs(root, cfg, tip)
  }
  if (!at) {
    // The push refuses a HEAD the base has moved past, and what it asks is a rebase, whose tree no gate has seen.
    if (run(['git', 'merge-base', '--is-ancestor', cfg.base, tip], { cwd: root }).status !== 0) {
      return behind(root, cfg, dir, tip)
    }
    return go('push', 'the change is gated and nothing is owed a reader: send it', SEND)
  }
  const ci = readJson(path.join(dir, 'ci.json'))
  const where = at.slice(0, 12)
  if (cfg.ci && (!ci || ci.head !== at)) return go('ci', 'pushed: follow its CI runs', `${ENTRY} ci`)
  if (cfg.ci && ciOpen(ci)) return go('ci', `CI at ${where}: ${ciOpen(ci)}`, `${ENTRY} ci`)
  if (cfg.ci && !ci.ok) return redCi(story, where, ci)
  return go('report', `${story} landed: write the run's report`, `${ENTRY} report --status landed`)
}

// A change none of whose commits are left since the base: landed, by the loop's push or by hand (lib.mjs landing), or
// null. Its CI and its report are still asked for, at the head that landed, and a red run still stops the next story;
// then the next one is the epic reader's.
// `known`, given, is where it landed already found (a merge outside the loop), not looked up again.
const landedState = (root, cfg, dir, story, known = null) => {
  const pushed = known || landing(root, cfg, story)
  if (!pushed) return null
  // The commit the base holds: the pull request's head as it merged, which GitHub may have rebased since the push.
  const at = ((pushed.merge && pushed.squash) || pushed.head).slice(0, 12)
  // Merged through its pull request: said so, the merge named.
  const how = pushed.merge ? ` (pull request #${pushed.pr?.number}, merged ${pushed.by === 'outside the loop' ? 'outside the loop ' : ''}as ${pushed.merge.slice(0, 12)})` : ''
  const ci = readJson(path.join(dir, 'ci.json'))
  // Merged outside the loop: its CI asked of the head the base holds, GitHub's rebase of the pushed one when it was.
  const merged = pushed.by === 'outside the loop' && ci?.checked && ci.checked !== pushed.squash
  if (cfg.ci && (!ci || ci.head !== pushed.head || merged)) {
    return go('ci', `${story} landed at ${at}${how}, its CI not yet seen to its end: run ci (it follows the pushed head)`, `${ENTRY} ci`)
  }
  if (cfg.ci && ciOpen(ci)) return go('ci', `${story} landed at ${at}${how}; CI: ${ciOpen(ci)}`, `${ENTRY} ci`)
  if (cfg.ci && !ci.ok) {
    // A fix pushed by hand with no gate: the base holds commits of the story past the red head that no gate saw, and
    // the loop follows only what it gated; it is built again on the red head, gated and reviewed, and found in the base
    // by its patches.
    const later = storyCommits(root, story, `${pushed.head}..${cfg.base}`)
    if (later.length) {
      const oldest = later[later.length - 1].slice(0, 12)
      return go(
        'fix',
        `CI failed at ${at}, and ${cfg.base} holds ${later.length > 1 ? `${later.length} commits` : 'a commit'} of ${story} past it no gate saw (${later.map((c) => c.slice(0, 12)).join(', ')}), pushed by hand: build ${later.length > 1 ? 'them' : 'it'} again on the red head (git reset --hard ${at} && git cherry-pick ${later.length > 1 ? `${oldest}^..${later[0].slice(0, 12)}` : oldest}), then gate, the closing reviewer, and next; the landing finds ${later.length > 1 ? 'them' : 'it'} in the base by ${later.length > 1 ? 'their' : 'its'} patches`,
        `git reset --hard ${at}`,
      )
    }
    return redCi(story, at, ci)
  }
  const report = readJson(path.join(dir, 'report.json'))
  if (!report || report.status !== 'landed') return go('report', `${story} landed at ${at}${how}: write the run's report`, `${ENTRY} report --status landed`)
  return go('done', `${story} landed at ${at}${how}: the next is one a person said to build`, `${path.join(path.dirname(cfg.home), 'drive/next')}`)
}

// Every story of the epics as a commit holds them, by its id, as the epic reader gives them (`scripts/dev epic stories`):
// its file, the lines of its section and what it says, its section's words and the epic's criteria that name it. Read
// once a commit.
const storiesAt = (root, cfg) => {
  const known = new Map()
  return (at) => {
    const rev = git(['rev-parse', at], { cwd: root })
    if (!known.has(rev)) known.set(rev, heldStories(root, cfg, rev))
    return known.get(rev)
  }
}
const heldStories = (root, cfg, rev) => {
  return new Map(
    epicsAt(root, cfg, rev).flatMap((e) => {
      const lines = blobAt(root, rev, e.path)?.toString('utf8').split('\n') || []
      return e.stories.map((s) => {
        const criteria = criteriaOf(cfg, e, s)
        return [s.id, { path: e.path, ...s.section, labels: criteria.map((c) => c.label), text: JSON.stringify([lines.slice(s.section.start - 1, s.section.end), criteria]) }]
      })
    }),
  )
}
// The stories a finding is about: those its title or its place names, and the one whose section holds the line it names,
// in the epic as its reviewer read it, or, of a criterion above the stories, those the criterion names.
const aboutOf = (root, stories, at, f) => {
  const [, file, line] = /^\`?([^\s:`]+\.md):(\d+)/.exec(f.where || '') || []
  const named = `${f.title} ${f.where}`.match(/\bST\d+[a-z]?\b/g) || []
  if (!file) return named
  const all = [...stories(at)].filter(([, x]) => x.path === file)
  const held = all.filter(([, x]) => x.start <= Number(line) && Number(line) <= x.end)
  const words = held.length ? '' : blobAt(root, at, file)?.toString('utf8').split('\n')[Number(line) - 1] || ''
  const above = all.filter(([, x]) => x.labels.some((l) => words.includes(`**${l}**`)))
  return [...named, ...[...held, ...above].map(([id]) => id)]
}
// The commits of a change to the specs made since the spec reviewer's last brief that go past what its findings asked:
// one that answers no finding, that adds or removes a story, or that changes the text of a story none of the findings it
// answers is about; each with why and the stories it touches.
export const pastFindings = (root, cfg, from, list, records) => {
  const last = latest(records, 'spec')
  if (!last) return []
  const at = storiesAt(root, cfg)
  const rebased = rebasesOf(root, list, records)
  const answered = records.flatMap((record) => findingsOf([record]).filter((f) => f.answer?.fixed).map((f) => ({ f, at: record.head, sha: fixNow(root, list, f.answer) })))
  return unreadOf(root, from, list, last).flatMap((c) => {
    const sha = heldAs(c)
    const [was, is] = [at(`${sha}^`), at(sha)]
    const moved = [...new Set([...was.keys(), ...is.keys()])].filter((id) => was.get(id)?.text !== is.get(id)?.text)
    const stories = moved.map((id) => ({ id, state: !was.has(id) ? 'added' : !is.has(id) ? 'removed' : 'changed' }))
    const fixes = c.hand ? [] : answered.filter((x) => x.sha === c.sha)
    const about = new Set(fixes.flatMap((x) => aboutOf(root, at, x.at, x.f)))
    const whole = stories.filter((x) => x.state !== 'changed')
    const other = stories.filter((x) => x.state === 'changed' && !about.has(x.id))
    const why = rebased.has(c.sha)
      ? 'was changed by a rebase'
      : !fixes.length
      ? 'answers no finding'
      : whole.length
        ? `${whole.map((x) => `${x.state === 'added' ? 'adds' : 'removes'} ${x.id}`).join(' and ')}`
        : other.length
          ? `changes ${other.map((x) => x.id).join(' and ')}, which no finding it answers is about`
          : null
    return why ? [{ sha, commit: c, why, stories }] : []
  })
}

// A change to the specs alone: the gate, one spec reviewer (and the architecture reviewer when it touches the
// declaration), every finding answered, then out as a build goes.
const specState = (root, cfg, story) => {
  const spec = specChange(root, cfg)
  if (!spec || spec.id !== story) return landedState(root, cfg, recordsOf(root, cfg, story), story) || go('stop', `the branch is no longer the change to the specs ${story}`)
  if (spec.others.length) return go('stop', `${story} touches more than the specs: ${spec.others.join(', ')}`)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  const gated = recordAt(dir, 'gate', root, tip)
  if (!gated) return gateGo(root, cfg, dir, tip, `no gate record for HEAD ${tip.slice(0, 12)}`)
  if (!gated.ok) return go('fix', `the gate failed at HEAD: ${(gated.why || []).join('; ')}`, 'git commit')
  const records = reviewRecords(root, cfg, story)
  const all = findingsOf(records)
  const stopped = all.filter((f) => f.answer?.stopped).map((f) => f.id)
  if (stopped.length) return go('stop', `a rejected critical or high finding (${stopped.join(', ')}) waits for the owner`)
  const done = new Set(records.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  const missing = ['spec', ...calledBy(cfg, spec.paths)].filter((k) => !done.has(k))
  if (missing.length) return behind(root, cfg, dir, tip) || reviewGo(`no review yet by ${missing.join(', ')}`, missing)
  const from = base(root, cfg)
  const back = mend(root, cfg, story, dir, tip, null, openOf(records))
  if (back) return back
  const stale = staleOf(root, spec.commits, all)
  if (stale) return stale
  // Once the round of fixes is answered, a reviewer the paths call reads it again, one re-read per round; none for a
  // round that answers low findings alone.
  const again = calledAgain(root, cfg, from, spec.commits, records, lowFixes(root, spec.commits, records))
  // A critical or high finding fixed, in any record: a spec reviewer reads the change again, an architecture review
  // made since standing in for nothing.
  // The re-read is owed once: a spec review made after the last commit that fixed a critical or high finding settles
  // it, and later rounds of lower fixes call no other. Due with a reviewer called again, both start in one run.
  const reread = fixedSince(root, from, spec.commits, records, lastWith(records, 'spec'), (f) => SEVERE.has(f.severity))
  const past = reread ? [] : pastFindings(root, cfg, from, spec.commits, records)
  if (again.length || reread || past.length) {
    const why = [
      ...again.map(againWhy),
      ...(reread ? ['a critical or high finding was fixed: a spec reviewer reads the change again'] : []),
      ...past.map((x) => `${x.sha.slice(0, 12)} ${x.why}: the spec reviewer reads it`),
    ]
    return behind(root, cfg, dir, tip) || reviewGo(why.join('; '), [...again.map((a) => a.kind), ...(reread || past.length ? ['spec'] : [])])
  }
  // What the low findings' fixes changed of the paths a reviewer is called by, which it did not read: said, never hidden.
  const unread = calledAgain(root, cfg, from, spec.commits, records)
  const spared = unread.map((a) => `the ${a.kind} reviewer was not called again by the fixes of low findings since ${a.head.slice(0, 12)}, which change ${a.paths.join(', ')}`).join('; ')
  const out = outgoing(root, cfg, dir, story, tip)
  return spared && ['push', 'ci', 'land'].includes(out.step) ? { ...out, why: `${out.why}; ${spared}`, spared } : out
}

// The one next step, from the branch's state and the scripts' records, never from anyone's word.
export const state = (root, cfg, story) => {
  if (isSpec(story)) return specState(root, cfg, story)
  const dir = recordsOf(root, cfg, story)
  const said = readJson(path.join(dir, 'brief.json'))
  if (!said) return go('brief', `no brief of ${story} yet`, `${ENTRY} brief <epic> ${story}`)
  // Its pull request merged outside the loop (on GitHub, by hand) has landed, whatever the branch holds now: its CI and
  // its report are what is left.
  const pushed = readJson(path.join(dir, 'push.json'))
  const outside = pushed?.pr && !fs.existsSync(path.join(dir, 'land.json')) ? mergedOutside(root, cfg, pushed) : null
  if (outside) return landedState(root, cfg, dir, story, outside)
  const from = base(root, cfg)
  const mine = changeOf(root, cfg, from, story)
  const tip = head(root)
  // A refactor (its Refactor field) changes no behaviour: its tests commit, when it has one, holds tests that pass on the
  // code as it is, and it has no red unless one fails (index.md, Refactor).
  const refactor = said.story?.refactor || null
  if (!mine.length) {
    // Its push is in the base and the base has moved past it, or it was pushed by hand: the story landed.
    return (
      landedState(root, cfg, dir, story) ||
      go(
        'tests',
        refactor
          ? `no commit of ${story} yet: a refactor: commit the tests that pin what it keeps alone, with the Story: trailer, or, with none to add, its code`
          : `no commit of ${story} yet: commit its tests alone, with the Story: trailer`,
        'git commit',
      )
    )
  }
  // A red proof and a review stand for the change they were made of, through a rebase that leaves it as it was (P11).
  const same = (r, sha) => sameChange(root, from, r, sha)
  const testsCommit = testsCommitOf(cfg, mine, dir, same)
  const testPaths = new RegExp(cfg.testPaths)
  // A refactor with no tests commit opens with its code.
  const untested = Boolean(refactor) && !testsCommit.tests
  const strays = untested ? [] : strayPaths(cfg, testsCommit)
  if (strays.length) return go('stop', `the first commit of ${story}, ${testsCommit.sha.slice(0, 12)}, holds more than tests: ${strays.join(', ')}`)
  // A story that reshapes the tests alone has no red: it goes on to its gate; so does a refactor with no tests commit, or
  // whose tests red found passing on the code as it is.
  const only = testsOnly(cfg, mine, said.epic_path)
  const noRed = untested || (Boolean(refactor) && Boolean(testsCommit.red?.refactor))
  const red = only || untested ? null : testsCommit.red
  // Only before red has run: a tests commit red found passing is fixed by another tests commit, never by this way.
  const tail =
    !red && mine.length === testsCommit.count
      ? ' (only a story that changes no behaviour and reshapes the tests alone has none: mark it done in its epic, commit, then gate)'
      : ''
  if (!only && !noRed && (!red || !red.ok)) return go('red', `${red ? `the tests commit is not red: ${red.why}` : 'the tests commit is not proven red yet'}${tail}`)
  const records = reviewRecords(root, cfg, story)
  const unproven = only || noRed ? null : unprovenOf(mine, testsCommit)
  const kinds = (rs) => new Set(rs.flatMap((r) => (r.reviews || []).map((v) => v.kind)))
  // The commits the story opens with that hold tests alone: a review made at one of them is of the tests, before the
  // code.
  const leading = untested ? [] : mine.slice(0, testsCommit.count)
  const ofTests = (r) => leading.some((c) => same(r, c.sha))
  // Every story with a red has its tests read, whatever its risk (D-028), while its code is written (D-069): what the
  // reviewer finds is answered before the change is gated and sent.
  const tested = records.filter((r) => ofTests(r) && (r.reviews || []).some((v) => v.kind === 'tests'))
  const proves = !only && !noRed
  const begun = mine.length > testsCommit.count
  const reading = proves && !tested.length && reviewing(dir).includes('tests')
  if (proves && !tested.length && !reading) return go('review-tests', 'the tests are red: a reviewer reads them while the code is written: start it in the background, and build')
  const ofTest = testsFindings(tested)
  if (proves) {
    const stopped = ofTest.filter((f) => f.answer?.stopped).map((f) => f.id)
    if (stopped.length) return go('stop', `a rejected critical or high finding of the tests review (${stopped.join(', ')}) waits for the owner`)
    const open = ofTest.filter((f) => !f.answer).map((f) => f.id)
    if (open.length) {
      return go(
        'fix',
        `the tests review's findings open: ${open.join(', ')}: answer each before the change is gated and sent: fix it in a tests-only commit with the Story: trailer and answer it --fixed (red proves again a test changed before the code, or for a critical or high finding), or answer it in writing`,
        `${ENTRY} review answer ${open[0]} --fixed <commit> | --reject "<why>"`,
      )
    }
  }
  // Code committed over it takes nothing away: a test corrected before the first code commit is still owed its red.
  if (unproven) return go('red', unprovenWhy(unproven, testsCommit))
  const corrected = proves ? unprovenFixes(root, cfg, dir, mine, testsCommit, ofTest) : []
  if (corrected.length) return go('red', correctedWhy(corrected))
  if (!untested && !begun) {
    return go('build', noRed ? 'a refactor with no red: its tests pass on the code as it is: build the swap, keeping them, and commit it with the Story: trailer' : `the tests are red${reading ? ', and a reviewer reads them' : ''}: build the code, and commit it with the Story: trailer`, 'git commit')
  }
  // After a red CI run on a head of the story the base holds, the commits since it fix landed code, each carrying
  // Fixes-story: beside its Story: trailer (AC93); one without it is named before it is gated.
  const redAt = redHeadIn(dir, mine, tip, root)
  const onBase = redAt && run(['git', 'merge-base', '--is-ancestor', redAt, cfg.base], { cwd: root }).status === 0
  const unmarked = onBase ? sinceReview(root, from, mine, { head: redAt, tree: treeOf(root, redAt) }).filter((c) => !c.fixes.includes(story)) : []
  if (unmarked.length) {
    return go(
      'fix',
      `${unmarked.map((c) => c.sha.slice(0, 12)).join(', ')} ${unmarked.length > 1 ? 'fix' : 'fixes'} the red CI run at ${redAt.slice(0, 12)} with no Fixes-story: ${story} trailer: amend ${unmarked.length > 1 ? 'each' : 'it'} to carry it beside its Story: ${story}`,
      'git commit --amend',
    )
  }
  const gated = recordAt(dir, 'gate', root, tip)
  if (!gated) return gateGo(root, cfg, dir, tip, `no gate record for HEAD ${tip.slice(0, 12)}`)
  if (!gated.ok && gated.owed_red?.length && gated.why.every((w) => gated.owed_red.includes(w))) return gateGo(root, cfg, dir, tip, 'red has proved since what the gate at HEAD found unproven')
  if (!gated.ok) return go('build', `the gate failed at HEAD: ${(gated.why || []).join('; ')}`, 'git commit')
  if (reading) return go('review-tests', 'the tests reviewer still reads the tests: what it finds is answered before the change is sent', SEND, [])
  // The reviews after the tests commits; a refactor with no tests commit opens with its code, whose reviews are all after.
  const after = untested ? records : records.filter((r) => !ofTests(r))
  // Every finding waits for its answer, the tests reviewer's too, but the closing reviewer's low ones.
  const all = findingsOf(records)
  if (all.some((f) => f.answer?.stopped)) {
    const ids = all.filter((f) => f.answer?.stopped).map((f) => f.id)
    return go('stop', `a ${ids.length > 1 ? 'rejected critical or high findings' : 'rejected critical or high finding'} (${ids.join(', ')}) waits for the owner`)
  }
  const rebased = rebasesOf(root, mine, records)
  const round = roundOf(root, cfg, said, from, mine, after, rebased)
  const missing = round.kinds.filter((k) => !kinds(after).has(k))
  if (missing.length) return behind(root, cfg, dir, tip) || reviewGo(`no review yet by ${missing.join(', ')}`, missing)
  const back = mend(root, cfg, story, dir, tip, said, openOf(records))
  if (back) return back
  // An answer names its fix by commit; one the branch no longer holds is stale, and is answered again before the change
  // is sent (AC95).
  const stale = staleOf(root, mine, all)
  if (stale) return stale
  const owed = readsOwed(root, cfg, from, mine, after, round, rebased)
  if (owed.first || owed.commits.length || owed.called.length) {
    const before = owed.called.filter((a) => a.before)
    const closes = !before.length && (owed.first || owed.commits.length > 0)
    const short = (cs) => cs.map((c) => heldAs(c).slice(0, 12)).join(', ')
    const why = [
      ...owed.called.map((a) => `${short(a.commits)}${owed.first ? '' : ', after the closing read,'} ${a.commits.length > 1 ? 'change' : 'changes'} ${a.paths.join(', ')}: the ${a.kind} reviewer reads ${a.commits.length > 1 ? 'them' : 'it'}${a.before ? ' before the closing read' : ''}`),
      ...(closes && owed.first ? [`the round's findings are answered: one closing reviewer reads ${owed.commits.length ? `the commits since it (${short(owed.commits)}) and ` : ''}the builder's trail`] : []),
      ...(closes && !owed.first ? [`${short(owed.commits)} came after the closing read${redAt ? `, CI having failed at ${redAt.slice(0, 12)}` : ''}: the closing reviewer reads ${owed.commits.length > 1 ? 'them' : 'it'}`] : []),
    ]
    return behind(root, cfg, dir, tip) || reviewGo(why.join('; '), [...owed.called.map((a) => a.kind), ...(closes ? ['closing'] : [])])
  }
  return outgoing(root, cfg, dir, story, tip)
}

// The builder's requests in this session since the story was first briefed, by model and effort, beside the brief's,
// when they ran off it: nothing in the loop sets a session's effort, so `next` says so while the build goes on
// (EP16's AC33). Null with no session, no transcript, or a builder that ran as briefed.
const offBrief = (root, cfg, story, session) => {
  const said = readJson(path.join(recordsOf(root, cfg, story), 'brief.json'))
  const briefed = said?.models?.builder
  if (!briefed || !session) return null
  const briefs = readLines(path.join(recordsOf(root, cfg, story), 'events.jsonl')).filter((e) => e.step === 'brief' && e.exit === 0)
  const since = Date.parse(briefs[0]?.at || said.at)
  const split = splitOf(requestsOf(path.join(projectDir(root, session), `${session}.jsonl`), since))
  return split.length ? offText(briefed, split) : null
}

// The jobs of the older head's run that send named instead of pushing HEAD (D-069): mended before HEAD is sent, though send,
// run again, pushes it as it is.
export const TAKEN_UP = 'taken-up.json'
const takenUp = (root, cfg, story, s) => {
  const dir = recordsOf(root, cfg, story)
  const { head: at, jobs } = readJson(path.join(dir, TAKEN_UP), {})
  if (!['review', 'push'].includes(s.step) || at !== head(root) || sentAt(dir, at)) return s
  const mended = go('fix', `${jobs.join('; ')}: fix each in a commit of its own${isSpec(story) ? '' : ` with the Story: ${story} trailer`}, then gate, and send; or send again, which pushes HEAD as it is`, 'git commit')
  return { ...mended, taken_up: true }
}

// What `next` prints, and what each step ends with: the story, the step, why and the command, with the fixes the branch
// holds and the note on a build off its brief.
export const nextOf = (root, cfg, story, session = process.env.CLAUDE_CODE_SESSION_ID) => {
  const s = takenUp(root, cfg, story, state(root, cfg, story))
  const off = isSpec(story) ? null : offBrief(root, cfg, story, session)
  const fixes = fixesNow(root, cfg, story)
  const said = fixes.map((f) => `${f.id} in ${f.commit ? f.commit.slice(0, 12) : 'none the branch holds'}${f.commit !== f.was ? ` (was ${f.was.slice(0, 12)})` : ''}`)
  return {
    data: { story, ...s, ...(off ? { off_brief: off } : {}), ...(fixes.length ? { fixes } : {}) },
    text: `${story}: ${s.step}: ${s.why}${s.run ? `\nrun: ${s.run}` : ''}${said.length ? `\nfixes: ${said.join(', ')}` : ''}${off ? `\nnote: ${off}; the brief only says the effort, the session sets it` : ''}`,
  }
}

export const next = async (args) => {
  const root = top()
  const cfg = config()
  const { positional, opts } = options(args)
  const story = currentStory(root, cfg, opts.story || positional[0])
  return nextOf(root, cfg, story, opts.session || process.env.CLAUDE_CODE_SESSION_ID)
}

// Each finding answered by a fix, by the commit that holds it now on the branch (by patch identity, through a
// rebase), beside the one its answer named; null where the branch holds it neither way (AC95). Empty once the change
// has left the branch.
const fixesNow = (root, cfg, story) => {
  const records = reviewRecords(root, cfg, story)
  const fixed = findingsOf(records).filter((f) => f.answer?.fixed)
  if (!fixed.length) return []
  const list = isSpec(story) ? specChange(root, cfg)?.commits || [] : changeOf(root, cfg, base(root, cfg), story)
  if (!list.length) return []
  return fixed.map((f) => ({ id: f.id, commit: fixNow(root, list, f.answer), was: f.answer.fixed }))
}

// What is owed before a change may land, its checks aside: its gate passed at HEAD, every read owed was made, every finding
// is answered and none waits for the owner, as the state reads its records, never as anyone says; and
// origin/main's loop judged it, not the branch's own. `land` asks it, and `ready` says it.
export const owing = (root, cfg, dir, tip, s) => {
  const gated = recordAt(dir, 'gate', root, tip)
  const why = []
  if (!gated) why.push(`no gate record for HEAD ${tip.slice(0, 12)}: run gate`)
  else if (!gated.ok) why.push(`the gate failed at HEAD: ${gated.why.join('; ')}`)
  if (!['push', 'ci', 'nix', 'land', 'report', 'done'].includes(s.step)) why.push(`the next step is ${s.step}: ${s.why}`)
  // The branch's own loop (PINAX_LOOP=branch) is for the change that first brings a loop to main alone, or one whose loop
  // is the base's to the byte, which judges as the base's copy would (the loop's own tests run so, ST105).
  const mainHasLoop = Boolean(git(['ls-tree', '--name-only', cfg.base, '--', `${cfg.home}/loop.mjs`], { cwd: root, allow: true }))
  const byBranch = [gated?.loop?.source, loopInfo().source].includes('branch')
  // The loop HEAD holds, which the gate at HEAD ran, against the base's; and the working tree's the same, or the loop
  // that lands it is not the one gated.
  const sameLoop = () =>
    run(['git', 'diff', '--quiet', cfg.base, tip, '--', cfg.home], { cwd: root }).status === 0 &&
    !(git(['status', '--porcelain', '--untracked-files=all', '--', cfg.home], { cwd: root, allow: true }) || '').trim()
  if (mainHasLoop && byBranch && !sameLoop()) why.push(`the branch's own loop ran this: ${cfg.base} has a loop, so run without PINAX_LOOP=branch`)
  return why
}
