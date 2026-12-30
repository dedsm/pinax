// design.mjs: a screen looked at before it lands (D-047). The paths that draw the web app's screens or give them their
// words (the config's `design`), which the design reviewer is due on; the screens drawn by the launcher's draw command,
// at the change in its checkout and at the base in a clone kept for it; and what a reviewer is told of the pictures.
// They stay in the build's records on this machine, a folder a commit (`pictures/<commit>`): a report keeps their names.
import fs from 'node:fs'
import path from 'node:path'
import { HERE, Stop, declarationTable, git, matches, readJson, recordsOf, run, writeJson } from './lib.mjs'

// The paths of a change the browser draws or is given its words by: the config's, and the published files of the
// contexts it names, which the declaration lists.
export const drawnOf = (cfg, paths) => {
  const contexts = (declarationTable()?.contexts || []).filter((c) => cfg.design.published.includes(c.id))
  const drawn = [...cfg.design.paths, ...contexts.flatMap((c) => c.published.flatMap((p) => p.paths))]
  return paths.filter((p) => matches(drawn, p) && !matches(cfg.design.except, p))
}

const PICTURES = 'pictures'
const folderOf = (dir, commit) => path.join(dir, PICTURES, commit.slice(0, 12))
// What was drawn of a commit, whole: its record is written once every picture is.
const drawnAt = (dir, commit) => readJson(`${folderOf(dir, commit)}.json`)

// The names of the pictures a build's records hold, each once, for its report.
export const picturesOf = (dir) => {
  const at = path.join(dir, PICTURES)
  const records = fs.existsSync(at) ? fs.readdirSync(at).filter((n) => n.endsWith('.json')) : []
  const names = [...new Set(records.flatMap((n) => readJson(path.join(at, n))?.names || []))].sort()
  return names.length ? { count: names.length, names } : null
}

// What a step says as it goes, beside what it ends with: `send` keeps both in the records (send-design.log).
const say = (text) => process.stderr.write(`${text}\n`)

// The base's tree, in a clone of this one that borrows its objects: never a worktree, and kept as long as the checkout is,
// so the build's later looks find it built. One made to be `compiled` starts as a copy of the `main` beside the checkout where
// that is compiled at this commit, as a build's worktree does (copy-main, D-066), and with nothing compiled elsewhere.
export const treeAt = (root, cfg, commit, { name = '', compiled = false } = {}) => {
  const at = path.join(root, `${cfg.design.base}${name}`)
  const made = !fs.existsSync(path.join(at, '.git'))
  if (made) {
    fs.rmSync(at, { recursive: true, force: true })
    fs.mkdirSync(path.dirname(at), { recursive: true })
    git(['clone', '-q', '--shared', '--no-checkout', git(['rev-parse', '--path-format=absolute', '--git-common-dir'], { cwd: root }), at], { cwd: root })
  }
  git(['checkout', '-q', '--force', '--detach', commit], { cwd: at })
  git(['clean', '-fdq'], { cwd: at })
  if (made && compiled) {
    const copy = run(['bash', path.join(HERE, 'copy-main'), path.join(path.dirname(root), 'main'), at])
    say(`the base's tree starts ${copy.status === 0 ? 'as a copy of main, compiled' : `with nothing compiled: ${(copy.stderr || copy.error || '').trim()}`}`)
  }
  return at
}

// The screens drawn in a tree, into the build's records, unless they already were; a drawing that fails stops the step
// with its reason, a verdict, never a review skipped.
const draw = (dir, cfg, tree, commit, what) => {
  const kept = drawnAt(dir, commit)
  if (kept) return kept.names
  const into = path.join(cfg.design.drawn, commit.slice(0, 12))
  fs.rmSync(path.join(tree, into), { recursive: true, force: true })
  const began = Date.now()
  const done = run([path.join(tree, cfg.launcher), ...cfg.commands.draw, into], { cwd: tree })
  const names = done.stdout.split('\n').filter((n) => n.endsWith('.png'))
  const missing = names.filter((n) => !fs.existsSync(path.join(tree, into, n)))
  if (done.status !== 0 || !names.length || missing.length) {
    const said = (done.error || done.stderr || done.stdout).trim().split('\n').slice(-15).join('\n')
    const why = done.status !== 0 ? said || `it exited ${done.status}` : missing.length ? `it listed ${missing.join(', ')} and drew none` : 'it listed no picture'
    throw new Stop(1, `the screens could not be drawn at ${what} ${commit.slice(0, 12)}, so no reviewer was started:\n${why}`)
  }
  const to = folderOf(dir, commit)
  fs.rmSync(to, { recursive: true, force: true })
  fs.mkdirSync(path.dirname(to), { recursive: true })
  fs.cpSync(path.join(tree, into), to, { recursive: true })
  fs.rmSync(path.join(tree, into), { recursive: true, force: true })
  writeJson(`${to}.json`, { commit, names })
  say(`${what} ${commit.slice(0, 12)}: drawn in ${Math.round((Date.now() - began) / 1000)} s`)
  return names
}

