// long-files.mjs: the files of code that have grown past their limit (the config's `long_files`, D-086), which the tally
// lists and each retro judges: a proposal to split one, or why it stands whole. Nothing else reads it: no gate and no
// check, since a length says where to look and nothing about whether the file is good.
import { epicsAt, git, matches } from './lib.mjs'

// What each retro said last of each file it was asked about, by its path.
const verdictsOf = (retros) => new Map(retros.flatMap((r) => (r.long_files || []).map((f) => [f.path, { ...f, at: r.at }])))

// The accepted proposals whose story is still to be built, as the base's epics say: one no epic holds is built, or never
// will be. A retro answers with one, and the file then waits for it.
export const toBuild = (root, cfg, proposals) => {
  const accepted = proposals.filter((p) => p.state === 'accepted' && p.story)
  if (!accepted.length) return []
  const open = new Set(epicsAt(root, cfg, cfg.base).flatMap((e) => e.stories.filter((s) => s.status && s.status !== 'done').map((s) => s.id)))
  return accepted.filter((p) => open.has(p.story))
}

// The files of the base past their limit, the longest first: those a retro is asked about (`asked`), and apart those the
// last word on said to stand whole, until they have grown by the config's `again` since (`standing`), and those whose
// split, by that word, is a proposal whose story is still to be built (`waiting`).
export const longFilesOf = (root, cfg, retros, proposals) => {
  const { limits, skip, again } = cfg.long_files
  const prefix = `${cfg.base}:`
  const counted = (git(['grep', '-I', '-c', '', cfg.base], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
  const over = counted.flatMap((line) => {
    const [, file, count] = /^(.*):(\d+)$/.exec(line.slice(prefix.length))
    if (matches(skip, file) || matches(cfg.generated || [], file)) return []
    const limit = limits.find((l) => matches(l.paths, file)).lines
    return Number(count) > limit ? [{ path: file, lines: Number(count), limit }] : []
  })
  if (!over.length) return { asked: [], standing: [], waiting: [] }
  const since = retros.at(-1)?.at
  const log = git(['log', '--first-parent', '-m', '--name-only', '--format=', ...(since ? [`--since=${since}`] : []), cfg.base, '--', ...over.map((f) => f.path)], { cwd: root, allow: true }) || ''
  const merges = new Map()
  for (const file of log.split('\n')) merges.set(file, (merges.get(file) || 0) + 1)
  const verdicts = verdictsOf(retros)
  const waits = new Map(toBuild(root, cfg, proposals.filter((p) => over.some((f) => verdicts.get(f.path)?.proposal === p.id))).map((p) => [p.id, p.story]))
  const out = { asked: [], standing: [], waiting: [] }
  for (const f of over.sort((a, b) => b.lines - a.lines || a.path.localeCompare(b.path))) {
    const file = { ...f, merges: merges.get(f.path) || 0 }
    const said = verdicts.get(f.path)
    if (said?.whole && f.lines < said.lines * again) out.standing.push({ ...file, whole: said.whole, judged: { at: said.at, lines: said.lines } })
    else if (waits.has(said?.proposal)) out.waiting.push({ ...file, proposal: said.proposal, story: waits.get(said.proposal) })
    else out.asked.push(file)
  }
  return out
}

const fileText = (f) => `${f.path}: ${f.lines} lines, over ${f.limit}, changed by ${f.merges} ${f.merges === 1 ? 'merge' : 'merges'} since the last retro`
export const longFilesText = ({ asked, standing, waiting }) =>
  asked.length + standing.length + waiting.length
    ? [...asked.map((f) => `long file ${fileText(f)}`), ...standing.map((f) => `stands whole ${fileText(f)}: ${f.whole} (judged at ${f.judged.lines} lines)`), ...waiting.map((f) => `waits for ${f.story} ${fileText(f)}: ${f.proposal} splits it`)]
    : ['long files: none over its limit']

// The question's part of the proposer's brief, and of the schema its answer is held to: none with no file to judge.
export const longFilesBrief = (asked) =>
  asked.length
    ? [
        '## The files that have grown long',
        '',
        'Each of these is past its limit. Read it, and judge whether it is about several things that a build changes apart. Answer for every one in the block, as `"long_files"`, a list: `{"path": "<the file>", "proposal": "<title>"}`, a proposal of this block whose `files` name it, to split it by what it is about (or the id of an earlier one whose `files` name it, still open or accepted and not built yet), or `{"path": "<the file>", "whole": "<why>"}`, why it stands whole, which is then not asked again until it has grown by a quarter. A file whose split is accepted and not built yet is answered with that proposal, by its id, never as one that stands whole: it is not asked about again until its story has landed, or the proposal is dropped. A length alone is no reason to split. A block that leaves one out is not recorded.',
        '',
        ...asked.map((f) => `- \`${f.path}\`: ${f.lines} lines, over ${f.limit}, changed by ${f.merges} ${f.merges === 1 ? 'merge' : 'merges'} since the last retro`),
        '',
      ]
    : []
export const longFilesSchema = (asked, text) => ({
  type: 'array',
  minItems: asked.length,
  items: {
    type: 'object',
    properties: { path: { type: 'string', enum: asked.map((f) => f.path) }, proposal: text, whole: text },
    required: ['path'],
    anyOf: [{ required: ['proposal'] }, { required: ['whole'] }],
  },
})

// What a retro said of each file asked about: `open` are the earlier proposals that wait for a
// decision or for their story, and `added` those of its block, each with its id once it has one. Either names the file in its files. A file with no answer that holds is told in `missing`, with why.
export const longFilesAnswered = (asked, said, { open, added }) => {
  const answers = []
  const missing = []
  for (const { path, lines } of asked) {
    const answer = (Array.isArray(said) ? said : []).find((x) => x?.path === path)
    const splits = (p) => (p.files || []).includes(path)
    const proposal = added.find((p) => p.title === answer?.proposal && splits(p)) || open.find((p) => p.id === answer?.proposal && splits(p))
    if (proposal) answers.push({ path, lines, proposal: proposal.id })
    else if (typeof answer?.whole === 'string' && answer.whole.trim()) answers.push({ path, lines, whole: answer.whole.trim() })
    else missing.push(`${path}${answer?.proposal ? ` (${JSON.stringify(answer.proposal)} is no title of a proposal of the block, and no id of an earlier one still open or to be built, that names it in its files)` : ''}`)
  }
  return { answers, missing }
}
