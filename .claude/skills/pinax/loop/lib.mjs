// lib.mjs: what the build loop's scripts share. Every fact comes from git, the tools and the scripts' own records,
// never from a model's word. Exit statuses, for every step: 0 done, 1 the change failed the step (a verdict),
// 2 refused (out of turn, or a usage error), 3 the loop's own fault (a command it could not start, a crash).
import { spawn, spawnSync } from 'node:child_process'
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { createRequire } from 'node:module'
import { fileURLToPath } from 'node:url'

export const HERE = path.dirname(fileURLToPath(import.meta.url))
const sax = createRequire(import.meta.url)('./vendor/sax.cjs')
// The loop's config, as the file beside this one has it. A risk row whose paths name another key of it (the loop's row:
// `"paths": "loopPaths"`) takes that key's list, so the loop's paths are one list its check, CI's loop job and the
// risk table read alike.
export const config = () => configOf(JSON.parse(fs.readFileSync(path.join(HERE, 'config.json'), 'utf8')))
export const configOf = (cfg) => {
  for (const row of cfg.risk || []) {
    if (typeof row.paths !== 'string') continue
    // A row that reads another key's list names it (`from`): the loop's row passes over the files generated from
    // elsewhere (P54), as the judge does.
    row.from = row.paths
    row.paths = cfg[row.paths] || []
  }
  return cfg
}

// The loop's table of the architecture declaration (declaration.json, beside this file, as the loop that runs has it):
// the glossary, and each context's id, name, crate, paths, ports and the parts of the published language it owns. tools/archcheck
// derives it from docs/design/architecture/architecture.toml and `scripts/dev check` fails when it is stale, so the
// loop keeps no copy of the declaration and no TOML reader of its own (AGENTS.md rule 4, D-005). Null when it cannot
// be read: then no context is reached and no glossary gap is found.
export const declarationTable = () => readJson(path.join(HERE, 'declaration.json'))

export class Stop extends Error {
  constructor(status, message, data = null) {
    super(message)
    this.status = status
    this.data = data
  }
}
export const refuse = (message, data) => {
  throw new Stop(2, message, data)
}
export const fault = (message, data) => {
  throw new Stop(3, message, data)
}

// Git's answers to the questions a step asks, kept until the step's next write: a step asks each once between two of
// its writes (ST105). Kept on the process, not this module, so origin/main's copy and the loop.mjs that loaded it, two
// modules in one process, share them. Any other program run, but gh and the launcher's readers, is a write: it, or what
// it runs, may change what git answers.
const READS = new Set(['grep', 'rev-parse', 'log', 'diff', 'merge-base', 'patch-id', 'ls-tree', 'cat-file', 'show', 'rev-list', 'for-each-ref', 'status', 'ls-files', 'diff-tree', 'diff-index', 'show-ref', 'symbolic-ref', 'name-rev', 'describe', 'var', 'cherry', 'check-ignore'])
const answers = (globalThis[Symbol.for('pinax.loop.git')] ??= new Map())
// A step that waits forgets them before it looks again: another process may have written meanwhile.
export const forget = () => answers.clear()
const readOnly = (argv) => {
  if (argv[0] !== 'git') return false
  const words = argv.slice(1).filter((a) => !a.startsWith('-'))
  // `worktree list` reads; `config <key>` reads a value, `config <key> <value>` (or a flag that edits) writes one.
  if (words[0] === 'worktree') return words[1] === 'list'
  if (words[0] === 'config') return words.length === 2 && !argv.some((a) => /^--(add|unset|replace-all|rename-section|remove-section|edit)/.test(a))
  return READS.has(words[0])
}
// The programs a step runs that change nothing git answers: gh, which acts on GitHub alone, and the launcher's epic
// reader, tests, checks and drawing, which read the checkout and write only their reports. The launcher's cargo is a write:
// the formatter rewrites the tree.
const leavesGit = (argv) => path.basename(argv[0]) === 'gh' || (path.basename(argv[0]) === 'dev' && ['epic', 'test', 'check', 'draw', 'mac-paths'].includes(argv[1]))
// A program run to its end, its argv as given (no shell): its status, its output, and whether it could start at all.
export const run = (argv, { cwd = process.cwd(), input, env, timeout } = {}) => {
  const asked = !env && readOnly(argv) ? `${cwd}\0${argv.join('\0')}\0${input ?? ''}` : null
  if (asked && answers.has(asked)) return answers.get(asked)
  if (!asked && !leavesGit(argv)) answers.clear()
  const done = spawnSync(argv[0], argv.slice(1), {
    cwd,
    input,
    env: env || process.env,
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
    ...(timeout ? { timeout } : {}),
  })
  const out = {
    status: done.error ? null : done.status,
    stdout: done.stdout || '',
    stderr: done.stderr || '',
    error: done.error ? String(done.error.message || done.error) : null,
  }
  if (asked) answers.set(asked, out)
  return out
}

export const git = (args, { cwd = process.cwd(), allow = false, input } = {}) => {
  const done = run(['git', ...args], { cwd, input })
  if (done.status !== 0 && !allow) fault(`git ${args.join(' ')} failed: ${(done.stderr || done.error || '').trim()}`)
  return done.status === 0 ? done.stdout.replace(/\n$/, '') : null
}

// A file's bytes as a commit holds it, a binary one's included; null when the commit holds no such file.
export const blobAt = (root, rev, rel) => {
  const asked = `${root}\0blob\0${rev}:${rel}`
  if (answers.has(asked)) return answers.get(asked)
  const done = spawnSync('git', ['show', `${rev}:${rel}`], { cwd: root, maxBuffer: 256 * 1024 * 1024 })
  const out = done.status === 0 && !done.error ? done.stdout : null
  answers.set(asked, out)
  return out
}

// A git blob's id of the bytes given, as git hashes them.
export const blobId = (bytes) => crypto.createHash('sha1').update(`blob ${bytes.length}\0`).update(bytes).digest('hex')
// The bytes of each object named (`<id>`, or `<commit>:<path>`), in order, from one `git cat-file --batch`, which answers
// each name in turn with "<oid> blob <size>\n<bytes>\n", or "<name> missing\n".
export const blobsOf = (root, names) => {
  if (!names.length) return []
  const batch = spawnSync('git', ['cat-file', '--batch'], { cwd: root, input: names.map((n) => `${n}\n`).join(''), maxBuffer: 256 * 1024 * 1024 })
  if (batch.error || batch.status !== 0) fault(`git cat-file --batch failed: ${batch.error || batch.stderr}`)
  let at = 0
  return names.map((name) => {
    const eol = batch.stdout.indexOf(10, at)
    const header = eol < 0 ? '' : batch.stdout.toString('utf8', at, eol)
    const size = Number(/^[0-9a-f]+ blob (\d+)$/.exec(header)?.[1] ?? NaN)
    if (Number.isNaN(size) || eol + 1 + size > batch.stdout.length) fault(`cannot read ${name}: ${header || 'no answer'}`)
    at = eol + 1 + size + 1
    return batch.stdout.subarray(eol + 1, eol + 1 + size)
  })
}

export const top = (cwd = process.cwd()) => {
  const root = git(['rev-parse', '--show-toplevel'], { cwd, allow: true })
  if (!root) refuse(`${cwd} is not in a git work tree: run the loop from the worktree that builds the story`)
  return root
}

// The loop that runs: its source (origin/main, or the branch when PINAX_LOOP=branch asked for it), the commit it
// was taken from, and a digest of its files, which every record names.
export const loopInfo = () => {
  const hash = crypto.createHash('sha256')
  for (const name of fs.readdirSync(HERE).sort()) {
    const file = path.join(HERE, name)
    if (!fs.statSync(file).isFile()) continue
    hash.update(`${name}\0`)
    hash.update(fs.readFileSync(file))
    hash.update('\0')
  }
  return {
    source: process.env.LOOP_SOURCE || 'branch',
    commit: process.env.LOOP_COMMIT || null,
    digest: hash.digest('hex'),
  }
}

// A glob over repository paths: ** any depth, * within one segment, ? one character.
const globCache = new Map()
export const globRe = (glob) => {
  if (!globCache.has(glob)) {
    let re = ''
    for (let i = 0; i < glob.length; i++) {
      const c = glob[i]
      if (c === '*' && glob[i + 1] === '*') {
        if (glob[i + 2] === '/') {
          re += '(?:.*/)?'
          i += 2
        } else {
          re += '.*'
          i += 1
        }
      } else if (c === '*') re += '[^/]*'
      else if (c === '?') re += '[^/]'
      else re += c.replace(/[.+^${}()|[\]\\]/g, '\\$&')
    }
    globCache.set(glob, new RegExp(`^${re}$`))
  }
  return globCache.get(glob)
}
export const matches = (globs, file) => globs.some((g) => globRe(g).test(file))
// A document (the config's `documents`): a file whose change no build, test, flake or loop test reads, so a change of
// documents alone runs only the checks that read them. A loop path never is one, whatever the globs say.
export const isDocument = (cfg, file) => matches(cfg.documents || [], file) && !matches(cfg.loopPaths || [], file)
// One of the loop's own files (the config's `loopOwn`): a file no Rust phase reads, so a change of these alone runs the
// loop's tests and the checks that read documents. A file generated from elsewhere never is one, whatever the globs say.
export const isLoopOwn = (cfg, file) => matches(cfg.loopOwn || [], file) && !matches(cfg.generated || [], file)
// The class of a change, by the files it touches: `documents` alone, the loop's own files (`loop`) alone, or `all`,
// every check; a change of no file is `all`, nothing skipped on a guess.
export const classOf = (cfg, files) =>
  !files.length ? 'all' : files.every((f) => isDocument(cfg, f)) ? 'documents' : files.every((f) => isLoopOwn(cfg, f)) ? 'loop' : 'all'
// The class of the change a head holds: the net change of the story squashed onto its base as one commit, as CI's own step
// reads the pull request's; a file edited and restored on the way is none of it. Without the head, the files `mine` touched.
export const classAt = (root, cfg, sha, mine) => {
  const net = /^[0-9a-f]{40}$/.test(String(sha)) ? git(['diff', '--no-renames', '--name-only', '-z', `${sha}^1`, sha], { cwd: root, allow: true }) : null
  const files = net !== null ? net.split('\0').filter(Boolean) : mine.flatMap((c) => c.files.map((f) => f.path))
  return classOf(cfg, [...new Set(files)])
}
// What each class is, in words.
export const CLASS_WORDS = { documents: 'documents alone', loop: "the loop's own files alone", all: 'every check' }

export const readJson = (file, fallback = null) => {
  try {
    return JSON.parse(fs.readFileSync(file, 'utf8'))
  } catch {
    return fallback
  }
}
export const writeJson = (file, data) => {
  fs.mkdirSync(path.dirname(file), { recursive: true })
  fs.writeFileSync(file, `${JSON.stringify(data, null, 2)}\n`)
}
export const readLines = (file) => {
  let text
  try {
    text = fs.readFileSync(file, 'utf8')
  } catch {
    return []
  }
  const out = []
  for (const line of text.split('\n')) {
    if (!line.trim()) continue
    try {
      out.push(JSON.parse(line))
    } catch {
      // A line cut short (a session still writing) is no record.
    }
  }
  return out
}
// When a record is written, to the millisecond, and never the same or earlier than the last stamp this process gave:
// the loop's records are read in the order they were written, two in the same second among them.
let lastStamp = 0
export const now = () => {
  lastStamp = Math.max(Date.now(), lastStamp + 1)
  return new Date(lastStamp).toISOString()
}
// Records oldest first by their `at`, read as times; a record with no time sorts last.
const timeOf = (r) => {
  const t = Date.parse(r && r.at)
  return Number.isFinite(t) ? t : Infinity
}
export const byTime = (a, b) => {
  const [x, y] = [timeOf(a), timeOf(b)]
  return x === y ? 0 : x < y ? -1 : 1
}

