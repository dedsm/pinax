// scout.mjs: the scout of P51's trial (ST86): an agent on Haiku that reads before the builder's tests, in a context of
// its own, and hands the builder a digest of where things are, so the builder's ~80 later requests carry the digest
// and not the reading. A trial, not a rule: the config's models.scout names its model, the sizes it covers and the
// builds it counts; the brief sets a scout on a build it covers and writes its brief, `next` names the scout's step
// between the brief and the tests, and `scout record` keeps the digest from the scout's own transcript, with the files
// it names, which the report counts the builder reading before its first write. The tally sets the trial's builds
// against the M builds before it, and the retro after them decides.
//
//   scout record <agent> [--session <id>]   the scout's digest, read from its own transcript, and the files it names
import fs from 'node:fs'
import path from 'node:path'
import { agentOf, config, currentStory, git, now, options, readJson, readLines, recordsOf, refuse, sessionId, top, writeJson } from './lib.mjs'
import { builds, scoutBuilds } from './tally.mjs'

export const BRIEF = 'scout-brief.md'
export const DIGEST = 'digest.md'
export const RECORD = 'scout.json'

const grouped = (n) => String(n).replace(/\B(?=(\d{3})+(?!\d))/g, ',')

// The scout a story's build is briefed with: none for a size the trial does not cover, or once the trial has counted
// its builds among the landed reports on the configured model (as the tally counts them); a story briefed with one
// keeps it when briefed again.
export const scoutFor = (root, cfg, story, past, saved) => {
  const s = cfg.models?.scout
  if (!s || !(s.sizes || []).includes(story.size)) return null
  if (saved?.models?.scout) return saved.models.scout
  if (scoutBuilds(builds(root, cfg, past).all).length >= s.builds) return null
  return { model: s.model, trial: true }
}

// The Agent call that starts the scout on its brief, as `next` names it.
export const startLine = (root, cfg, story) => {
  const s = cfg.models.scout
  const brief = path.relative(root, path.join(recordsOf(root, cfg, story), BRIEF))
  return `the Agent tool, subagent_type ${s.agent || 'pinax-scout'} on ${s.model}, description "scout", prompt only: Read ${brief} and do what it says.; then ${`node ${cfg.home}/loop.mjs`} scout record <agent id>`
}

// The scout's brief, beside the facts file: what to read first, what the digest gives and how long it may be. Written
// by the brief for a build the trial covers; nothing in it is the builder's.
export const writeScoutBrief = (root, cfg, record) => {
  const s = cfg.models.scout
  const story = record.story
  const facts = path.join(root, record.facts)
  const commands = (story.commands || []).map((v) => `\`pinax ${v}\``)
  const lines = [
    `# The scout's brief: ${story.id}: ${story.title}`,
    '',
    `You are the scout of this build (P51's trial, on ${s.model}). The builder writes the story's tests next, then its code, and reads your digest before it opens anything: you find where things are, so it opens only the ranges it will edit. You change no file and judge nothing.`,
    '',
    `The checkout: ${root}. Work there, by absolute paths.`,
    '',
    '## Read first',
    '',
    `${facts}: the story's section of its epic, then what it reads first, computed at ${cfg.base}. It passes whole: read it first. It prints brain's behaviour and the glossary's text word for word, and the builder has it too: never restate brain's behaviour and the glossary's text, and never read brain's source.`,
    '',
    `The story: ${story.size}${story.contexts?.length ? `; its contexts: ${story.contexts.join(', ')}` : ''}${commands.length ? `; its commands: ${commands.join(', ')}` : ''}.`,
    '',
    '## What the digest gives',
    '',
    "For each thing the story's code will call, extend or follow:",
    '',
    "- the harness's helpers its tests will use: `tests/src/lib.rs` for the black-box tests, `.claude/skills/pinax/test/harness.mjs` for the loop's own;",
    "- the closest command of the same kind, the one the story's command is built after: its module and what it calls;",
    "- each declared context's ports and published parts (the facts file outlines their files);",
    '- where each refusal code and config key the story touches is declared;',
    '- a tool or crate that already does a job the story needs: the workspace\'s `Cargo.toml`, the flake\'s packages, the standard library, git, git-crypt, gpg or dstask;',
    '',
    'give its path, its line range and its signature or first line, one entry a line: `path:from-to` — what it is — its signature or first line. Quote code only as a command printed it, never paraphrased: `grep -n`, `git grep -n`, `sed -n`. Name what you looked for and did not find as not found.',
    '',
    `About ${grouped(s.digest || 20000)} tokens at most: where things are, never their text at length.`,
    '',
    '## How',
    '',
    'Search before you read (`git grep -n`, `grep`, `ls`, `find`), then read the ranges you need, several together in one request; never a file past 32 KB whole.',
    '',
    '## Your final message',
    '',
    `The digest, in Markdown, and nothing else: the loop keeps your last message as it is (\`loop.mjs scout record\`), and the builder reads it before its tests.`,
  ]
  const file = path.join(recordsOf(root, cfg, story.id), BRIEF)
  fs.writeFileSync(file, `${lines.join('\n')}\n`)
  return path.relative(root, file)
}

