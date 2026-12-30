// review.mjs: a reviewer's run, its findings and their answers. The brief is the script's, the findings the
// reviewer's own (the answer of the run the loop started, never retold by the builder), and each answer
// is the builder's: a commit that fixes the finding, or a reason in writing. A rejected critical or high finding
// stops the build for the owner.
import fs from 'node:fs'
import path from 'node:path'
import { reviewBrief } from './review-brief.mjs'
import { findingsOf, openOf, reratingOf, reviewRecords, state } from './review-state.mjs'
import {
  LEVELS,
  OWN_FIELDS,
  READER_RUNS,
  SEVERE,
  SEVERITIES,
  SIZES,
  base,
  commitPatch,
  commits,
  config,
  currentStory,
  git,
  head,
  now,
  offOf,
  options,
  ownText,
  patchOf,
  readBrief,
  readJson,
  readerEffort,
  readerRuns,
  reviewingFile,
  alive,
  findingsSchema,
  requestsOf,
  changeOf,
  recordFile,
  recordsOf,
  refuse,
  Stop,
  riskNow,
  splitOf,
  splitText,
  top,
  treeOf,
  writeJson,
} from './lib.mjs'

// The general reviewer's re-rating as it gave it (D-007): one of the sizes or past the largest, a risk level, each with
// its reason, flat beside its findings, as its brief asks (P29); null when any of it is missing.
const reratingIn = (given) => {
  const text = (x) => (typeof x === 'string' && x.trim() ? x.replace(/\s+/g, ' ').trim() : null)
  const size = text(given.size)
  const risk = text(given.risk)?.toLowerCase()
  const out = { size, size_reason: text(given.size_reason), risk, risk_reason: text(given.risk_reason) }
  const sized = size && (SIZES.includes(size) || size === `past ${SIZES[SIZES.length - 1]}`)
  return sized && LEVELS.includes(risk) && out.size_reason && out.risk_reason ? out : null
}

// What the general reviewer says the change adds of our own for a job a tool does, as it gave it: an empty list its word
// that there is none; null when it says neither, or leaves out what a thing is, its tool or the reason.
const ownIn = (given) => {
  const text = (x) => (typeof x === 'string' ? x.replace(/\s+/g, ' ').trim() : '')
  if (!Array.isArray(given.own)) return null
  const own = given.own.map((o) => Object.fromEntries(OWN_FIELDS.map((k) => [k, text(o?.[k])])))
  return own.every((o) => OWN_FIELDS.every((k) => o[k])) ? own : null
}

// Whether nothing of a record waits for an answer, and none for the owner.
const settle = (record) => {
  record.settled = !openOf([record]).length && !findingsOf([record]).some((f) => f.answer?.stopped)
  return record
}

// Why a reviewer's answer is refused, or null: what a run is held to before it is recorded (D-035).
const findingsRefused = (kind, data, pictures = []) => {
  if (!data || !Array.isArray(data.findings)) return 'it ended with no findings ({"findings": [...]})'
  // A finding with no title, or with a severity outside the four, is the reviewer's to say again: none of its block is
  // recorded, so no finding stands at a severity nobody gave it.
  const malformed = data.findings.flatMap((f, i) => {
    const said = []
    if (!f || typeof f !== 'object') return [`finding ${i + 1} is not an object`]
    if (!String(f.title ?? '').trim()) said.push(`finding ${i + 1} has no title`)
    if (!SEVERITIES.includes(String(f.severity ?? '').trim().toLowerCase())) {
      said.push(`finding ${i + 1}${f.title ? ` ("${String(f.title).trim()}")` : ''} has the severity ${f.severity === undefined ? 'none' : JSON.stringify(f.severity)}, not one of ${SEVERITIES.join(', ')}`)
    }
    // A design finding is seen in a picture its brief listed (D-047).
    if (kind === 'design' && !pictures.includes(f.picture)) said.push(`finding ${i + 1} names ${f.picture ? `the picture ${f.picture}, which was not drawn` : 'no picture it is seen in'}`)
    return said
  })
  if (malformed.length) return `its findings are not recorded: ${malformed.join('; ')}`
  // The general reviewer re-rates the size and the risk from the code; a review without it is not recorded.
  if (kind === 'general' && !reratingIn(data)) {
    return `its review is not recorded: it ended with no re-rating of the size and the risk, each with its reason ("size": "${SIZES.join('|')}|past ${SIZES[SIZES.length - 1]}", "size_reason", "risk": "${LEVELS.join('|')}", "risk_reason", flat beside its findings)`
  }
  if (kind === 'general' && !ownIn(data)) {
    return `its review is not recorded: it does not name what the change adds of our own where a tool does the job, each with ${OWN_FIELDS.map((k) => `"${k}"`).join(', ')} ("own", an empty list when there is none)`
  }
  return null
}