// The branch against its base: the base's commit, where the branch left it, and each commit since, oldest first,
// with its Story: trailer, its tree and the paths it changed (D for a deletion). Once the change has landed and the
// base was fetched, HEAD is in the base: where the branch left it is then the base its push's record names,
// so the change's commits, and its report, are the same after the landing as before it (a push to the base before
// D-026, or by hand; a pull request's merge leaves HEAD at the base, and its report reads its commits from land.json):
// the record is push.json, which `push` writes. A brief written since that record starts the next story: the landed
// change is history, and the base is where HEAD is. Given the story asking, one with no brief of its own yet (its brief
// being written) is the next story already: another story's push record is not its base. A story whose pushed head
// went red in CI is not history: its fix is built on that head, HEAD ahead of the base, and the change is the story's
// whole one, told from the base its push left, so its red proof, its gate and its reviews stand for it (AC93), until its
// run has a report (stopped or landed) or a later CI run passed at a commit holding its red head: the red is then past,
// and claims none of the commits after it (ST80).
export const base = (root, cfg, story = null) => {
  const tip = git(['rev-parse', '--verify', '-q', `${cfg.base}^{commit}`], { cwd: root, allow: true })
  if (!tip) refuse(`no ${cfg.base} here: fetch it (git fetch origin) before the loop runs`)
  const from = git(['merge-base', 'HEAD', tip], { cwd: root })
  const at = head(root)
  const folders = listDirs(allRecords(root, cfg)).map((d) => path.join(allRecords(root, cfg), d))
  const mtime = (file) => (fs.existsSync(file) ? fs.statSync(file).mtimeMs : -Infinity)
  const lastBrief = Math.max(-Infinity, ...folders.map((d) => mtime(path.join(d, 'brief.json'))))
  const fresh = story && !fs.existsSync(path.join(recordsOf(root, cfg, story), 'brief.json'))
  for (const dir of folders) {
    if (fresh && path.basename(dir) !== story) continue
    const file = path.join(dir, 'push.json')
    const pull = readJson(file)
    if (!pull?.base || lastBrief > mtime(file)) continue
    if (from === at ? pull.head === at : redHeadsOf(dir).includes(pull.head) && isAncestor(root, pull.head, at) && !redPast(root, folders, dir, pull.head)) return pull.base
  }
  return from
}
// Whether a story's red head is past: its run has a report, or a CI run another folder recorded passed at a commit that
// holds it. Its own CI passing at its fix is no such run: the fix is still its change (AC93).
const redPast = (root, folders, dir, red) => {
  if (fs.existsSync(path.join(dir, 'report.json'))) return true
  return folders.some((d) => {
    if (d === dir) return false
    const ci = readJson(path.join(d, 'ci.json'))
    return ci?.ok === true && /^[0-9a-f]{40}$/.test(String(ci.head)) && ci.head !== red && isAncestor(root, red, ci.head)
  })
}
const isAncestor = (root, a, b) => run(['git', 'merge-base', '--is-ancestor', a, b], { cwd: root }).status === 0
// The heads of a story CI ran red on, as its ci step recorded them: each earlier one it kept, and the one it follows
// when that went red. Empty before CI.
export const redHeadsOf = (dir) => {
  const ci = readJson(path.join(dir, 'ci.json'))
  if (!ci?.head) return []
  return [...new Set([...(ci.red || []), ...(ci.ok === false ? [ci.head] : [])])]
}
// The newest red head of the story among its commits `list` that HEAD (`tip`) has moved past: the commits after it are
// the fix of that red run. A red head no longer in `list` (a pull request's head stays off the base, so a rebase onto a
// base another lane moved rewrites it, D-026) is found, given `root`, by its own patch-id, as a review is (AC95). Null
// when none.
export const redHeadIn = (dir, list, tip, root = null) => {
  const reds = redHeadsOf(dir)
  // A commit of the list as HEAD holds it: itself, or for the last of the commits push squashed, the squash (D-030).
  const held = (c) => c.stands_for || c.sha
  const own = [...list].reverse().find((c) => reds.includes(held(c)) && held(c) !== tip)
  if (own || !root || !reds.length) return own ? held(own) : null
  const patches = new Set(reds.map((r) => commitPatch(root, r)).filter(Boolean))
  const moved = [...list].reverse().find((c) => held(c) !== tip && patches.has(commitPatch(root, held(c))))
  return moved ? held(moved) : null
}
export const head = (root) => git(['rev-parse', 'HEAD'], { cwd: root })

// The base fetched from its remote (the config's base, `<remote>/<branch>`), so a push made elsewhere is known with no
// fetch by hand. A fetch that fails (the remote out of reach) leaves the base as it was. Whether the remote answered.
export const fetchBase = (root, cfg) => {
  const [remote, ...rest] = String(cfg.base).split('/')
  const branch = rest.join('/')
  if (!remote || !branch) return false
  const done = run(['git', 'fetch', '--quiet', remote, `+refs/heads/${branch}:refs/remotes/${remote}/${branch}`], {
    cwd: root,
    env: { ...process.env, GIT_TERMINAL_PROMPT: '0' },
    timeout: 120000,
  })
  return done.status === 0
}
const inBase = (root, cfg, sha) => run(['git', 'merge-base', '--is-ancestor', sha, cfg.base], { cwd: root }).status === 0
// Whether `tip` has landed, the base fetched first: the answer is what the base holds.
export const landed = (root, cfg, tip) => {
  fetchBase(root, cfg)
  return inBase(root, cfg, tip)
}

// A change's identity through a rebase: the patch-id (`git patch-id --stable`) of what a diff, a commit or a range of
// commits changes, which a rebase that leaves the change as it was keeps while every commit id and tree changes. Null
// for an empty diff, or one git cannot give.
const patchIds = new Map()
const patchIdOf = (root, text) => {
  if (!text) return null
  const done = run(['git', 'patch-id', '--stable'], { cwd: root, input: text })
  return done.status === 0 ? done.stdout.trim().split(/\s+/)[0] || null : null
}
export const patchOf = (root, from, to) => {
  if (!from || !to) return null
  const key = `${root}\0${from}..${to}`
  if (!patchIds.has(key)) {
    const diff = run(['git', 'diff', '--no-color', '--no-ext-diff', '--full-index', from, to], { cwd: root })
    patchIds.set(key, diff.status === 0 ? patchIdOf(root, diff.stdout) : null)
  }
  return patchIds.get(key)
}
// What `sha` changes from where it left `from`'s line: `from` when it holds it, else their merge-base. The commits a
// push squashed stay on the base they were built on (D-030), and a base that moved since never comes into their patch.
export const ownPatch = (root, from, sha) => {
  if (!from || !sha) return null
  const left = run(['git', 'merge-base', '--is-ancestor', from, sha], { cwd: root }).status === 0 ? from : git(['merge-base', from, sha], { cwd: root, allow: true })
  return patchOf(root, left, sha)
}
// Whether `sha` is what a rebase onto a base that moved made of `old`, a commit HEAD's line no longer holds, whatever it
// did to the patch: the author, the author's date and the subject, which a rebase keeps, are the same, and the two
// left the base at different commits. One amended where it stands left it at the same, and is another commit; so is one
// a hand changed before or after that rebase, as HEAD's own log says.
export const rebasedFrom = (root, old, sha) => {
  if (!old || !sha || old === sha) return false
  const said = (rev) => git(['log', '-1', '--format=%an%x1f%ae%x1f%at%x1f%s', rev], { cwd: root, allow: true })
  const left = (rev) => git(['merge-base', config().base, rev], { cwd: root, allow: true })
  const was = said(old)
  return Boolean(was) && was === said(sha) && Boolean(left(old)) && left(old) !== left(sha) && !rewritten(root, old, was)
}
// Whether, since HEAD last held `old`, a commit of the same author, date and subject was amended, or another melted into
// it, to another patch: HEAD's log names each such act, and the entry before it the commit it was made of.
const rewritten = (root, old, was) => {
  const log = (git(['log', '-g', '--format=%H%x1e%gs%x1e%an%x1f%ae%x1f%at%x1f%s', 'HEAD'], { cwd: root, allow: true }) || '').split('\n').map((l) => l.split('\x1e'))
  const at = log.findIndex(([sha]) => sha === old)
  return log.slice(0, at < 0 ? log.length : at).some(([sha, act, id], i) => id === was && /^(?:commit \(amend\)|rebase \((?:fixup|squash)\))/.test(act) && commitPatch(root, sha) !== commitPatch(root, log[i + 1]?.[0]))
}
// Whether a record made at one head (a review's, a red proof's: its `head` or `commit`, its `base`, its `patch` when it
// kept one) is of the change `from..sha` is now: the same head, or the same patch-id from its base. A proof or a review
// stands through a rebase, one that changed the patch included, which the closing reviewer reads; the gate, keyed by its
// tree, runs again on the new head.
export const sameChange = (root, from, record, sha) => {
  const at = record?.head || record?.commit
  if (!at) return false
  if (at === sha) return true
  if (record.tree && record.tree === treeOf(root, sha)) return true
  const theirs = record.patch || patchOf(root, record.base, at)
  return (Boolean(theirs) && theirs === ownPatch(root, from, sha)) || rebasedFrom(root, at, sha)
}

// Where `sha`'s change is in the base, the base fetched by the caller: `sha` itself when the base holds it; else, when
// `git cherry` finds every commit of it in the base under another id (the same patches, rebased or pushed some other
// way), the base's commit with `sha`'s own patch-id. Null while any of it is not there.
export const landedAs = (root, cfg, sha) => {
  if (inBase(root, cfg, sha)) return sha
  const cherry = git(['cherry', cfg.base, sha], { cwd: root, allow: true })
  const lines = (cherry || '').split('\n').filter(Boolean)
  if (!lines.length || lines.some((l) => !l.startsWith('-'))) return null
  const show = run(['git', 'show', '--no-color', '--no-ext-diff', '--full-index', '--format=', sha], { cwd: root })
  const want = show.status === 0 ? patchIdOf(root, show.stdout) : null
  const from = git(['merge-base', sha, cfg.base], { cwd: root, allow: true })
  if (!want || !from) return null
  const log = run(['git', 'log', '-p', '--no-color', '--no-ext-diff', '--full-index', `${from}..${cfg.base}`], { cwd: root })
  const ids = run(['git', 'patch-id', '--stable'], { cwd: root, input: log.stdout })
  for (const line of ids.stdout.split('\n')) {
    const [id, commit] = line.trim().split(/\s+/)
    if (id === want && commit) return commit
  }
  return null
}

