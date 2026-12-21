// review.mjs: a reviewer's brief, its findings and their answers. The brief is the script's, the findings the
// reviewer's own (read from its transcript in Claude Code's records, never retold by the builder), and each answer
// is the builder's: a commit that fixes the finding, or a reason in writing. A rejected critical or high finding
// stops the build for David.
import fs from 'node:fs'
import path from 'node:path'
import { SEVERE, findingsOf, reratingOf, reviewBrief, reviewRecords } from './brief.mjs'
import {
  LEVELS,
  SIZES,
  briefedAgent,
  base,
  commitPatch,
  commits,
  config,
  currentStory,
  finalJson,
  git,
  head,
  now,
  offOf,
  options,
  patchOf,
  readBrief,
  readJson,
  requestsOf,
  changeOf,
  recordFile,
  recordsOf,
  refuse,
  riskNow,
  sessionId,
  splitOf,
  splitText,
  top,
  treeOf,
  writeJson,
} from './lib.mjs'

const SEVERITIES = ['critical', 'high', 'medium', 'low']

// The effort every reviewer runs at, whatever the build session's: the one its agent's definition sets, which Claude
// Code starts it at. Null when the checkout's definition sets none.
const READER = '.claude/agents/pinax-reader.md'
const readerEffort = (root) => {
  const file = path.join(root, READER)
  const front = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').match(/^---\n([\s\S]*?)\n---\n/) : null
  return front?.[1].match(/^effort:\s*(\S+)\s*$/m)?.[1] || null
}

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

// Whether every finding of a record is answered and none waits for David.
const settle = (record) => {
  const all = (record.reviews || []).flatMap((v) => v.findings || [])
  record.settled = all.every((f) => f.answer && !f.answer.stopped)
  return record
}

const brief = (root, cfg, story, rest) => {
  const [kind] = rest
  if (!kind) refuse('usage: review brief <general|docs|security|tests|fix|spec|architecture|audit>')
  const made = reviewBrief(root, cfg, story, kind)
  const rel = path.relative(root, made.file)
  const effort = readerEffort(root)
  return {
    data: { story, kind, ...made, effort, file: rel },
    text: `Start a fresh reviewer with the Agent tool, as subagent_type pinax-reader on ${made.model}${effort ? ` at effort ${effort}` : ''}, its description "review: ${kind}", its prompt only: Read ${rel} and do what it says.`,
    story,
  }
}