// One writer of a story's review records at a time: send starts each reviewer as a process of its own, and two that end
// together would number their findings alike. The lock is a folder, made or not; one whose process is gone is taken.
const alone = (dir, work) => {
  fs.mkdirSync(dir, { recursive: true })
  const lock = path.join(dir, 'review.lock')
  const held = path.join(lock, 'pid')
  for (const end = Date.now() + 60000; ; ) {
    try {
      fs.mkdirSync(lock)
      break
    } catch (e) {
      if (e.code !== 'EEXIST') throw e
    }
    let pid = 0
    try {
      pid = Number(fs.readFileSync(held, 'utf8'))
    } catch {}
    if ((pid && !alive(pid)) || Date.now() > end) fs.rmSync(lock, { recursive: true, force: true })
    else Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 20)
  }
  try {
    fs.writeFileSync(held, String(process.pid))
    return work()
  } finally {
    fs.rmSync(lock, { recursive: true, force: true })
  }
}

// A reviewer's answer its run was held to, recorded against the commit its brief named: its findings numbered, the general
// reviewer's re-rating beside them, and its run (its session, transcript and cost).
const recordData = (root, cfg, story, kind, given) => alone(recordsOf(root, cfg, story), () => recordOneOf(root, cfg, story, kind, given))
const recordOneOf = (root, cfg, story, kind, { id, data, model, briefed, ran, run }) => {
  const rerating = kind === 'general' ? reratingIn(data) : null
  const own = kind === 'general' ? ownIn(data) : null
  // The reviewer's requests by model and effort, as its transcript shows them, beside the effort its agent sets.
  const effort = readerEffort(root)
  // The findings are the commit's the reviewer was briefed on, not whatever HEAD is now.
  const tip = briefed.head
  const dir = recordsOf(root, cfg, story)
  const records = reviewRecords(root, cfg, story)
  // Numbered from the highest id recorded, never from the count: a review recorded again replaces its own findings, so
  // a count would give a later finding an id one still holds, and its answer would reach the older copy (ST80).
  let n = Math.max(0, ...findingsOf(records).map((f) => Number(String(f.id).replace(/^R/, '')) || 0))
  const findings = data.findings.map((f) => ({
    id: `R${++n}`,
    severity: String(f.severity).trim().toLowerCase(),
    title: String(f.title).trim(),
    where: String(f.where || '').trim(),
    why: String(f.why || '').trim(),
    ...(kind === 'design' ? { picture: f.picture } : {}),
    answer: null,
  }))
  // Kept by the tree reviewed (D-030): a squash or a reword of the same tree keeps the review.
  const file = recordFile(dir, 'review', root, tip)
  const tree = treeOf(root, tip)
  const existing = records.find((r) => r.head === tip || (tree && r.tree === tree))
  // Its base and the change's patch-id from there: a rebase that leaves the change as it was keeps the review (P11).
  const from = base(root, cfg)
  // A later commit of a tree reviewed before (a revert back to it) moves the record there: it is that commit's review now,
  // so what came before it is never read as after it.
  const moved = existing && existing.head !== tip && existing.commit !== tip
  const out = existing
    ? { ...existing, ...(moved ? { head: tip, base: from, patch: patchOf(root, from, tip), at: now() } : {}) }
    : { head: tip, tree, base: from, patch: patchOf(root, from, tip), at: now(), reviews: [], settled: false }
  delete out.file
  // The commits its brief was made of, and those a later brief gave it alone: what no reviewer read is asked of these.
  out.reviews = [
    ...(out.reviews || []).filter((v) => v.agent !== id),
    { kind, agent: id, model, effort, ran, at: now(), findings, ...(rerating ? { rerating } : {}), ...(own ? { own } : {}), ...(briefed.commits ? { commits: briefed.commits } : {}), ...(briefed.read ? { read: briefed.read } : {}), ...run },
  ]
  writeJson(file, settle(out))
  const lines = findings.length
    ? findings.map((f) => `${f.id} (${f.severity}) ${f.title} at ${f.where}${f.picture ? `, seen in ${f.picture}` : ''}: ${f.why}`)
    : [`the ${kind} reviewer found nothing`]
  if (offOf(ran, { effort }).effort) lines.push(`the ${kind} reviewer ${id} ran off its effort (${effort}): ${splitText(ran)}`)
  for (const o of own || []) lines.push(`of our own: ${ownText(o)}`)
  if (rerating) {
    // The risk the reviewers now follow: the highest re-rating, held at its floors.
    const said = readBrief(dir, {})
    const mine = changeOf(root, cfg, from, story)
    const applied = riskNow(root, cfg, said, mine, reratingOf(reviewRecords(root, cfg, story)))
    lines.push(
      `re-rated: size ${rerating.size} (${rerating.size_reason}); risk ${rerating.risk} (${rerating.risk_reason})`,
      [
        `the risk now: ${applied.level}`,
        ...(applied.rerated !== rerating.risk ? [`the highest re-rating, ${applied.rerated}`] : []),
        ...(applied.level !== applied.rerated ? [`held at its floor (the diff ${applied.diff}${applied.spec ? `, the spec ${applied.spec}` : ''}${applied.declared ? `, the declared ${applied.declared}` : ''})`] : []),
      ].join(', '),
    )
  }
  return {
    data: { story, head: tip, kind, agent: id, findings, ...(rerating ? { rerating } : {}), ...(own ? { own } : {}) },
    text: lines.join('\n'),
    story,
    fields: { findings: findings.length },
  }
}