// Where a story's change landed, once it is in the base: the newest head it gated that the base holds, as it is or as
// the same patches (pushed by the loop, by hand, or rebased first: P11), its push record when that names it; else its
// push record, when its head is there. A fix after a red CI run is gated after the head that went red, so the landing
// follows the fix (AC93). Null while it is not pushed or not landed. A landed story is history: `next` points at the
// next ready story, never at building it again.
// A story whose pull request the loop merged (`land`, its land.json) landed by that merge: its head is the one CI's
// checks were followed for, the local head the pull request's squashed commit was made from.
export const landing = (root, cfg, story) => {
  const dir = recordsOf(root, cfg, story)
  const pushed = readJson(path.join(dir, 'push.json'))
  const merged = readJson(path.join(dir, 'land.json'))
  if (merged?.merge && merged.head) {
    fetchBase(root, cfg)
    if (inBase(root, cfg, merged.merge)) return { ...merged, by: 'pull request' }
  }
  const outside = mergedOutside(root, cfg, pushed)
  if (outside) return outside
  const gated = gatesOf(dir).filter((g) => g.ok).reverse()
  if (!gated.length && !pushed?.head) return null
  fetchBase(root, cfg)
  for (const g of gated) {
    const at = landedAs(root, cfg, g.commit)
    if (at) return pushed?.head === at ? pushed : { head: at, base: null, by: 'hand', built: g.commit }
  }
  return pushed?.head && inBase(root, cfg, pushed.head) ? pushed : null
}
// A story's pull request merged outside the loop (on GitHub, by hand): its pushed head, or GitHub's rebase of it (the
// same patch), brought onto the base, fetched first, by a merge commit, as a pull request merges (D-026); a commit on the
// base's own first-parent line was pushed there by hand, which the gated landing reads. The record names the head the
// base holds (`squash`), the merge and how it landed. Null otherwise.
export const mergedOutside = (root, cfg, pushed) => {
  if (!pushed?.pr || !/^[0-9a-f]{40}$/.test(String(pushed.pr_head))) return null
  fetchBase(root, cfg)
  const there = landedAs(root, cfg, pushed.pr_head)
  if (!there) return null
  const after = (git(['rev-list', '--first-parent', '--ancestry-path', `${there}..${cfg.base}`], { cwd: root, allow: true }) || '').split('\n').filter(Boolean)
  const merge = after[after.length - 1]
  const side = merge && git(['rev-parse', '--verify', '-q', `${merge}^2`], { cwd: root, allow: true })
  if (!side || run(['git', 'merge-base', '--is-ancestor', there, side], { cwd: root }).status !== 0) return null
  return { ...pushed, squash: there, merge, by: 'outside the loop' }
}
// The patch-id of what one commit changes: its identity through a rebase that leaves it as it was.
export const commitPatch = (root, sha) => patchOf(root, `${sha}^`, sha)
// The commit among `list` (the story's commits since the base) that holds a finding's fix now: the one its answer
// named, or, after a rebase, the one with its patch-id (AC95) or the one the rebase made of it. Null when the branch
// holds it no way: the answer is stale.
export const fixNow = (root, list, answer) => {
  if (!answer?.fixed) return null
  if (list.some((c) => c.sha === answer.fixed)) return answer.fixed
  const want = answer.patch || commitPatch(root, answer.fixed)
  return ((want && list.find((c) => commitPatch(root, c.sha) === want)) || list.find((c) => rebasedFrom(root, answer.fixed, c.sha)))?.sha || null
}
// A commit's trailers, as git reads them: its Story: (the story it builds, its last) and its Fixes-story: (the stories
// whose landed code it fixes), each a log format of its own.
export const TRAILERS = '%(trailers:key=Story,valueonly,separator=%x2C)%x1f%(trailers:key=Fixes-story,valueonly,separator=%x2C)'
const idsOf = (values) => [...new Set(String(values || '').split(',').map((v) => v.trim()).filter(Boolean))]
// The story a commit builds, by its last Story: trailer; null with none.
export const storyOf = (root, rev) => idsOf(git(['log', '-1', '--format=%(trailers:key=Story,valueonly,separator=%x2C)', rev], { cwd: root, allow: true })).pop() ?? null
// The commits of `range` (newest first, as git log gives them) whose Story: trailer names the story, read by git's own
// trailer parser as every other reader of a trailer here: a Story: line outside the trailer block names none.
export const storyCommits = (root, story, range) =>
  (git(['log', '--format=%H%x1f%(trailers:key=Story,valueonly,separator=%x2C)', range], { cwd: root, allow: true }) || '')
    .split('\n')
    .filter(Boolean)
    .map((l) => l.split('\x1f'))
    .filter(([, ids]) => idsOf(ids).includes(story))
    .map(([sha]) => sha)
// Why a report is in a shape no reader takes any more, or null when it is in today's (EP16's AC109): one from before
// D-012 (its story an E id, its epic an S id), the kind or the span is named with this and passed over, never mapped.
export const oldShape = (r) => {
  const epic = r.epic === undefined || r.epic === null || (typeof r.epic === 'string' && /^EP\d+$/.test(r.epic))
  if (typeof r.story !== 'string' || /^E\d+$/.test(r.story) || !epic) return 'its story and its epic in the words from before D-012'
  if (!r.kind) return 'no kind: written before a report said what its run was'
  // A published report names its run and no time of it (D-037).
  if (!r.run && (!r.span?.start || !r.span?.end)) return 'no span: written before the span (P32)'
  return null
}
// The commits of from..`to` (HEAD unless given: a landed story's report reads its own commits, which its pull request
// squashed, from its land record), oldest first.
export const commits = (root, from, to = 'HEAD') => {
  const out = git(['log', '--reverse', `--format=%x1e%H%x1f%T%x1f%B%x1f${TRAILERS}%x1f`, '--name-status', '--no-renames', `${from}..${to}`], {
    cwd: root,
  })
  return out
    .split('\x1e')
    .filter((s) => s.trim())
    .map((chunk) => {
      const [sha, tree, body, story, fixes, rest] = chunk.split('\x1f')
      const trailer = idsOf(story).pop() ?? null
      const files = (rest || '')
        .split('\n')
        .map((l) => l.trim())
        .filter(Boolean)
        .map((l) => {
          const [status, ...p] = l.split('\t')
          return { status: status[0], path: p.join('\t') }
        })
      const out = { sha: sha.trim(), tree, subject: body.split('\n')[0], story: trailer, fixes: idsOf(fixes), files }
      // A Story: line git does not read as a trailer (not in the message's last paragraph): named, so a refusal says why.
      const stray = trailer ? null : /^Story:[ \t]*(\S+)/m.exec(body)
      if (stray) out.stray = stray[1]
      // A commit of tests that also adds packages to the lock (P26): named so, the tests commit it may be.
      if (addsOnly(root, out)) out.lock_adds = true
      return out
    })
}
// The manifests a tests commit may hold beside its tests (P26): the lock file, the root manifest and a test crate's.
const MANIFEST = /(^|\/)Cargo\.(toml|lock)$/
// The packages of a lock file from outside the workspace (those with a `source`), each `name version source`.
const sourced = (text) =>
  new Set(
    String(text || '')
      .split(/^\[\[package\]\]$/m)
      .slice(1)
      .map((t) => [t.match(/^name = "([^"]+)"$/m)?.[1], t.match(/^version = "([^"]+)"$/m)?.[1], t.match(/^source = "([^"]+)"$/m)?.[1]])
      .filter(([name, , source]) => name && source)
      .map((x) => x.join(' ')),
  )
// Whether a commit holds tests and, beside them, only manifests that add packages the tests alone use (P26): the lock
// file keeps every package it held, at its version and source, and adds others; the root manifest only adds entries to
// [workspace.dependencies] that no manifest outside the test paths names; a manifest under the test paths may change.
// Then the product code red runs against builds with the same dependencies as before. Read with patterns, since the loop
// vendors no TOML reader and these files are cargo's own forms.
const addsOnly = (root, c) => {
  if (!c.files.some((f) => MANIFEST.test(f.path))) return false
  const cfg = config()
  const tests = new RegExp(cfg.testPaths)
  const others = c.files.filter((f) => !tests.test(f.path))
  if (!others.length || !others.every((f) => MANIFEST.test(f.path) && f.status !== 'D')) return false
  for (const f of others) {
    if (f.path === (cfg.dependencies?.lock || 'Cargo.lock')) {
      const before = sourced(blobAt(root, `${c.sha}^`, f.path)?.toString('utf8'))
      const after = sourced(blobAt(root, c.sha, f.path)?.toString('utf8'))
      if (![...before].every((p) => after.has(p))) return false
    } else if (f.path === 'Cargo.toml') {
      const diff = git(['diff', '-U0', '--no-color', `${c.sha}^`, c.sha, '--', f.path], { cwd: root, allow: true }) || ''
      const changed = diff.split('\n').filter((l) => /^[-+]/.test(l) && !/^(---|\+\+\+) /.test(l))
      if (changed.some((l) => l.startsWith('-'))) return false
      const text = blobAt(root, c.sha, f.path)?.toString('utf8') || ''
      const section = text.split(/^(?=\[)/m).find((t) => /^\[workspace\.dependencies\]/.test(t)) || ''
      for (const line of changed.map((l) => l.slice(1)).filter((l) => l.trim() && !l.trim().startsWith('#'))) {
        if (!section.split('\n').includes(line)) return false
        const name = line.match(/^\s*([A-Za-z0-9_-]+)\s*=/)?.[1]
        if (!name) return false
        const users = (git(['grep', '-l', '-E', `^\\s*${name}\\s*(\\.workspace|=\\s*\\{[^}]*workspace\\s*=\\s*true)`, c.sha, '--', '*Cargo.toml'], { cwd: root, allow: true }) || '')
          .split('\n')
          .filter(Boolean)
          .map((l) => l.replace(`${c.sha}:`, ''))
        if (users.some((u) => !tests.test(u))) return false
      }
    } else if (!tests.test(f.path)) return false
  }
  return true
}
// Whether a commit holds tests alone: test paths, or tests with manifests that only add what they use (P26).
export const testsAlone = (cfg, c) => c.files.every((f) => new RegExp(cfg.testPaths).test(f.path)) || c.lock_adds === true
// The paths of a commit that are neither tests nor, in a tests commit that adds packages, its manifests.
export const strayPaths = (cfg, c) => c.files.filter((f) => !new RegExp(cfg.testPaths).test(f.path) && !(c.lock_adds && MANIFEST.test(f.path))).map((f) => f.path)
export const dirty = (root) =>
  git(['status', '--porcelain', '--untracked-files=all'], { cwd: root })
    .split('\n')
    .filter(Boolean)
    .map((l) => l.slice(3))

// The records of a story, in the worktree's records folder (git ignores it).
export const recordsOf = (root, cfg, story) => path.join(root, cfg.records, story)
export const allRecords = (root, cfg) => path.join(root, cfg.records)
// The reviewers that run, each `review run` noting its own in a story's records while it does (a file a process, since
// send starts several): its event is written only once it ended, and a gate writes the briefs of reviewers nobody
// started. One whose process is gone was cut short, and runs no more.
export const reviewingFile = (dir, pid = process.pid) => path.join(dir, `reviewing-${pid}.json`)
export const alive = (pid) => {
  try {
    process.kill(pid, 0)
    return true
  } catch (e) {
    return e.code === 'EPERM'
  }
}
export const reviewing = (dir) => {
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => /^reviewing(-\d+)?\.json$/.test(n))
  } catch {}
  return names.map((n) => readJson(path.join(dir, n), {})).filter((x) => x?.pid && alive(x.pid)).flatMap((x) => x.kinds || ['a reviewer'])
}
export const reviewRuns = (dir) => reviewing(dir).length > 0
// A run's brief record; `fallback` when it has none.
export const readBrief = (dir, fallback = null) => readJson(path.join(dir, 'brief.json'), fallback)
// The clone's shared git directory, where the loop keeps what every worktree shares and outlives any of them: each retro
// held here, and a copy of every run's report (P10), which records.mjs shares with every other clone.
export const sharedDir = (root) => path.join(git(['rev-parse', '--path-format=absolute', '--git-common-dir'], { cwd: root }), 'pinax-loop')