// The pictures of the change at `tip` beside those before it: at `before`, a commit of the build drawn already, else at
// the base. Each name with its file after and before, and whether what is drawn changed, by the pictures' bytes.
export const drawBoth = (root, cfg, story, { tip, base, before = null }) => {
  if (git(['status', '--porcelain', '--untracked-files=no'], { cwd: root })) throw new Stop(2, 'the tree holds changes no commit has: commit them, so the screens drawn are the ones reviewed')
  const dir = recordsOf(root, cfg, story)
  const from = before && drawnAt(dir, before) ? before : base
  const after = draw(dir, cfg, root, tip, 'the change')
  const was = drawnAt(dir, from)?.names || draw(dir, cfg, treeAt(root, cfg, from, { compiled: true }), from, 'the base')
  const at = (commit, name) => path.join(folderOf(dir, commit), name)
  const pictures = [...new Set([...after, ...was])].map((name) => {
    const [a, b] = [after.includes(name) ? at(tip, name) : null, was.includes(name) ? at(from, name) : null]
    return { name, after: a, before: b, same: Boolean(a && b && fs.readFileSync(a).equals(fs.readFileSync(b))) }
  })
  return { tip, from, of: from === base ? 'the base' : 'the change as it was last looked at', pictures }
}

// The pictures as a brief lists them, those that changed first and by their files, those that did not by their folder.
export const pictureLines = (root, drawn) => {
  const rel = (file) => `\`${path.relative(root, file)}\``
  const changed = drawn.pictures.filter((p) => !p.same)
  const same = drawn.pictures.filter((p) => p.same)
  const line = (p) => (!p.before ? `- ${p.name}, new: ${rel(p.after)}` : !p.after ? `- ${p.name}, no longer drawn; before: ${rel(p.before)}` : `- ${p.name}, changed: after ${rel(p.after)}, before ${rel(p.before)}`)
  return [
    `The app's screens over invented stores, one file a state, light and dark, 1440 px wide (\`wide\`) and 760 px (\`narrow\`), drawn at the change (${drawn.tip.slice(0, 12)}) and at ${drawn.of} (${drawn.from.slice(0, 12)}). Read opens each.`,
    '',
    ...(changed.length ? changed.map(line) : ['- none changed.']),
    ...(same.length ? ['', `Drawn the same as before, to open when a judgment needs them: ${same.map((p) => rel(p.after)).join(', ')}.`] : []),
  ]
}

// What the design reviewer judges against: the guide, by its checklist, and the pictures the story was approved by.
export const againstLines = (cfg, design, drawn) => [
  `- The guide: \`${cfg.design.guide}\`. Read it whole; its section "${cfg.design.checklist}" is the checklist you judge each picture by.`,
  design?.pictures?.length
    ? `- The pictures approved for this story on ${design.approved}: ${design.pictures.map((p) => `\`${p}\``).join(', ')}. The change is judged against them.`
    : `- Approved pictures: none${design?.none ? ` ("${design.none}")` : ''}. The pictures of ${drawn.of} are what you judge against, by the guide.`,
]

// What the brief tells the builder of a story with the field, before it writes code.
export const designLine = (cfg, design) =>
  design?.pictures?.length
    ? `design: before you write code, look at ${design.pictures.join(', ')} (approved ${design.approved}) and read ${cfg.design.guide}: the screen is built to them`
    : `design: none: ${design?.none}`