// `review run [<kind>…]`: the reviewers `next` names (or the kinds given), each briefed, started by the loop side by
// side as the pinax-reader agent through Claude Code's non-interactive mode, and recorded from its answer (D-035). A run
// that fails or ends without its answer is started again once; twice, it is reported and nothing of it is recorded.
const runReviewers = async (root, cfg, story, rest) => {
  const s = rest.length ? null : state(root, cfg, story)
  const kinds = rest.length ? rest : ['review-tests', 'review'].includes(s.step) ? s.kinds || [] : []
  if (!kinds.length) refuse(`no reviewer is due: the next step is ${s.step}: ${s.why}`)
  // Noted before the briefs are written, which for one who looks at the screens draws them first.
  const noted = reviewingFile(recordsOf(root, cfg, story))
  writeJson(noted, { pid: process.pid, kinds, at: now() })
  let briefs
  try {
    briefs = kinds.map((kind) => ({ kind, made: reviewBrief(root, cfg, story, kind) }))
  } catch (e) {
    fs.rmSync(noted, { force: true })
    throw e
  }
  const effort = readerEffort(root) || 'high'
  const ran = await readerRuns(
    root,
    briefs.map(({ kind, made }) => ({ brief: made.file, model: made.model, effort, schema: findingsSchema(kind), check: (data) => findingsRefused(kind, data, readJson(made.file.replace(/\.md$/, '.json'))?.pictures) })),
  ).finally(() => fs.rmSync(noted, { force: true }))
  const dir = recordsOf(root, cfg, story)
  // Every run the loop started, a failed one's too, so the report counts each under its role (D-035).
  fs.mkdirSync(dir, { recursive: true })
  for (const [i, { kind }] of briefs.entries()) {
    for (const a of ran[i].attempts || []) fs.appendFileSync(path.join(dir, READER_RUNS), `${JSON.stringify({ kind, role: `reviewer:${kind}`, ...a })}\n`)
  }
  const lines = []
  const results = []
  let status = 0
  briefs.forEach(({ kind, made }, i) => {
    const r = ran[i]
    const name = path.basename(made.file).replace(/\.md$/, '')
    const tried = r.failed ? [`  started again: its first run ${r.failed[0]}`] : []
    if (!r.ok) {
      status = Math.max(status, 1)
      lines.push(`${kind} reviewer: no answer, nothing recorded: its first run ${r.why[0]}; started again, ${r.why[1]}`)
      results.push({ kind, ok: false, why: r.why })
      return
    }
    let out
    try {
      out = recordData(root, cfg, story, kind, {
        id: r.session,
        data: r.data,
        model: r.model,
        briefed: readJson(path.join(dir, `${name}.json`)),
        ran: splitOf(requestsOf(r.transcript)),
        run: { transcript: r.transcript, cost: r.cost, runs: r.runs, started: r.started, ended: r.ended },
      })
    } catch (e) {
      if (!(e instanceof Stop)) throw e
      out = { status: e.status, text: e.message }
    }
    status = Math.max(status, out.status || 0)
    lines.push(`${kind} reviewer ${r.session}:`, ...tried, ...String(out.text).split('\n').map((l) => `  ${l}`))
    results.push({ kind, ok: !out.status, agent: r.session, ...(out.data ? { findings: out.data.findings } : {}) })
  })
  return {
    status,
    data: { story, ran: results },
    text: lines.join('\n'),
    story,
    fields: { findings: results.reduce((n, r) => n + (r.findings?.length || 0), 0), recorded: results.filter((r) => r.ok).length, kinds },
  }
}