// A change to the specs alone: commits since the base, every path they change an epic or a docs page (the config's
// specPaths). It goes out with no story, under records of its own named after its first commit's patch-id, so a rebase
// that leaves it as it was keeps them (P11); `others` are the paths that keep a change off that path.
export const SPEC = 'spec-'
export const isSpec = (story) => String(story).startsWith(SPEC)
// What a run is: a feat build of a story, or a change to the specs alone (a retro's proposals, an epic edit). A landed
// story is a feat run that landed: health, the tally's builds and the retro's rhythm count those alone, never a stopped
// run or a specs-only one.
export const runKind = (r) => r.kind
export const landedStory = (r) => r.status === 'landed' && runKind(r) === 'feat'
export const specChange = (root, cfg) => specChangeOf(root, cfg, changeOf(root, cfg, base(root, cfg)))
// The change to the specs alone that `mine`, a list of commits, makes; null with none.
export const specChangeOf = (root, cfg, mine) => {
  if (!mine.length) return null
  const paths = [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))].sort()
  const others = paths.filter((p) => !matches(cfg.specPaths || [], p))
  const first = mine[0].sha
  const id = patchOf(root, `${first}^`, first) || first
  return { id: `${SPEC}${id.slice(0, 12)}`, commits: mine, paths, others }
}

// Why a branch's commits name no story when one holds a Story: line git does not read as a trailer; '' with none.
const strayNote = (commits) => {
  const strays = commits.filter((c) => c.stray)
  if (!strays.length) return ''
  const named = strays.map((c) => `${c.sha.slice(0, 12)} holds "Story: ${c.stray}"`).join(', ')
  return (
    `; ${named}, which git does not read as a trailer: a trailer sits in the commit's last paragraph, beside the attribution lines, ` +
    'so put it there (`git commit --amend --trailer "Story: <id>"` for the last commit)'
  )
}
// The story the branch builds: a change to the specs alone, by its paths; else the Story: trailer of its last commit
// since the base that has one, else, before any commit, a change to the specs alone gated at HEAD since the latest
// brief (pushed by hand, so no push record names its base), else the story of the latest brief in the records. Commits
// with no story that touch more than the specs are refused, their paths named, whatever brief the records still hold.
export const currentStory = (root, cfg, given) => {
  if (given) return given
  const spec = specChange(root, cfg)
  if (spec && !spec.others.length) return spec.id
  const trailed = (spec ? spec.commits : []).filter((c) => c.story)
  if (trailed.length) return trailed[trailed.length - 1].story
  const mtime = (f) => fs.statSync(f).mtimeMs
  const briefs = listDirs(allRecords(root, cfg))
    .map((d) => path.join(allRecords(root, cfg), d, 'brief.json'))
    .filter((f) => fs.existsSync(f))
    .sort((a, b) => mtime(a) - mtime(b))
  if (!spec) {
    const at = head(root)
    const lastBrief = briefs.length ? mtime(briefs[briefs.length - 1]) : -Infinity
    const gated = listDirs(allRecords(root, cfg))
      .filter(isSpec)
      .map((d) => recordFile(path.join(allRecords(root, cfg), d), 'gate', root, at))
      .filter((f) => fs.existsSync(f) && mtime(f) >= lastBrief)
      .sort((a, b) => mtime(a) - mtime(b))
    if (gated.length) return path.basename(path.dirname(gated[gated.length - 1]))
  }
  // A story whose pull request merged since the latest brief, HEAD at or past its merge: the checkout was reset to the
  // base, so no commit of it is left to name it, a change to the specs alone among them.
  if (!spec) {
    const lastBrief = briefs.length ? mtime(briefs[briefs.length - 1]) : -Infinity
    const merged = listDirs(allRecords(root, cfg))
      .map((d) => path.join(allRecords(root, cfg), d, 'land.json'))
      .filter((f) => fs.existsSync(f) && mtime(f) >= lastBrief)
      .sort((a, b) => mtime(a) - mtime(b))
      .reverse()
      .find((f) => {
        const merge = readJson(f)?.merge
        return /^[0-9a-f]{40}$/.test(String(merge)) && isAncestor(root, merge, 'HEAD')
      })
    if (merged) return path.basename(path.dirname(merged))
  }
  if (briefs.length && !spec) return path.basename(path.dirname(briefs[briefs.length - 1]))
  if (spec) {
    refuse(
      `no story, and no change to the specs alone: ${spec.others.join(', ')} ${spec.others.length > 1 ? 'are' : 'is'} ` +
        `beyond the epics and docs a change with no story may touch: brief its story, or send the specs on their own${strayNote(spec.commits)}`,
    )
  }
  refuse('no story: run brief <epic> <story> first')
}
export const listDirs = (dir) => {
  try {
    return fs
      .readdirSync(dir, { withFileTypes: true })
      .filter((e) => e.isDirectory())
      .map((e) => e.name)
  } catch {
    return []
  }
}

// One line per run of a step in the story's events, which the report reads: when it ran, how it ended, the session.
export const event = (root, cfg, story, step, fields) => {
  const file = path.join(recordsOf(root, cfg, story), 'events.jsonl')
  fs.mkdirSync(path.dirname(file), { recursive: true })
  const entry = { step, ...fields, session: process.env.CLAUDE_CODE_SESSION_ID || null, loop: loopInfo() }
  fs.appendFileSync(file, `${JSON.stringify(entry)}\n`)
}

// The launcher, run with the arguments the config names; a launcher that cannot run (it is missing, or it exits 126
// or 127, as one that cannot reach Docker does) is the loop's own fault.
export const launch = (root, cfg, args) => {
  const done = run([path.join(root, cfg.launcher), ...args], { cwd: root })
  if (done.status === null || done.status === 126 || done.status === 127) {
    fault(`the launcher could not run \`${args.join(' ')}\`: ${(done.error || done.stderr).trim().slice(-500)}`)
  }
  return done
}

// The failures in the JUnit reports a run of the checks left in a folder (the config's checkReports.dir), written
// since `since` (milliseconds): each failed check, named by its report's file, with the first lines of what it found,
// each its own line, read with a real XML parser. A failure the tool reported says where (its testcase's file or class) and what (its
// name, a test's) before its text; one the runner wrote for the whole check (its classname the check's id) is its text
// alone.
// `checks` are the conformance checks' names: a test's output that holds one's own line (`<check>: …`) has that line
// beside the test's name, since it says what to fix and the assertion does not.
export const junitFailures = (dir, since = 0, { lines = 12, checks = [] } = {}) => {
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => n.endsWith('.xml'))
  } catch {
    return []
  }
  const out = []
  const own = checks.length ? new RegExp(`^\\s*(?:check\\.d/)?(?:${checks.join('|')}): `) : null
  for (const name of names.sort()) {
    const file = path.join(dir, name)
    if (fs.statSync(file).mtimeMs + 1000 < since) continue
    const check = name.replace(/\.xml$/, '')
    const found = []
    let testcase = null
    let inside = null
    const parser = sax.parser(true)
    parser.onopentag = ({ name: tag, attributes }) => {
      if (tag === 'testcase') testcase = attributes
      if (tag === 'failure' || tag === 'error') {
        const where = (testcase && (testcase.file || testcase.classname)) || ''
        const own = !where || where === check
        inside = { text: '', message: attributes.message || '', head: own ? '' : `${where}: ${testcase?.name || ''}` }
        found.push(inside)
      }
    }
    parser.ontext = parser.oncdata = (text) => {
      if (inside) inside.text += text
    }
    parser.onclosetag = (tag) => {
      if (tag === 'failure' || tag === 'error') inside = null
      if (tag === 'testcase') testcase = null
    }
    try {
      parser.write(fs.readFileSync(file, 'utf8')).close()
    } catch {
      out.push({ check, findings: [`its report ${name} could not be read`], more: 0 })
      continue
    }
    if (!found.length) continue
    const bodies = found.map((f) => ({ head: f.head, body: (f.text.trim() || f.message).split('\n').map((l) => l.trimEnd()).filter((l) => l.trim()) }))
    const loose = bodies.filter((f) => !f.head).flatMap((f) => f.body)
    // Every test that failed is named, however many.
    const tests = bodies
      .filter((f) => f.head)
      .map(({ head, body }) => `${head}: ${[...new Set([...body.slice(0, 3), ...(own ? body.filter((l) => own.test(l)).slice(0, 3) : [])].map((l) => l.trim()))].join(' | ')}`)
    out.push({ check, findings: [...tests, ...loose.slice(0, lines)], more: Math.max(0, loose.length - lines) })
  }
  return out
}
export const saidOf = (failures) => failures.flatMap((f) => [...f.findings.map((x) => `${f.check} failed: ${x}`), ...(f.more ? [`${f.check} failed: and ${f.more} more lines`] : [])])

// The size of base..HEAD (or ..`to`): hand-written lines of code and of tests, added and changed, and the lines
// deleted, each path the config skips left out (the loop's own scripts and tests are measured). Its one number is
// `lines`, code and tests together; no line count refuses or flags a story, whose size is what it risks and holds
// (EP16's AC9). A story that reshapes the tests alone has its test lines measured as its code.
export const measure = (root, cfg, from, size, { testsOnly: only = false, to = 'HEAD' } = {}) => {
  const tests = new RegExp(cfg.measure.tests)
  const skip = new RegExp(cfg.measure.skip)
  const out = { code: 0, tests: 0, deleted: 0, skipped: 0 }
  const numstat = git(['diff', '--numstat', '--no-renames', `${from}..${to}`], { cwd: root })
  for (const line of numstat.split('\n').filter(Boolean)) {
    const [added, removed, file] = line.split('\t')
    if (added === '-') continue
    const a = Number(added)
    const r = Number(removed)
    if (skip.test(file)) out.skipped += a
    else if (tests.test(file)) out.tests += a
    else out.code += a
    if (!skip.test(file)) out.deleted += r
  }
  if (only) {
    out.code += out.tests
    out.tests = 0
  }
  return { declared: size || null, lines: out.code + out.tests, ...out, tests_only: only }
}