const record = (root, cfg, story, rest, opts) => {
  const [kind, agentId] = rest
  if (!kind || !agentId) refuse('usage: review record <kind> <agent id> [--session <id>]')
  // A review is the script's: a read-only reviewer, told only to read the brief the script wrote for this kind
  // (`Read <the brief> and do what it says.`, as review brief prints it).
  const { agent, told: named } = briefedAgent(root, sessionId(opts.session), agentId, 'pinax-reader', `review-brief-${kind}-[0-9a-f]{12}\\.md`, 'the reviewer')
  const told = named && [named[0], named[1].replace(/\.md$/, '')]
  if (!told) {
    refuse(`the agent ${agent.id} was not told only to read a ${kind} brief the script wrote ("Read <brief> and do what it says."): its brief is the script's alone`)
  }
  const briefed = readJson(path.join(recordsOf(root, cfg, story), `${told[1]}.json`))
  if (!briefed) refuse(`no record of the brief ${told[1]}: run review brief ${kind}, and start the reviewer on it`)
  const { data, model, error } = finalJson(agent.transcript)
  // A transcript that ends without its block (D-030): the reviewer is asked once more, with the words given here, and a
  // second miss starts another on a fresh brief. Which reviewer was asked is kept in the story's records.
  const missed = (why) => {
    const dir = recordsOf(root, cfg, story)
    const mark = path.join(dir, `asked-${agent.id}.json`)
    if (readJson(mark)) {
      return { status: 1, text: `the reviewer ${agent.id} ${why}, again after it was asked once more: start another on a fresh brief (review brief ${kind}), and record that one`, story }
    }
    writeJson(mark, { agent: agent.id, kind, why, at: now() })
    return {
      status: 1,
      text: `the reviewer ${agent.id} ${why}: ask it once more, with SendMessage to ${agent.id} and the message "End with the one fenced JSON block your brief asks for, and nothing after it.", then run review record ${kind} ${agent.id} again`,
      story,
      fields: { asked: agent.id },
    }
  }
  if (error) return missed(`ended with a findings block that does not parse (${error})`)
  if (!data || !Array.isArray(data.findings)) return missed('ended with no findings block (a fenced JSON {"findings": [...]})')
  // A finding with no title, or with a severity outside the four, is the reviewer's to say again: none of its block is
  // recorded, so no finding stands at a severity nobody gave it.
  const malformed = data.findings.flatMap((f, i) => {
    const said = []
    if (!f || typeof f !== 'object') return [`finding ${i + 1} is not an object`]
    if (!String(f.title ?? '').trim()) said.push(`finding ${i + 1} has no title`)
    if (!SEVERITIES.includes(String(f.severity ?? '').trim().toLowerCase())) {
      said.push(`finding ${i + 1}${f.title ? ` ("${String(f.title).trim()}")` : ''} has the severity ${f.severity === undefined ? 'none' : JSON.stringify(f.severity)}, not one of ${SEVERITIES.join(', ')}`)
    }
    return said
  })
  if (malformed.length) {
    return {
      status: 1,
      text: `the reviewer ${agent.id}'s findings are not recorded: ${malformed.join('; ')}: ask it for the review again, or start another`,
      story,
    }
  }
  // The general reviewer re-rates the size and the risk from the code; a review without it is not recorded.
  const rerating = kind === 'general' ? reratingIn(data) : null
  if (kind === 'general' && !rerating) {
    return {
      status: 1,
      text: `the general reviewer ${agent.id}'s review is not recorded: it ended with no re-rating of the size and the risk, each with its reason ("size": "${SIZES.join('|')}|past ${SIZES[SIZES.length - 1]}", "size_reason", "risk": "${LEVELS.join('|')}", "risk_reason", flat beside its findings): ask it for the review again, or start another`,
      story,
    }
  }
  // The reviewer's requests by model and effort, as its transcript shows them, beside the effort its agent sets.
  const ran = splitOf(requestsOf(agent.transcript))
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
  out.reviews = [
    ...(out.reviews || []).filter((v) => v.agent !== agent.id),
    { kind, agent: agent.id, model: model || agent.meta.model || null, effort, ran, at: now(), findings, ...(rerating ? { rerating } : {}) },
  ]
  writeJson(file, settle(out))
  const lines = findings.length
    ? findings.map((f) => `${f.id} (${f.severity}) ${f.title} at ${f.where}: ${f.why}`)
    : [`the ${kind} reviewer found nothing`]
  if (offOf(ran, { effort }).effort) lines.push(`the ${kind} reviewer ${agent.id} ran off its effort (${effort}): ${splitText(ran)}`)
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
    data: { story, head: tip, kind, agent: agent.id, findings, ...(rerating ? { rerating } : {}) },
    text: lines.join('\n'),
    story,
    fields: { findings: findings.length },
  }
}

const answer = (root, cfg, story, rest, opts) => {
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
    ? `${id} is ${finding.severity} and rejected: the build stops here for David; message him with the finding and your reason`
    : `${id} answered`
  return { data: { story, finding }, text, story }
}

export const review = async (args) => {
  const [sub, ...rest0] = args
  const { positional: rest, opts } = options(rest0)
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, opts.story)
  if (sub === 'brief') return brief(root, cfg, story, rest)
  if (sub === 'record') return record(root, cfg, story, rest, opts)
  if (sub === 'answer') return answer(root, cfg, story, rest, opts)
  refuse('usage: review <brief|record|answer> …')
}
