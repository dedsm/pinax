#!/usr/bin/env node
// scripts/d012-rename.mjs [<root>]: D-012's rename of the living documents, a tool of ST67's build kept as the record of
// how it was carried out. The large unit becomes an epic and the slice a story: the specs move from
// docs/design/stories/sNN-<name>.md to docs/design/epics/epNN-<name>.md, and every living document speaks the new words
// and ids, by the loop's mapping (.claude/skills/pinax/loop/mapping.mjs), which holds them once. What stays as written:
// the decision records, the proposals' list, the product crates and their tests, and the prose of the rename's own
// story (E67) and of its criteria, which describe the rename in the words before it; its heading, the ids of its fields
// and its criteria's tags are renamed like every other. Deterministic, so a rebuild on a new base runs it again in
// place of resolving conflicts by hand; run on a tree it has already renamed it refuses (exit 2) and changes nothing,
// since a swap run twice would swap back.
import fs from 'node:fs'
import path from 'node:path'
import { SPECS, epicFile, idsIn, pathsIn, renameWords } from '../.claude/skills/pinax/loop/mapping.mjs'

const root = path.resolve(process.argv[2] || process.cwd())
const at = (rel) => path.join(root, rel)
// Where the specs go: the loop's config holds it (`epics`), as brief and gate read it.
const EPICS = JSON.parse(fs.readFileSync(new URL('../.claude/skills/pinax/loop/config.json', import.meta.url), 'utf8')).epics

// The rename's own story, whose prose stays as written.
const OWN = 'E67'
// The living documents besides the specs: words and ids, or ids alone where the words are the product's own.
const WHOLE = [
  'AGENTS.md',
  '.claude/agents/pinax-reader.md',
  '.claude/skills/pinax/README.md',
  '.claude/skills/pinax/.claude-plugin/plugin.json',
  '.claude/skills/pinax/skills/feat/SKILL.md',
  '.claude/skills/pinax/skills/retro/SKILL.md',
  '.claude/skills/pinax/skills/review/SKILL.md',
  ...listed('tools/archcheck/src', '.rs'),
]
const IDS_ONLY = ['docs/design/architecture/glossary.md', 'docs/design/architecture/notes.md']

function listed(dir, ext) {
  try {
    return fs
      .readdirSync(at(dir))
      .filter((n) => n.endsWith(ext))
      .sort()
      .map((n) => `${dir}/${n}`)
  } catch {
    return []
  }
}

// A path to a file that keeps its name through the rename (tests/tests/story.rs, the reader's test) is left as written:
// the swap would turn its words into a path that does not exist. Every path-like token naming a file the tree holds
// outside the old specs folder is set aside before the swap and put back after it.
const PATH = /[\w.-]+(?:\/[\w.-]+)+\.\w+/g
const kept = (text) => [...new Set(text.match(PATH) || [])].filter((p) => !p.startsWith(`${SPECS.before}/`) && fs.existsSync(at(p)) && fs.statSync(at(p)).isFile())
const keeping = (swap) => (text) => {
  const paths = kept(text)
  let out = text
  paths.forEach((p, i) => { out = out.replaceAll(p, `\u0000${i}\u0000`) })
  out = swap(out)
  paths.forEach((p, i) => { out = out.replaceAll(`\u0000${i}\u0000`, p) })
  return out
}
const whole = keeping((text) => pathsIn(idsIn(renameWords(text)), EPICS))

// The template's slice placeholders from before the slices had E ids (`S<n>.1`, `S<m>.<k>`) are a story's.
const placeholders = (text) => text.replace(/\bS<n>\.\d+\b/g, 'E<nn>').replace(/\bS<m>\.<k>/g, 'E<nn>')

// An epic's file: every line in the new words, but in the rename's own story, whose heading and fields have their ids
// renamed and whose prose stays, and in its criteria, whose tag alone is renamed (a criterion's wrapped lines with it).
const spec = (text) => {
  const lines = placeholders(text).split('\n')
  const out = []
  let own = false
  let field = false
  let criterion = false
  for (const line of lines) {
    if (/^#{1,3} /.test(line)) {
      own = new RegExp(`^### ${OWN}:`).test(line)
      field = false
      criterion = false
      out.push(own ? idsIn(line) : whole(line))
      continue
    }
    const tag = line.match(new RegExp(`^(- \\*\\*AC\\d+\\*\\* \`\\w+\`: )\\(${OWN}\\)(.*)$`))
    if (tag) {
      criterion = true
      out.push(`${tag[1]}(${idsIn(OWN)})${tag[2]}`)
      continue
    }
    const continued = /^\s+\S/.test(line) && !/^\s*- /.test(line)
    if (criterion && continued) {
      out.push(line)
      continue
    }
    criterion = false
    if (own) {
      if (line.startsWith('- **')) field = true
      else if (!continued) field = false
      out.push(field ? idsIn(line) : line)
      continue
    }
    out.push(whole(line))
  }
  return out.join('\n')
}

const before = at(SPECS.before)
const now = at(EPICS)
if (fs.existsSync(now) || !fs.existsSync(before)) {
  process.stderr.write(
    `d012-rename: ${root} is already renamed (${fs.existsSync(now) ? `${EPICS} exists` : `no ${SPECS.before}`}): a swap run twice would swap back, so nothing is changed\n`,
  )
  process.exit(2)
}

let changed = 0
fs.mkdirSync(now, { recursive: true })
for (const name of fs.readdirSync(before).sort()) {
  const from = path.join(before, name)
  if (!fs.statSync(from).isFile()) continue
  const text = fs.readFileSync(from, 'utf8')
  fs.writeFileSync(path.join(now, epicFile(name)), name.endsWith('.md') ? spec(text) : text)
  changed += 1
}
fs.rmSync(before, { recursive: true })
for (const [rel, rename] of [...WHOLE.map((f) => [f, whole]), ...IDS_ONLY.map((f) => [f, idsIn])]) {
  if (!fs.existsSync(at(rel))) continue
  const text = fs.readFileSync(at(rel), 'utf8')
  const renamed = rename(text)
  if (renamed !== text) {
    fs.writeFileSync(at(rel), renamed)
    changed += 1
  }
}
process.stdout.write(`d012-rename: ${changed} files renamed under ${root}\n`)