// The risk the paths raise: each trigger whose globs a path matches, with the paths; deleted paths raise the
// deletions trigger. The level is the highest trigger's, low with none.
export const LEVELS = ['low', 'medium', 'high']
export const higher = (a, b) => (LEVELS.indexOf(a) >= LEVELS.indexOf(b) ? a : b)
export const riskOf = (cfg, paths0, deleted0 = []) => {
  // A page of the docs raises nothing: a runbook about secrets is not a secret.
  const prose = (p) => matches(cfg.docsPaths || [], p)
  const paths = paths0.filter((p) => !prose(p))
  const deleted = deleted0.filter((p) => !prose(p))
  const triggers = []
  for (const row of cfg.risk || []) {
    const hit = paths.filter((p) => matches(row.paths, p) && !(row.from === 'loopPaths' && matches(cfg.generated || [], p)))
    if (hit.length) triggers.push({ trigger: row.trigger, level: row.level, paths: hit })
  }
  if (deleted.length && cfg.deletions) triggers.push({ ...cfg.deletions, paths: deleted })
  return { level: triggers.reduce((l, t) => higher(l, t.level), 'low'), triggers }
}

// The story's tests commit: the last of the commits it opens with that hold test paths alone (a commit of tests that
// were not red is followed by another, and red proves that one), with every test path they hold; null before any.
// Given the story's records folder, it is instead the last of them red has a record of, found by its commit, by its
// tree (a tests commit reworded holds the same tests), or, given `same` (whether a record is of a commit as the branch
// holds it now: sameChange), through a rebase: a test fixed in a later tests commit leaves that proof
// standing, and the gate lists the test among those changed since. `count` is always every leading tests commit;
// `index` is where the tests commit is among the story's commits.
export const testsCommitOf = (cfg, mine, dir = null, same = null) => {
  if (!mine.length) return null
  const testPaths = new RegExp(cfg.testPaths)
  let n = 0
  while (n < mine.length && testsAlone(cfg, mine[n])) n++
  const leading = mine.slice(0, Math.max(n, 1))
  let index = leading.length - 1
  let proof = null
  if (dir && n) {
    for (let i = leading.length - 1; i >= 0 && !proof; i--) {
      proof = redRecord(dir, leading[i], same)
      if (proof) index = i
    }
  }
  const commit = leading[index]
  // The tests the leading commits hold; a manifest a tests commit adds packages with is no test to run (P26).
  const paths = [...new Set(leading.flatMap((c) => c.files.filter((f) => f.status !== 'D' && testPaths.test(f.path)).map((f) => f.path)))]
  return {
    ...commit,
    sha: commit.sha,
    files: n ? commit.files : mine[0].files,
    paths,
    count: leading.length,
    // How many of the commits it opens with hold tests alone: none when its first commit holds code (a refactor with no
    // tests commit).
    tests: n,
    index,
    red: proof,
    first: mine[0],
  }
}

// The last tests commit a story opens with that red has not proved, made after the one it last proved; null with none.
export const unprovenOf = (mine, testsCommit) => (testsCommit?.red && testsCommit.index < testsCommit.count - 1 ? mine[testsCommit.count - 1] : null)
export const unprovenWhy = (commit, testsCommit) => `${commit.sha.slice(0, 12)} changed the tests since red proved ${testsCommit.sha.slice(0, 12)}, before the first code commit: red proves the last tests commit`

export const correctedWhy = (fixes) =>
  `${fixes.map((c) => c.sha.slice(0, 12)).join(', ')} corrected a test for a critical or high finding once the code had begun: red proves it on the tree red was proved on, none of the code in it`

// Whether a test is named for a criterion (D-028): its own name, past its class, holds the criterion's label as a word of
// its own, any case (`ac2a_meet_refuses` and `AC2a: meet refuses` are AC2a's, never AC2's nor AC21's).
export const namedFor = (label, test) =>
  new RegExp(`(?<![a-z0-9])${String(label).toLowerCase()}(?![a-z0-9])`).test(String(test).split('::').pop().toLowerCase())

// Red's record of a tests commit: the one named after it, else one made at a commit with the same tree, else, given
// `same`, one of the commit a rebase made this one of.
export const redRecord = (dir, commit, same = null) => {
  const own = readJson(path.join(dir, `red-${commit.sha}.json`))
  if (own) return own
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => /^red-[0-9a-f]{40}\.json$/.test(n))
  } catch {
    return null
  }
  const all = names.map((n) => readJson(path.join(dir, n))).filter(Boolean)
  const alike = commit.tree ? all.filter((r) => r.tree === commit.tree) : []
  if (alike.length) return alike.sort(byTime).pop()
  return (same && all.filter((r) => same(r, commit.sha)).sort(byTime).pop()) || null
}
// The proof of a test corrected for a critical or high finding of the tests reviewer once code had begun: run on the tree
// red was proved on, holding none of the code (red.mjs), its record named for the commit that corrected it.
export const correctionFile = (dir, sha) => path.join(dir, `red-fix-${sha}.json`)
// The corrections of a severe finding of the tests review made since the code began that red has not proved, oldest first:
// each the commit its answer names, which changes a test, with no passing record of its own, through a rebase.
export const unprovenFixes = (root, cfg, dir, mine, testsCommit, findings) => {
  const tests = new RegExp(cfg.testPaths)
  const severe = new Set(findings.filter((f) => SEVERE.has(f.severity)).map((f) => fixNow(root, mine, f.answer)).filter(Boolean))
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => /^red-fix-[0-9a-f]{40}\.json$/.test(n))
  } catch {}
  const proofs = names.map((n) => readJson(path.join(dir, n))).filter((r) => r?.ok)
  const proved = (c) => proofs.some((r) => r.commit === c.sha || r.patch === commitPatch(root, c.sha) || rebasedFrom(root, r.commit, c.sha))
  return mine.slice(testsCommit.count).filter((c) => severe.has(c.sha) && c.files.some((f) => tests.test(f.path)) && !proved(c))
}

// A story that reshapes the tests alone: past the tests commits it opens with, every path its commits change is a test
// or a fixture, its own epic aside (where it is marked done, the brief's epic_path). It has no red, since no test
// should fail, and its test lines are measured as its code; a commit that changes any other path, another epic's
// included, makes it a build again, which red proves.
export const testsOnly = (cfg, mine, epicPath = null) => {
  const leading = testsCommitOf(cfg, mine)
  if (!leading || mine.length <= leading.count) return false
  const testPaths = new RegExp(cfg.testPaths)
  return mine.every((c) => c.files.every((f) => testPaths.test(f.path) || (epicPath && f.path === epicPath)))
}

// The risk the story's commits raise as git reports their diff, nothing predicted in it.
export const diffRisk = (cfg, mine) => {
  const changed = mine.flatMap((c) => c.files)
  const deleted = [...new Set(changed.filter((f) => f.status === 'D').map((f) => f.path))]
  return riskOf(cfg, [...new Set(changed.map((f) => f.path))], deleted)
}

// The risk now (D-007): the one the story declared, or, once the general reviewer has re-rated it from the code, the
// highest re-rating, higher; never below its floors, which a script reads and no one's word moves: what the branch's
// diff triggers as git reports it, a spec's own `Risk:` sentence in its done check, and the risk the story declared
// (ST80: a raise declared so a reviewer reads the change, ST76's security review, holds against a lower re-rating). A
// brief written before stories declared their risk has its own level in the declared one's place.
export const riskNow = (root, cfg, said, mine, rerating = null) => {
  const fromDiff = diffRisk(cfg, mine)
  const spec = said?.risk?.spec || null
  const declared = said?.risk?.declared || said?.risk?.level || 'low'
  const floor = [fromDiff.level, spec || 'low', declared].reduce(higher)
  const judged = rerating?.risk || declared
  return { ...(said?.risk || {}), level: higher(judged, floor), diff: fromDiff.level, floor, rerated: rerating?.risk || null, triggers: fromDiff.triggers }
}

// The sizes a story may have, smallest first, as the epics index gives them; past the largest it should have split.
export const SIZES = ['XS', 'S', 'M']

// The builder's effort outside a model trial: the config's for the risk, or, where the risk's entry is by size, the
// size's (the largest's for a size it does not name).
export const builderEffort = (cfg, risk, size) => {
  const at = cfg.models.builder.effort[risk]
  if (!at || typeof at === 'string') return at || null
  return at[size] || at[SIZES.filter((s) => at[s]).pop()] || null
}
// A declared model trial's effort for a risk: one for every risk, or the risk's own; null when it sets none.
export const trialEffort = (t, risk) => (typeof t.effort === 'string' ? t.effort : t.effort?.[risk] || null)
// Whether a declared model trial takes a story of this risk: every risk unless it names the ones it takes.
export const takesRisk = (t, risk) => !Array.isArray(t.risks) || t.risks.includes(risk)

// Whether a run ran as configured, for the brief, the report and the tally (EP16's AC32, AC33). A model the config
// names by its family (opus) is any id of that family (claude-opus-5-5, dated or not); a full id is itself.
export const sameModel = (configured, ran) => {
  const want = String(configured || '')
  const got = String(ran || '')
  return got === want || got === `claude-${want}` || got.startsWith(`claude-${want}-`)
}
// A role's requests ({model, effort}) by model and effort: each pair once, in the order first seen, with how many
// requests ran at it; an effort its transcript does not name is null, unknown.
export const splitOf = (requests) => {
  const out = []
  for (const r of requests) {
    const model = r.model || null
    const effort = r.effort || null
    const x = out.find((y) => y.model === model && y.effort === effort)
    if (x) x.requests += 1
    else out.push({ model, effort, requests: 1 })
  }
  return out
}
const requestsIn = (split) => split.reduce((n, x) => n + x.requests, 0)
// A builder's split against what it was set: the requests off the configured model, the requests at a known effort
// other than the briefed one, and all of them. Nothing in the loop sets a session's effort, so the brief only says it.
export const offOf = (split, { model, effort } = {}) => ({
  model: requestsIn(split.filter((x) => x.model && !sameModel(model, x.model))),
  effort: effort ? requestsIn(split.filter((x) => x.effort && x.effort !== effort)) : 0,
  of: requestsIn(split),
})
// Every request of a split at this effort: an unknown effort is not proven to be it.
export const allAt = (split, effort) => split.length > 0 && split.every((x) => x.effort === effort)
export const splitText = (split) => split.map((x) => `${x.model}${x.effort ? ` at ${x.effort}` : ''} ${x.requests}`).join(', ')
// What a report and `next` say of a builder that ran off its brief, or null when it ran as briefed.
export const offText = (briefed, split) => {
  const off = offOf(split, briefed)
  return off.model || off.effort ? `the builder ran off its brief (${briefed.model} at ${briefed.effort}): ${splitText(split)}` : null
}
// The findings of a story's review records by reviewer kind, each kind's count and severities, the kinds in order: what
// a report records, and what the tally reads from the records for a report written before it did (P33).
export const findingsByKind = (records) => {
  const out = {}
  for (const r of records || []) {
    for (const v of r.reviews || []) {
      const k = (out[v.kind] = out[v.kind] || { findings: 0, severities: {} })
      for (const f of v.findings || []) {
        k.findings += 1
        k.severities[f.severity] = (k.severities[f.severity] || 0) + 1
      }
    }
  }
  return Object.fromEntries(
    Object.keys(out)
      .sort()
      .map((k) => [k, { findings: out[k].findings, severities: Object.fromEntries(Object.keys(out[k].severities).sort().map((s) => [s, out[k].severities[s]])) }]),
  )
}
// Each test case of a JUnit report, its name, class, file (node's reporter gives it), time in seconds and whether it
// failed: what the gate
// counts of the loop's tests and the ci step reads of each CI job's tests. None for a report that cannot be read.
export const junitCases = (file) => {
  const cases = []
  const parser = sax.parser(true)
  parser.onopentag = ({ name: tag, attributes: a }) => {
    if ((tag === 'failure' || tag === 'error') && cases.length) cases.at(-1).failed = true
    if (tag === 'testcase') cases.push({ name: a.name || '', classname: a.classname || '', file: a.file || null, seconds: Number.isFinite(Number(a.time)) ? Number(a.time) : null })
  }
  try {
    parser.write(fs.readFileSync(file, 'utf8')).close()
  } catch {
    return []
  }
  return cases
}