const answer = (root, cfg, story, rest, opts) => alone(recordsOf(root, cfg, story), () => answerOf(root, cfg, story, rest, opts))
const answerOf = (root, cfg, story, rest, opts) => {
  const [id] = rest
  if (!id || (!opts.fixed && !opts.reject) || (opts.fixed && opts.reject)) {
    refuse('usage: review answer <id> --fixed <commit> | --reject <why>')
  }
  const records = reviewRecords(root, cfg, story)
  const holder = records.find((r) => findingsOf([r]).some((f) => f.id === id))
  if (!holder) refuse(`no finding ${id} in ${story}'s reviews`)
  const finding = findingsOf([holder]).find((f) => f.id === id)
  if (opts.fixed) {
    const sha = git(['rev-parse', '--verify', '-q', `${opts.fixed}^{commit}`], { cwd: root, allow: true })
    if (!sha) refuse(`no commit ${opts.fixed}`)
    const ancestor = git(['merge-base', '--is-ancestor', sha, 'HEAD'], { cwd: root, allow: true }) !== null
    if (!ancestor) refuse(`${opts.fixed} is not on this branch`)
    if (sha === holder.head || git(['merge-base', '--is-ancestor', sha, holder.head], { cwd: root, allow: true }) !== null) {
      refuse(`${opts.fixed} is not after the review of ${holder.head.slice(0, 12)}: a fix is a commit made since`)
    }
    // A severe finding of the tests is answered by the commit that corrects a test, which red then proves (lib.mjs
    // unprovenFixes); where several correct it, the last, whose tests are the ones run.
    if (SEVERE.has(finding.severity) && (holder.reviews || []).some((v) => v.kind === 'tests' && v.findings.includes(finding))) {
      const tests = new RegExp(cfg.testPaths)
      const changed = (git(['show', '--no-renames', '--name-only', '--format=', sha], { cwd: root, allow: true }) || '').split('\n')
      if (!changed.some((p) => p && tests.test(p))) refuse(`${id} is a ${finding.severity} finding of the tests, and ${opts.fixed} changes no test: name the commit that corrects it, the last where there are several`)
    }
    // Its patch-id beside its commit: after a rebase the fix is found by it, and an answer the branch no longer holds
    // either way is stale (AC95).
    finding.answer = { fixed: sha, patch: commitPatch(root, sha), at: now() }
  } else {
    const stopped = SEVERE.has(finding.severity)
    finding.answer = { rejected: String(opts.reject), at: now(), ...(stopped ? { stopped: true } : {}) }
  }
  const out = { ...holder }
  const name = out.file
  delete out.file
  writeJson(path.join(recordsOf(root, cfg, story), name), settle(out))
  const text = finding.answer.stopped
    ? `${id} is ${finding.severity} and rejected: the build stops here for the owner; message them with the finding and your reason`
    : `${id} answered`
  return { data: { story, finding }, text, story }
}

export const review = async (args) => {
  const [sub, ...rest0] = args
  const { positional: rest, opts } = options(rest0)
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, opts.story)
  if (sub === 'answer') return answer(root, cfg, story, rest, opts)
  if (sub === 'run') return runReviewers(root, cfg, story, rest)
  refuse('usage: review <run|answer> …')
}