// The text of an agent's last message: what it said, read from its own transcript.
const lastText = (transcript) => {
  const lines = readLines(transcript)
  for (let i = lines.length - 1; i >= 0; i--) {
    const m = lines[i].message
    if (lines[i].type !== 'assistant' || !m || !Array.isArray(m.content)) continue
    const text = m.content
      .filter((b) => b && b.type === 'text')
      .map((b) => b.text)
      .join('\n')
      .trim()
    if (text) return { text, model: m.model || null }
  }
  return { text: '', model: null }
}

// The files a digest names that the checkout tracks, in the order it names them: each run of path characters, a
// line range after it (`:12-30`) and a checkout's absolute prefix aside. Our own few lines: no library reads the paths a
// piece of prose names.
export const namedPaths = (root, text) => {
  const tracked = new Set((git(['ls-files', '-z'], { cwd: root, allow: true }) || '').split('\0').filter(Boolean))
  const out = []
  for (const word of String(text).match(/[A-Za-z0-9_./@+-]+/g) || []) {
    const bare = word.replace(/\.+$/, '')
    const rel = path.isAbsolute(bare) ? path.relative(root, bare) : path.normalize(bare)
    if (tracked.has(rel) && !out.includes(rel)) out.push(rel)
  }
  return out
}

// The scout's digest, from its own transcript: an agent of the scout's type, told only to read the brief the script
// wrote, its last message kept as it is, with the files it names.
const record = (root, cfg, story, rest, opts) => {
  const [agentId] = rest
  if (!agentId) refuse('usage: scout record <agent id> [--session <id>]')
  const dir = recordsOf(root, cfg, story)
  const said = readJson(path.join(dir, 'brief.json'))
  if (!said?.models?.scout) refuse(`${story}'s brief set no scout: the trial covers ${(cfg.models.scout?.sizes || []).join(' and ') || 'no'} builds while it counts`)
  const type = cfg.models.scout.agent || 'pinax-scout'
  const agent = agentOf(root, sessionId(opts.session), agentId)
  if (agent.meta.agentType !== type) refuse(`the agent ${agent.id} ran as ${agent.meta.agentType || 'an unknown type'}, not ${type}: start the scout as its own agent`)
  const first = readLines(agent.transcript).find((l) => l.type === 'user' && l.message)
  const told = first ? (typeof first.message.content === 'string' ? first.message.content : JSON.stringify(first.message.content)) : ''
  if (!new RegExp(`^Read (?:\\S*/)?${BRIEF.replace('.', '\\.')} and do what it says\\.$`).test(told.trim())) {
    refuse(`the agent ${agent.id} was not told only to read the scout's brief ("Read ${path.relative(root, path.join(dir, BRIEF))} and do what it says."): its brief is the script's alone`)
  }
  const { text, model } = lastText(agent.transcript)
  if (!text) return { status: 1, text: `the scout ${agent.id} ended with no digest: ask it again for one, or start another`, story }
  fs.writeFileSync(path.join(dir, DIGEST), `${text}\n`)
  const out = { agent: agent.id, model, at: now(), digest: DIGEST, bytes: Buffer.byteLength(text), paths: namedPaths(root, text) }
  writeJson(path.join(dir, RECORD), out)
  return {
    data: out,
    text: `the scout's digest is recorded: ${path.relative(root, path.join(dir, DIGEST))} (${grouped(out.bytes)} bytes, ${out.paths.length} files named): read it, then write the tests from it, opening only the ranges you will edit`,
    story,
  }
}

export const scout = async (args) => {
  const [sub, ...rest0] = args
  const { positional: rest, opts } = options(rest0)
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, opts.story)
  if (sub === 'record') return record(root, cfg, story, rest, opts)
  refuse('usage: scout record <agent id> [--session <id>]')
}