// A transcript line's request, the one reading of it the report, the tally and `next` share: null unless the line is
// a request of a real model (a request Claude Code made up itself, model <synthetic>, is none); its key, one request
// per key though a transcript writes one line per content block; its time, its model, the effort Claude Code records
// on the line, and its message.
export const requestOfLine = (line) => {
  const m = line && line.type === 'assistant' && line.message && line.message.usage ? line.message : null
  if (!m || m.model === '<synthetic>') return null
  return { key: m.id || line.requestId || line.uuid, at: Date.parse(line.timestamp), model: m.model || null, effort: line.effort || null, message: m }
}
// A transcript's requests from `since` on, each once, with its time, model, effort and usage.
export const requestsOf = (file, since = NaN) => {
  const seen = new Map()
  for (const line of readLines(file)) {
    const r = requestOfLine(line)
    if (!r || (Number.isFinite(since) && !(r.at >= since))) continue
    if (!seen.has(r.key)) seen.set(r.key, { at: r.at, model: r.model, effort: r.effort, usage: r.message.usage })
  }
  return [...seen.values()]
}

// A model's prices from the config's (dollars per million tokens), by its id or its dated id; null when it has none.
export const priceOf = (prices, model) => {
  const models = (prices && prices.models) || {}
  if (models[model]) return models[model]
  const key = Object.keys(models).find((k) => String(model).startsWith(`${k}-`) && /^\d{8}$/.test(String(model).slice(k.length + 1)))
  return key ? models[key] : null
}

// Every measure in dollars reads today's prices (ST96). A report names the table that priced it by the day it was
// read (`usage.prices`), a baseline by its `prices`; a report that names none was priced at the config's `unmarked`
// table. Its dollars of each kind of token are read again at today's rate over that table's. A report keeps one count
// of cache writes, the 5-minute and the hour's together; each model's two write rates fall by the same factor, so
// the 5-minute rates' factor reprices them exactly.
// The kinds of token a request is billed by, each at its own rate.
export const KINDS = ['input', 'output', 'cache_read', 'cache_write']
const RATE = { input: 'input', output: 'output', cache_read: 'cache_read', cache_write: 'cache_write_5m' }
const cents = (n, places) => Math.round(n * 10 ** places) / 10 ** places
// The table the day names, today's or an earlier one the config keeps; null when it keeps none of that day.
export const tableOf = (prices, day) => {
  const read = day ?? prices.unmarked
  if (!read || read === prices.read) return prices
  return (prices.earlier || []).find((t) => t.read === read) || null
}
// Dollars by kind at `then`'s rates for `model`, at today's; null when either table has no price for it.
const kindsToday = (prices, then, model, kinds) => {
  const [p, q] = [priceOf(then, model), priceOf(prices, model)]
  if (!p || !q) return null
  return Object.fromEntries(KINDS.map((k) => [k, p[RATE[k]] ? ((kinds[k] || 0) * q[RATE[k]]) / p[RATE[k]] : kinds[k] || 0]))
}
// An agent's or a role's dollars by kind of token at the table that priced it: as the report kept them (from ST86), or
// from its tokens at that table's rates, the cache writes what its dollars leave (each at its own cache's rate). Null
// when the table has no price for its model or it has no dollars.
export const kindsAt = (table, x) => {
  if (x?.by_kind && KINDS.every((k) => Number.isFinite(x.by_kind[k]))) return x.by_kind
  const p = priceOf(table, x?.model)
  if (!p || !Number.isFinite(x.dollars)) return null
  const t = x.tokens || {}
  const read = { input: ((t.input || 0) * p.input) / 1e6, output: ((t.output || 0) * p.output) / 1e6, cache_read: ((t.cache_read || 0) * p.cache_read) / 1e6 }
  return { ...read, cache_write: Math.max(0, x.dollars - read.input - read.output - read.cache_read) }
}
// A spending's dollars from its kinds of token, and the kinds each rounded.
const totalOf = (kinds) => ({ dollars: cents(KINDS.reduce((n, k) => n + kinds[k], 0), 4), by_kind: Object.fromEntries(KINDS.map((k) => [k, cents(kinds[k], 6)])) })
// An agent's or a role's spending at today's prices.
const spentToday = (prices, then, x) => {
  const kinds = Number.isFinite(x?.dollars) ? kindsAt(then, x) : null
  const today = kinds && kindsToday(prices, then, x.model, kinds)
  if (!today) return x
  return { ...x, ...totalOf(today) }
}
// A report some of whose models had no price when it was written (its `unpriced`), with what it left without dollars
// priced from its tokens at today's rates. It keeps one count of cache writes, so all are priced at the hour's rate, as
// every clone reads them; its steps keep no tokens, so a builder priced so has none (the tally names them not measured).
// One that is not priced whole (a model still without a price, or an agent whose requests ran on several, its tokens
// not told apart) has no dollars, never the part it has: its `unpriced` still names its models.
const pricedLate = (prices, r) => {
  const u = r.usage
  const bare = (x) => x?.dollars === null
  const pricedAt = (x) => {
    const p = priceOf(prices, x.model)
    if (!p || !x.tokens) return x
    const t = x.tokens
    return { ...x, ...totalOf({ input: ((t.input || 0) * p.input) / 1e6, output: ((t.output || 0) * p.output) / 1e6, cache_read: ((t.cache_read || 0) * p.cache_read) / 1e6, cache_write: ((t.cache_write || 0) * p.cache_write_1h) / 1e6 }) }
  }
  const agentsOf = (role) => (u.agents || []).filter((a) => a.role === role)
  // Whether each of a role's agents ran on its one model: the role's requests by model are then its agents' summed.
  const apart = (role) => {
    const by = {}
    for (const x of u.roles?.[role]?.ran || []) by[x.model] = (by[x.model] || 0) + x.requests
    for (const a of agentsOf(role)) by[a.model] = (by[a.model] || 0) - (a.requests || 0)
    return !u.roles?.[role]?.ran || Object.values(by).every((n) => n === 0)
  }
  const agents = (u.agents || []).map((a) => (bare(a) && apart(a.role) ? pricedAt(a) : a))
  const roles = Object.fromEntries(
    Object.entries(u.roles || {}).map(([role, v]) => {
      const late = (u.agents || []).flatMap((a, i) => (a.role === role && bare(a) && !bare(agents[i]) ? [agents[i]] : []))
      if (!late.length) return [role, bare(v) && !agentsOf(role).some(bare) ? pricedAt(v) : v]
      const kinds = Object.fromEntries(KINDS.map((k) => [k, late.reduce((n, a) => n + a.by_kind[k], v.by_kind?.[k] || 0)]))
      return [role, { ...v, dollars: cents(late.reduce((n, a) => n + a.dollars, v.dollars || 0), 4), ...(bare(v) || v.by_kind ? { by_kind: kinds } : {}) }]
    }),
  )
  const found = [...(u.agents || []), ...Object.values(u.roles || {})].some(bare)
  const whole = found && ![...agents, ...Object.values(roles)].some(bare)
  const late = Object.entries(roles).reduce((n, [k, v]) => n + (v.dollars || 0) - (u.roles[k].dollars || 0), 0)
  const usage = {
    ...u,
    agents,
    roles,
    dollars: whole ? cents((u.dollars || 0) + late, 2) : null,
    unpriced: whole ? [] : u.unpriced,
    ...(whole && u.written ? { written: { ...u.written, dollars: cents(u.written.dollars + late, 2) } } : {}),
  }
  if (!agentsOf('builder').some(bare) && !bare(u.roles?.builder)) return { ...r, usage }
  const p = bare(roles.builder) ? null : priceOf(prices, roles.builder.model)
  const carried = (c) => ({ ...c, dollars: cents(((c.tokens || 0) * p.cache_write_1h + (c.carried || 0) * p.cache_read) / 1e6, 4) })
  const each = (o) => Object.fromEntries(Object.entries(o || {}).map(([k, v]) => [k, carried(v)]))
  return { ...r, usage, steps: null, carry: p && r.carry ? { ...carried(r.carry), by_tool: each(r.carry.by_tool), by_step: each(r.carry.by_step) } : null }
}
// A report at today's prices: each agent's and each role's dollars, the run's, the builder's steps', and the carry's (its tool results
// written once to the hour's cache and read again by the requests after them); as written when today's priced it,
// null when it names a table the config does not keep.
export const reportToday = (prices, r) => {
  if (!r?.usage) return r
  const then = tableOf(prices, r.usage.prices)
  if (!then) return null
  const today = then === prices ? r : repriced(prices, then, r)
  return r.usage.unpriced?.length ? pricedLate(prices, today) : today
}
const repriced = (prices, then, r) => {
  const u = r.usage
  const roles = Object.fromEntries(Object.entries(u.roles || {}).map(([k, v]) => [k, spentToday(prices, then, v)]))
  const moved = Object.keys(roles).reduce((n, k) => n + (Number.isFinite(u.roles[k].dollars) ? roles[k].dollars - u.roles[k].dollars : 0), 0)
  const usage = {
    ...u,
    prices: prices.read,
    written: { prices: then.read, dollars: u.dollars },
    agents: (u.agents || []).map((a) => spentToday(prices, then, a)),
    roles,
    ...(Number.isFinite(u.dollars) ? { dollars: cents(u.dollars + moved, 2) } : {}),
  }
  const model = u.roles?.builder?.model
  const [p, q] = [priceOf(then, model), priceOf(prices, model)]
  const carried = (c) => {
    if (!p || !q || !Number.isFinite(c?.dollars)) return c
    const write = ((c.tokens || 0) * p.cache_write_1h) / 1e6
    return { ...c, dollars: cents((write * q.cache_write_1h) / p.cache_write_1h + (Math.max(0, c.dollars - write) * q.cache_read) / p.cache_read, 4) }
  }
  const each = (o) => Object.fromEntries(Object.entries(o || {}).map(([k, v]) => [k, carried(v)]))
  const carry = r.carry ? { ...carried(r.carry), by_tool: each(r.carry.by_tool), by_step: each(r.carry.by_step) } : r.carry
  // The builder's steps: each step's dollars by kind of token at today's rates, as its model's are.
  const stepToday = (v) => {
    const today = v?.by_kind && kindsToday(prices, then, model, v.by_kind)
    return today ? { ...v, ...totalOf(today) } : v
  }
  const steps = r.steps ? Object.fromEntries(Object.entries(r.steps).map(([k, v]) => [k, stepToday(v)])) : r.steps
  return { ...r, usage, carry, ...(r.steps ? { steps } : {}) }
}
// What a dollar of `rs`' builds as their reports were written is at today's prices: the factor an amount set against
// them at an earlier table (a proposal's expected change) is read again by, its kinds of token unknown; 1 when none
// was repriced.
export const writtenToday = (rs) => {
  const [today, written] = rs.reduce(([t, w], r) => (Number.isFinite(r.usage?.dollars) ? [t + r.usage.dollars, w + (r.usage.written?.dollars ?? r.usage.dollars)] : [t, w]), [0, 0])
  return written > 0 ? today / written : 1
}
// A baseline at today's prices: one measured at an earlier table holds its dollars by model and kind (`by_kind`), each
// read again at today's rate; one that names no table, or today's, as written.
export const baselineToday = (prices, b) => {
  if (!b?.prices || !b.by_kind) return b
  const then = tableOf(prices, b.prices)
  if (!then || then === prices) return b
  const by = Object.fromEntries(Object.entries(b.by_kind).map(([model, kinds]) => [model, kindsToday(prices, then, model, kinds) || kinds]))
  const dollars = Object.values(by).reduce((n, k) => n + KINDS.reduce((m, x) => m + (k[x] || 0), 0), 0)
  return { ...b, dollars: cents(dollars, 2), measured: { dollars: b.dollars, prices: b.prices }, prices: prices.read, by_kind: by }
}

// The minutes a build waited on CI (P22): from each push, and each land that had GitHub bring the pull request up to
// date, to the next ci step that gave a verdict (passed or red), summed; what the run's minutes hold beside the build's
// own work. A push whose run the next push ended, with no verdict between them, waited on none. Where send followed CI beside the reviewers, only what was waited on CI alone counts (`alone`, the event's own
// time). Its events, as events.jsonl keeps them; `inside`, a time's test, keeps those of one run's span; `left`, stretches
// the run's minutes leave out already, each `{ from, to }`, are no wait.
export const ciWaitOf = (events, inside = () => true, left = []) => {
  let wait = 0
  const begins = (e) => e.exit === 0 && (e.step === 'push' || (e.step === 'land' && Boolean(e.updated)))
  events.forEach((e, i) => {
    if (!begins(e) || !inside(Date.parse(e.at))) return
    const after = events.slice(i + 1).find((x) => begins(x) || (x.step === 'ci' && (x.ok === true || x.ok === false || x.exit === 1)))
    const verdict = after?.step === 'ci' ? after : null
    const from = Math.max(Date.parse(e.end || e.at), verdict?.alone ? Date.parse(verdict.at) : -Infinity)
    const to = verdict ? Date.parse(verdict.end || verdict.at) : NaN
    if (Number.isFinite(from) && Number.isFinite(to) && to > from) wait += to - from - overlapOf(left, from, to)
  })
  return Math.round(wait / 6000) / 10
}

// How much of the time from `from` to `to` the spans hold, none of which overlaps another.
export const overlapOf = (spans, from, to) => spans.reduce((n, s) => n + Math.max(0, Math.min(s.to, to) - Math.max(s.from, from)), 0)

const projectsDir = () => path.join(process.env.CLAUDE_CONFIG_DIR || path.join(process.env.HOME || '', '.claude'), 'projects')
// A session's transcript in any project of Claude Code's; null when none holds it.
const sessionFiles = new Map()
export const sessionFile = (session) => {
  if (!session) return null
  if (!sessionFiles.has(session)) sessionFiles.set(session, listDirs(projectsDir()).map((d) => path.join(projectsDir(), d, `${session}.jsonl`)).find((f) => fs.existsSync(f)) || null)
  return sessionFiles.get(session)
}
// The transcript of an agent a report names: the builder's is the session's; a reviewer's an agent of it, or a session of
// its own the loop started (D-035). Null when it is not on this machine.
export const transcriptOf = (r, a) => {
  const session = sessionFile(r.session)
  if (a.role === 'builder') return session
  const started = session && path.join(path.dirname(session), r.session, 'subagents', `agent-${a.id}.jsonl`)
  return started && fs.existsSync(started) ? started : sessionFile(a.id)
}

// Claude Code's records of this checkout: its project directory under $CLAUDE_CONFIG_DIR/projects (by default
// ~/.claude/projects), named after its path, every character but a letter or a digit made `-`. Given a session, the one
// that holds its transcript: a session is kept under the folder it started in, which may not be the checkout it works in
// (the clone's root, another lane); the checkout's own when none does.
export const projectDir = (root, session = null) => {
  const projects = projectsDir()
  const own = path.join(projects, root.replace(/[^A-Za-z0-9]/g, '-'))
  const holds = (dir) => fs.existsSync(path.join(dir, `${session}.jsonl`))
  if (!session || holds(own)) return own
  return listDirs(projects).map((d) => path.join(projects, d)).find(holds) || own
}
export const sessionId = (given) => {
  const id = given || process.env.CLAUDE_CODE_SESSION_ID
  if (!id) refuse('no session: run it in the Claude Code session that built the story, or give --session <id>')
  return id
}

// An agent of the session: its meta and its transcript.
export const agentOf = (root, session, agent) => {
  const folder = path.join(projectDir(root, session), session, 'subagents')
  const id = agent.replace(/^agent-/, '')
  const transcript = path.join(folder, `agent-${id}.jsonl`)
  if (!fs.existsSync(transcript)) refuse(`no agent ${id} in this session's records (${folder})`)
  return { id, transcript, meta: readJson(path.join(folder, `agent-${id}.meta.json`), {}) }
}

// An agent that ran on a brief the script wrote: of the type given, and told only `Read <brief> and do what it says.`,
// its brief's file name matching `brief` (a pattern of the name alone). It returns the agent and that file name's match.
export const briefedAgent = (root, session, agentId, type, brief, what) => {
  const agent = agentOf(root, session, agentId)
  if (agent.meta.agentType !== type) refuse(`the agent ${agent.id} ran as ${agent.meta.agentType || 'an unknown type'}, not ${type}: start ${what} as that type`)
  const first = readLines(agent.transcript).find((l) => l.type === 'user' && l.message)
  const said = first ? (typeof first.message.content === 'string' ? first.message.content : JSON.stringify(first.message.content)) : ''
  const told = said.trim().match(new RegExp(`^Read (?:\\S*/)?(${brief}) and do what it says\\.$`))
  return { agent, told }
}

// A message's text, and what it handed back to its caller: a subagent may end by a hand-back tool, its report the
// tool's input.
const messageText = (m) =>
  m.content
    .map((b) => (b && b.type === 'text' ? b.text : b && b.type === 'tool_use' && /handback/i.test(b.name || '') ? String(b.input?.message || b.input?.report || '') : ''))
    .filter(Boolean)
    .join('\n')
// The JSON an agent's last message ends with, in a ```json fence: what the agent itself said, read from its own
// transcript, never retold. A fence whose JSON does not parse gives no data and the parser's message, so a block that
// is there but broken is told from one that is missing (P29).
export const finalJson = (transcript) => {
  const lines = readLines(transcript)
  for (let i = lines.length - 1; i >= 0; i--) {
    const m = lines[i].message
    if (lines[i].type !== 'assistant' || !m || !Array.isArray(m.content)) continue
    const text = messageText(m)
    const fences = [...text.matchAll(/```json\s*\n([\s\S]*?)\n```/g)]
    if (!fences.length) continue
    try {
      return { data: JSON.parse(fences[fences.length - 1][1]), model: m.model || null }
    } catch (e) {
      return { data: null, model: m.model || null, error: e.message }
    }
  }
  return { data: null, model: null }
}

// Options after the positional arguments: --name value, or --flag alone for the names in `flags`.
export const options = (args, flags = []) => {
  const positional = []
  const opts = {}
  for (let i = 0; i < args.length; i++) {
    const a = args[i]
    if (a.startsWith('--')) {
      const name = a.slice(2)
      if (flags.includes(name)) opts[name] = true
      else if (i + 1 < args.length) opts[name] = args[++i]
      else refuse(`--${name} needs a value`)
    } else positional.push(a)
  }
  return { positional, opts }
}

// A commit's tree, the key the gate, review and ready records are kept by (D-030): a squash, a reword or an amend
// that leaves the tree as it was keeps them. Null for a commit git cannot read.
const trees = new Map()
export const treeOf = (root, sha) => {
  if (!sha) return null
  const key = `${root}\0${sha}`
  if (!trees.has(key)) trees.set(key, git(['rev-parse', '--verify', '-q', `${sha}^{tree}`], { cwd: root, allow: true }))
  return trees.get(key)
}
// A step's record of a commit (`gate`, `ready`, `review`), by its tree (D-030), else by the commit itself, as records
// written before were named; null with neither.
export const recordAt = (dir, kind, root, sha) => {
  const tree = treeOf(root, sha)
  return (tree && readJson(path.join(dir, `${kind}-${tree}.json`))) || readJson(path.join(dir, `${kind}-${sha}.json`))
}
// Where a step writes its record of a commit: by its tree.
export const recordFile = (dir, kind, root, sha) => path.join(dir, `${kind}-${treeOf(root, sha) || sha}.json`)
// A story's gate records, oldest first.
export const gatesOf = (dir) => {
  try {
    return fs.readdirSync(dir).filter((n) => /^gate-[0-9a-f]{40}\.json$/.test(n)).map((n) => readJson(path.join(dir, n))).filter((g) => g?.commit).flatMap((g) => (g.whole ? [g.whole, g] : [g])).sort(byTime)
  } catch {
    return []
  }
}
// Whether a record made at a commit (its `head` or `commit`, its `tree`) is of `c`, a commit of the list: the same
// commit, or the same tree.
export const atCommit = (record, c) => Boolean(record && c && ((record.head || record.commit) === c.sha || (record.tree && record.tree === c.tree)))

// A story's own commits after `push` squashed them (D-030): push makes HEAD one commit on the base's tip (`git reset
// --soft` and `git commit`), and records the commits it stands for (push.json's `originals`, each with its tree and
// paths, kept reachable under refs/pinax/landed/<id>). A list of commits since the base that opens with such a squash,
// by its id or, after a rebase, by its patch-id or by its message (a rebase that resolved a conflict keeps it), is read with the squash replaced by the commits it stands for, so red's
// proof, the tests commit and the reviews of those commits stand for it. Any list another way is as it is.
export const unsquash = (root, cfg, list) => {
  if (!list.length) return list
  const first = list[0]
  for (const d of listDirs(allRecords(root, cfg))) {
    const pushed = readJson(path.join(allRecords(root, cfg), d, 'push.json'))
    if (!pushed?.squash || !Array.isArray(pushed.originals) || !pushed.originals.length) continue
    const intact = first.sha === pushed.squash || Boolean(pushed.squash_patch && commitPatch(root, first.sha) === pushed.squash_patch)
    const same =
      intact ||
      (pushed.squash_message && first.story === d && git(['log', '-1', '--format=%B', first.sha], { cwd: root }).trimEnd() === pushed.squash_message)
    // The last of them stands for the squash HEAD holds (`stands_for`): a record of the squash (a red head, a review)
    // is placed there. One a conflict settled by hand changed carries what the squash holds now (`hand`), the commit that
    // holds it (`settled`) and the one it was (`was`), which no review of the commits read: a later push keeps the three.
    if (same) return [...pushed.originals.map((c, i, all) => ({ ...c, files: c.files || [], fixes: c.fixes || [], ...(i === all.length - 1 ? { stands_for: first.sha, ...(intact ? {} : { hand: first.files, was: c.was || pushed.squash, settled: first.sha }) } : {}) })), ...list.slice(1)]
  }
  return list
}
// The commits since `from` the story's change holds, its squash read as the commits it stands for.
export const changeOf = (root, cfg, from, story = null) => {
  const list = unsquash(root, cfg, commits(root, from))
  return story ? list.filter((c) => c.story === story) : list
}
// The story's commits kept reachable in this clone, never pushed (refs/pinax/landed/<id>): `sha` and every commit the
// ref held before, joined under one local commit when neither holds the other, so no gc takes what a squash stands for.
export const keepCommits = (root, story, sha) => {
  const ref = `refs/pinax/landed/${story}`
  const was = git(['rev-parse', '--verify', '-q', ref], { cwd: root, allow: true })
  if (was && run(['git', 'merge-base', '--is-ancestor', sha, was], { cwd: root }).status === 0) return
  let to = sha
  if (was && run(['git', 'merge-base', '--is-ancestor', was, sha], { cwd: root }).status !== 0) {
    to = git(['commit-tree', `${sha}^{tree}`, '-p', was, '-p', sha, '-m', `pinax: the commits of ${story}, kept`], { cwd: root })
  }
  git(['update-ref', ref, to], { cwd: root, allow: true })
}

// A finding's severities, most severe first: the one list review record checks, the reviewers' schema gives, and the
// tally counts by.
export const SEVERITIES = ['critical', 'high', 'medium', 'low']
export const SEVERE = new Set(['critical', 'high'])
// What a reviewer answers, as the JSON Schema Claude Code holds its run's output to (D-035): generated from the lists
// review record checks, so the run and the record read one shape. The general reviewer re-rates the size and the risk
// beside its findings (D-007).
// A text the record takes: one that holds more than blanks.
export const TEXT = { type: 'string', minLength: 1, pattern: '\\S' }
// What the general reviewer says of each thing of our own: what it is, the tool that does its job, why that was not taken.
export const OWN_FIELDS = ['what', 'tool', 'why']
export const ownText = (o) => `${o.what}, where ${o.tool} does it: ${o.why}`
export const findingsSchema = (kind) => {
  const text = TEXT
  const finding = {
    type: 'object',
    properties: { severity: { type: 'string', enum: SEVERITIES }, title: text, where: { type: 'string' }, why: { type: 'string' } },
    required: ['severity', 'title', 'where', 'why'],
  }
  // A design finding names the picture it is seen in (D-047).
  if (kind === 'design') {
    finding.properties.picture = text
    finding.required.push('picture')
  }
  // And names what the change adds of our own for a job a tool does (AGENTS.md rule 10), an empty list its word of none.
  const own = kind === 'general' ? { own: { type: 'array', items: { type: 'object', properties: { what: text, tool: text, why: text }, required: OWN_FIELDS } } } : {}
  const rerating =
    kind === 'general'
      ? { size: { type: 'string', enum: [...SIZES, `past ${SIZES[SIZES.length - 1]}`] }, size_reason: text, risk: { type: 'string', enum: LEVELS }, risk_reason: text }
      : {}
  return {
    type: 'object',
    properties: { findings: { type: 'array', items: finding }, ...own, ...rerating },
    required: ['findings', ...Object.keys(own), ...Object.keys(rerating)],
  }
}

// The pinax-reader agent as the base holds it (.claude/agents/pinax-reader.md at the config's base), never the branch's
// it judges: its description, tools, effort and prompt (D-035). The checkout's only when the base has none, the change
// that first brings it.
export const readerAgent = (root) => {
  const text = (blobAt(root, config().base, READER_AGENT) || (fs.existsSync(path.join(root, READER_AGENT)) ? fs.readFileSync(path.join(root, READER_AGENT)) : '')).toString('utf8')
  const m = text.match(/^---\n([\s\S]*?)\n---\n?([\s\S]*)$/)
  const field = (k) => m?.[1].match(new RegExp(`^${k}:\\s*(.+?)\\s*$`, 'm'))?.[1] || null
  return {
    description: field('description') || 'pinax-reader',
    tools: (field('tools') || '').split(',').map((t) => t.trim()).filter(Boolean),
    effort: field('effort'),
    prompt: (m?.[2] || '').trim(),
  }
}
// The tools a pinax-reader run is given: the agent's own, which read and change nothing; StructuredOutput, which a run
// with a schema answers by, aside.
export const readerTools = (root) => readerAgent(root).tools.filter((t) => t !== 'StructuredOutput')
// The shell commands a reader may run without asking, each by its first words (D-035): git's reading commands and the
// text tools none of whose flags runs another program. Any other command is refused (dontAsk), never asked: no one is
// at the desk. The run loads none of the checkout's settings, so no hook rewrites a command and no rule of theirs
// allows more.
const READER_SHELL = [
  ...['show', 'diff', 'log', 'ls-tree', 'ls-files', 'cat-file', 'rev-parse', 'status', 'blame', 'merge-base', 'rev-list', 'shortlog', 'describe', 'name-rev', 'diff-tree'].map((c) => `git ${c}`),
  ...['cat', 'head', 'tail', 'wc', 'ls', 'grep', 'cut', 'diff', 'jq', 'tr', 'nl', 'stat', 'comm', 'pwd'],
]
// Left out: git grep, whose pager runs a program and is taken bundled (-nOcmd) or cut short (--open=), past any rule;
// and uniq, which writes its second argument. Grep and the Grep tool search instead.
// What writes whatever comes before it: a redirection, and git's --output, which git takes cut short to its shortest
// unambiguous start (--out).
const READER_DENIED = ['Bash(*>*)', 'Bash(git * --out*)']
export const readerAllowed = (root) => [
  ...readerTools(root).filter((t) => t !== 'Bash'),
  ...(readerTools(root).includes('Bash') ? READER_SHELL.map((c) => `Bash(${c}:*)`) : []),
]
// The records' file of every reader run the loop started for a story, one JSON line a run, a failed one's too.
export const READER_RUNS = 'reader-runs.jsonl'
// The longest a reader's run may take before it is ended and said to have failed.
const READER_TIMEOUT = 45 * 60 * 1000

// One run of the pinax-reader agent through Claude Code's non-interactive mode (D-035), told only to read the brief the
// script wrote: at the role's model and effort, its tools given, its answer held to the schema. Its session is named
// so its transcript is found where Claude Code writes it. The answer, or why there is none.
const readerOnce = (root, { brief, model, effort, schema }) =>
  new Promise((resolve) => {
    const session = crypto.randomUUID()
    const agent = readerAgent(root)
    const argv = [
      '-p',
      `Read ${brief} and do what it says.`,
      '--agents',
      JSON.stringify({ 'pinax-reader': { description: agent.description, prompt: agent.prompt, tools: agent.tools } }),
      '--agent',
      'pinax-reader',
      '--setting-sources',
      '',
      '--model',
      model,
      '--effort',
      effort,
      '--tools',
      readerTools(root).join(','),
      '--allowedTools',
      ...readerAllowed(root),
      '--disallowedTools',
      ...READER_DENIED,
      '--permission-mode',
      'dontAsk',
      '--output-format',
      'json',
      '--json-schema',
      JSON.stringify(schema),
      '--session-id',
      session,
    ]
    // Its own session, never the builder's; the installed session hook silenced, as in a build session.
    const env = { ...process.env, SKIP_PINAX_HOOK: '1' }
    for (const k of ['CLAUDECODE', 'CLAUDE_CODE_SESSION_ID', 'CLAUDE_CODE_ENTRYPOINT']) delete env[k]
    // Its cache written at the 5-minute rate: it runs start to end with no one to wait for (D-035). Every variable of
    // Claude Code's that sets another life for a cache is taken out: some come before the one set here.
    for (const k of Object.keys(env)) if (/PROMPT_CACHING_1H|PROMPT_CACHE_TTL/.test(k)) delete env[k]
    env.FORCE_PROMPT_CACHING_5M = '1'
    const started = now()
    let child
    try {
      child = spawn('claude', argv, { cwd: root, env, stdio: ['ignore', 'pipe', 'pipe'] })
    } catch (e) {
      resolve({ ok: false, why: `claude could not start: ${e.message}`, session, started })
      return
    }
    const out = []
    const err = []
    child.stdout.on('data', (b) => out.push(b))
    child.stderr.on('data', (b) => err.push(b))
    const timer = setTimeout(() => child.kill('SIGTERM'), READER_TIMEOUT)
    child.on('error', (e) => {
      clearTimeout(timer)
      resolve({ ok: false, why: `claude could not start: ${e.message}`, session, started })
    })
    child.on('close', (status, signal) => {
      clearTimeout(timer)
      const text = Buffer.concat(out).toString('utf8').trim()
      let result = null
      try {
        result = JSON.parse(text.split('\n').pop() || 'null')
      } catch {
        result = null
      }
      const transcript = path.join(projectDir(root), `${session}.jsonl`)
      const cost = result ? { dollars: result.total_cost_usd ?? null, turns: result.num_turns ?? null, usage: result.usage || null, models: Object.entries(result.modelUsage || {}).sort((a, b) => (b[1]?.costUSD || 0) - (a[1]?.costUSD || 0)).map(([m]) => m) } : null
      const base = { session, transcript, cost, started, ended: now() }
      const data = result?.structured_output
      if (result && !result.is_error && data && typeof data === 'object') return resolve({ ok: true, data, model: base.cost.models[0] || null, ...base })
      const said = Buffer.concat(err).toString('utf8').trim().split('\n').slice(-3).join(' ')
      const why = signal
        ? `ended by ${signal}${signal === 'SIGTERM' ? ` after ${READER_TIMEOUT / 60000} minutes` : ''}`
        : !result
          ? `exited ${status} with no result${said ? `: ${said}` : ''}`
          : result.is_error
            ? `failed (${result.subtype || 'error'}): ${String(result.result || '').trim() || 'no message'}`
            : 'ended without structured output'
      resolve({ ok: false, why, ...base })
    })
  })

// Each run side by side, a failed one started again once (D-035): its answer, or why both runs gave none. A run whose
// answer the record would refuse (`check`, given, says why) failed too. Every run is kept in `attempts`, a failed one's
// session and transcript with it, so its cost is counted.
export const readerRuns = (root, runs) =>
  Promise.all(
    runs.map(async (r) => {
      const attempts = []
      const once = async () => {
        const got = await readerOnce(root, r)
        const refused = got.ok && r.check ? r.check(got.data) : null
        const out = refused ? { ...got, ok: false, why: `gave an answer the record refuses: ${refused}` } : got
        attempts.push({ session: out.session, transcript: out.transcript, cost: out.cost, started: out.started, ended: out.ended, ok: out.ok, ...(out.ok ? {} : { why: out.why }) })
        return out
      }
      const first = await once()
      if (first.ok) return { ...first, runs: 1, attempts }
      const second = await once()
      return second.ok ? { ...second, runs: 2, failed: [first.why], attempts } : { ...second, runs: 2, why: [first.why, second.why], attempts }
    }),
  )

// The effort every reviewer runs at, whatever the build session's: the one its agent's definition sets, which Claude
// Code starts it at. Null when the checkout's definition sets none.
const READER_AGENT = '.claude/agents/pinax-reader.md'
export const readerEffort = (root) => readerAgent(root).effort
