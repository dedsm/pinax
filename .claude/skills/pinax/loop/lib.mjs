// lib.mjs: what the build loop's scripts share. Every fact comes from git, the tools and the scripts' own records,
// never from a model's word. Exit statuses, for every step: 0 done, 1 the change failed the step (a verdict),
// 2 refused (out of turn, or a usage error), 3 the loop's own fault (a command it could not start, a crash).
import { spawnSync } from 'node:child_process'
import crypto from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { createRequire } from 'node:module'
import { fileURLToPath } from 'node:url'
import { briefRecord, fixesIn, storyId, storyIds, storyIn } from './mapping.mjs'

export const HERE = path.dirname(fileURLToPath(import.meta.url))
const sax = createRequire(import.meta.url)('./vendor/sax.cjs')
// The loop's config, as the file beside this one has it. A risk row whose paths name another key of it (the loop's row:
// `"paths": "loopPaths"`) takes that key's list, so the loop's paths are one list its check, CI's loop jobs and the
// risk table read alike.
export const config = () => configOf(JSON.parse(fs.readFileSync(path.join(HERE, 'config.json'), 'utf8')))
export const configOf = (cfg) => {
  for (const row of cfg.risk || []) if (typeof row.paths === 'string') row.paths = cfg[row.paths] || []
  return cfg
}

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

// A program run to its end, its argv as given (no shell): its status, its output, and whether it could start at all.
export const run = (argv, { cwd = process.cwd(), input, env, timeout } = {}) => {
  const done = spawnSync(argv[0], argv.slice(1), {
    cwd,
    input,
    env: env || process.env,
    encoding: 'utf8',
    maxBuffer: 256 * 1024 * 1024,
    ...(timeout ? { timeout } : {}),
  })
  return {
    status: done.error ? null : done.status,
    stdout: done.stdout || '',
    stderr: done.stderr || '',
    error: done.error ? String(done.error.message || done.error) : null,
  }
}

export const git = (args, { cwd = process.cwd(), allow = false, input } = {}) => {
  const done = run(['git', ...args], { cwd, input })
  if (done.status !== 0 && !allow) fault(`git ${args.join(' ')} failed: ${(done.stderr || done.error || '').trim()}`)
  return done.status === 0 ? done.stdout.replace(/\n$/, '') : null
}

// A file's bytes as a commit holds it, a binary one's included; null when the commit holds no such file.
export const blobAt = (root, rev, rel) => {
  const done = spawnSync('git', ['show', `${rev}:${rel}`], { cwd: root, maxBuffer: 256 * 1024 * 1024 })
  return done.status === 0 && !done.error ? done.stdout : null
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
// Records oldest first by their `at`, read as times, so a stamp from before the loop kept milliseconds
// ("…:00Z") sorts before one of the same second that keeps them ("…:00.500Z"); a record with no time sorts last.
const timeOf = (r) => {
  const t = Date.parse(r && r.at)
  return Number.isFinite(t) ? t : Infinity
}
export const byTime = (a, b) => {
  const [x, y] = [timeOf(a), timeOf(b)]
  return x === y ? 0 : x < y ? -1 : 1
}

// An estimate as the lines of code and of tests it adds ("about 20 lines of code and 30 of tests", "added" after it
// or not), as the gate measures them; null when it states them otherwise, which the brief names as a gap.
export const estimateOf = (text) => {
  const m = String(text || '').match(/\babout ([\d,]+) lines of code and ([\d,]+) (?:lines )?of tests\b/)
  return m ? { code: Number(m[1].replaceAll(',', '')), tests: Number(m[2].replaceAll(',', '')) } : null
}

// The machine as a run starts: its CPUs' busy and idle time, and its load. `spentSince` gives the run's wall time,
// the busy CPU seconds of every CPU over it (the run's own when nothing else ran, which the load at its start says),
// and the one-minute load at its start and end.
export const machine = () => {
  const cpus = os.cpus()
  const busy = cpus.reduce((n, c) => n + c.times.user + c.times.nice + c.times.sys + c.times.irq, 0)
  return { at: Date.now(), busy, cpus: cpus.length, load: os.loadavg()[0] }
}
export const spentSince = (start) => {
  const end = machine()
  const round = (n, places) => Math.round(n * 10 ** places) / 10 ** places
  return {
    wall_seconds: round((end.at - start.at) / 1000, 3),
    cpu_seconds: round(Math.max(0, end.busy - start.busy) / 1000, 3),
    load: { start: round(start.load, 2), end: round(end.load, 2) },
    cpus: end.cpus,
  }
}

// The branch against its base: the base's commit, where the branch left it, and each commit since, oldest first,
// with its Story: trailer, its tree and the paths it changed (D for a deletion). Once the change has landed and the
// base was fetched, HEAD is in the base: where the branch left it is then the base its push's record names,
// so the change's commits, and its report, are the same after the landing as before it. Pinax has no pull requests:
// the record is push.json, which `push` writes. A brief written since that record starts the next story: the landed
// change is history, and the base is where HEAD is. Given the story asking, one with no brief of its own yet (its brief
// being written) is the next story already: another story's push record is not its base. A story whose pushed head
// went red in CI is not history: its fix is built on that head, HEAD ahead of the base, and the change is the story's
// whole one, told from the base its push left, so its red proof, its gate and its reviews stand for it (AC93).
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
    if (fresh && storyId(path.basename(dir)) !== storyId(story)) continue
    const file = path.join(dir, 'push.json')
    const pull = readJson(file)
    if (!pull?.base || lastBrief > mtime(file)) continue
    if (from === at ? pull.head === at : redHeadsOf(dir).includes(pull.head) && isAncestor(root, pull.head, at)) return pull.base
  }
  return from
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
// the fix of that red run. Null when none.
export const redHeadIn = (dir, list, tip) => {
  const reds = new Set(redHeadsOf(dir))
  return [...list].reverse().find((c) => reds.has(c.sha) && c.sha !== tip)?.sha || null
}
export const head = (root) => git(['rev-parse', 'HEAD'], { cwd: root })

// The base fetched from its remote (the config's base, `<remote>/<branch>`), so a push made elsewhere is known with no
// fetch by hand. A fetch that fails (the remote out of reach) leaves the base as it was.
export const fetchBase = (root, cfg) => {
  const [remote, ...rest] = String(cfg.base).split('/')
  const branch = rest.join('/')
  if (!remote || !branch) return
  run(['git', 'fetch', '--quiet', remote, `+refs/heads/${branch}:refs/remotes/${remote}/${branch}`], {
    cwd: root,
    env: { ...process.env, GIT_TERMINAL_PROMPT: '0' },
    timeout: 120000,
  })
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
// Whether a record made at one head (a review's, a red proof's: its `head` or `commit`, its `base`, its `patch` when it
// kept one) is of the change `from..sha` is now: the same head, or the same patch-id from its base. A proof or a review
// stands through a rebase that leaves the change as it was; the gate, keyed by its commit, runs again on the new head.
export const sameChange = (root, from, record, sha) => {
  const at = record?.head || record?.commit
  if (!at) return false
  if (at === sha) return true
  const theirs = record.patch || patchOf(root, record.base, at)
  return Boolean(theirs) && theirs === patchOf(root, from, sha)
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
export const landing = (root, cfg, story) => {
  const dir = recordsOf(root, cfg, story)
  const pushed = readJson(path.join(dir, 'push.json'))
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => /^gate-[0-9a-f]{40}\.json$/.test(n))
  } catch {
    return null
  }
  const gated = names.map((n) => readJson(path.join(dir, n))).filter((g) => g?.commit && g.ok).sort(byTime).reverse()
  if (!gated.length && !pushed?.head) return null
  fetchBase(root, cfg)
  for (const g of gated) {
    const at = landedAs(root, cfg, g.commit)
    if (at) return pushed?.head === at ? pushed : { head: at, base: null, by: 'hand', built: g.commit }
  }
  return pushed?.head && inBase(root, cfg, pushed.head) ? pushed : null
}
// The patch-id of what one commit changes: its identity through a rebase that leaves it as it was.
export const commitPatch = (root, sha) => patchOf(root, `${sha}^`, sha)
// The commit among `list` (the story's commits since the base) that holds a finding's fix now: the one its answer
// named, or, after a rebase, the one with its patch-id (AC95). Null when the branch holds it neither way: the answer
// is stale.
export const fixNow = (root, list, answer) => {
  if (!answer?.fixed) return null
  if (list.some((c) => c.sha === answer.fixed)) return answer.fixed
  const want = answer.patch || commitPatch(root, answer.fixed)
  return (want && list.find((c) => commitPatch(root, c.sha) === want)?.sha) || null
}
export const commits = (root, from) => {
  const out = git(['log', '--reverse', '--format=%x1e%H%x1f%T%x1f%B%x1f', '--name-status', '--no-renames', `${from}..HEAD`], {
    cwd: root,
  })
  return out
    .split('\x1e')
    .filter((s) => s.trim())
    .map((chunk) => {
      const [sha, tree, body, rest] = chunk.split('\x1f')
      // Its Story: trailer, or the one it carried before D-012, as its ST id (mapping.mjs).
      const trailer = storyIn(body)
      const files = (rest || '')
        .split('\n')
        .map((l) => l.trim())
        .filter(Boolean)
        .map((l) => {
          const [status, ...p] = l.split('\t')
          return { status: status[0], path: p.join('\t') }
        })
      return { sha: sha.trim(), tree, subject: body.split('\n')[0], story: trailer, fixes: fixesIn(body), files }
    })
}
export const dirty = (root) =>
  git(['status', '--porcelain', '--untracked-files=all'], { cwd: root })
    .split('\n')
    .filter(Boolean)
    .map((l) => l.slice(3))

// The records of a story, in the worktree's records folder (git ignores it).
// A run begun before D-012 keeps its records under its old id (tmp/loop/E67/): they are found there, never moved.
export const recordsOf = (root, cfg, story) => {
  const all = storyIds(story).map((id) => path.join(root, cfg.records, id))
  return all.find((dir) => fs.existsSync(dir)) || all[0]
}
export const allRecords = (root, cfg) => path.join(root, cfg.records)
// A run's brief record, one written before D-012 read in the new words (mapping.mjs); `fallback` when it has none.
export const readBrief = (dir, fallback = null) => briefRecord(readJson(path.join(dir, 'brief.json'), fallback))
// The clone's shared git directory, where the loop keeps what every worktree shares and outlives any of them: when the
// retro was last done, and a copy of every run's report (P10).
export const sharedDir = (root) => path.join(git(['rev-parse', '--path-format=absolute', '--git-common-dir'], { cwd: root }), 'pinax-loop')

// A change to the specs alone: commits since the base, every path they change an epic or a docs page (the config's
// specPaths). It goes out with no story, under records of its own named after its first commit's patch-id, so a rebase
// that leaves it as it was keeps them (P11); `others` are the paths that keep a change off that path.
export const SPEC = 'spec-'
export const isSpec = (story) => String(story).startsWith(SPEC)
// What a run is: a feat build of a story, or a change to the specs alone (a retro's proposals, an epic edit). A landed
// story is a feat run that landed: health, the tally's builds and the retro's rhythm count those alone, never a stopped
// run or a specs-only one. A report from before the kind was written is known by its story's name.
export const runKind = (r) => r.kind || (isSpec(r.story) ? 'specs' : 'feat')
export const landedStory = (r) => r.status === 'landed' && runKind(r) === 'feat'
export const specChange = (root, cfg) => {
  const mine = commits(root, base(root, cfg))
  if (!mine.length) return null
  const paths = [...new Set(mine.flatMap((c) => c.files.map((f) => f.path)))].sort()
  const others = paths.filter((p) => !matches(cfg.specPaths || [], p))
  const first = mine[0].sha
  const id = patchOf(root, `${first}^`, first) || first
  return { id: `${SPEC}${id.slice(0, 12)}`, commits: mine, paths, others }
}

// The story the branch builds: a change to the specs alone, by its paths; else the Story: trailer of its last commit
// since the base that has one, else, before any commit, a change to the specs alone gated at HEAD since the latest
// brief (pushed by hand, so no push record names its base), else the story of the latest brief in the records. Commits
// with no story that touch more than the specs are refused, their paths named, whatever brief the records still hold.
export const currentStory = (root, cfg, given) => {
  if (given) return storyId(given)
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
      .map((d) => path.join(allRecords(root, cfg), d, `gate-${at}.json`))
      .filter((f) => fs.existsSync(f) && mtime(f) >= lastBrief)
      .sort((a, b) => mtime(a) - mtime(b))
    if (gated.length) return path.basename(path.dirname(gated[gated.length - 1]))
  }
  if (briefs.length && !spec) return storyId(path.basename(path.dirname(briefs[briefs.length - 1])))
  if (spec) {
    refuse(
      `no story, and no change to the specs alone: ${spec.others.join(', ')} ${spec.others.length > 1 ? 'are' : 'is'} ` +
        'beyond the epics and docs a change with no story may touch: brief its story, or send the specs on their own',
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
// since `since` (milliseconds): each failed check, named by its report's file as the runner names it, never by the
// tool's own suite (ruff's names each file, pytest's is `pytest`), with the first lines of what it found, read with a
// real XML parser. A failure the tool reported says where (its testcase's file or class) and what (its name: a test,
// a rule code) before its text; one the runner wrote for the whole check (its classname the check's id) is its text
// alone. An advisory check's failures fail nothing, and are left out.
export const junitFailures = (dir, since = 0, { lines = 12 } = {}) => {
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => n.endsWith('.xml'))
  } catch {
    return []
  }
  const out = []
  for (const name of names.sort()) {
    const file = path.join(dir, name)
    if (fs.statSync(file).mtimeMs + 1000 < since) continue
    const check = name.replace(/\.xml$/, '')
    const found = []
    let advisory = false
    let testcase = null
    let inside = null
    const parser = sax.parser(true)
    parser.onopentag = ({ name: tag, attributes }) => {
      if (tag === 'property' && attributes.name === 'advisory' && attributes.value === 'true') advisory = true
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
    if (advisory || !found.length) continue
    const findings = found
      .flatMap((f) => {
        const body = (f.text.trim() || f.message).split('\n').map((l) => l.trimEnd()).filter((l) => l.trim())
        return f.head ? [`${f.head}: ${body[0] || f.message}`, ...body.slice(1, 3)] : body
      })
      .filter((l) => l.trim())
    out.push({ check, findings: findings.slice(0, lines), more: Math.max(0, findings.length - lines) })
  }
  return out
}
// The fast checks the config names for a step (precheck.red, precheck.gate), run once through the launcher in `where`
// before the slow work: what each that failed found, from its own report, so a commit message or a lint finding the
// full check would refuse is named in seconds. Empty when they pass, or when the config names none.
export const precheck = (where, cfg, step) => {
  const ids = cfg.precheck?.[step] || []
  if (!ids.length) return { command: null, failures: [] }
  const since = Date.now()
  const args = ['check', ...ids]
  const done = launch(where, cfg, args)
  if (done.status === 0) return { command: args.join(' '), exit: 0, failures: [] }
  const failures = junitFailures(path.join(where, '.run', 'junit'), since)
  const tail = `${done.stdout}\n${done.stderr}`.trim().split('\n').slice(-12)
  return { command: args.join(' '), exit: done.status, failures: failures.length ? failures : [{ check: ids.join(', '), findings: tail, more: 0 }] }
}
export const saidOf = (failures) =>
  failures.map((f) => `${f.check} failed: ${f.findings.join(' | ')}${f.more ? ` (and ${f.more} more lines)` : ''}`)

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
    const hit = paths.filter((p) => matches(row.paths, p))
    if (hit.length) triggers.push({ trigger: row.trigger, level: row.level, paths: hit })
  }
  if (deleted.length && cfg.deletions) triggers.push({ ...cfg.deletions, paths: deleted })
  return { level: triggers.reduce((l, t) => higher(l, t.level), 'low'), triggers }
}

// The story's tests commit: the last of the commits it opens with that hold test paths alone (a commit of tests that
// were not red is followed by another, and red proves that one), with every test path they hold; null before any.
// Given the story's records folder, it is instead the last of them red has a record of, found by its commit, by its
// tree (a tests commit reworded holds the same tests), or, given `patch` (a commit's patch-id from the base), by its
// patch-id (a rebase that leaves the tests as they were): a test fixed in a later tests commit leaves that proof
// standing, and the gate lists the test among those changed since. `count` is always every leading tests commit;
// `index` is where the tests commit is among the story's commits.
export const testsCommitOf = (cfg, mine, dir = null, patch = null) => {
  if (!mine.length) return null
  const testPaths = new RegExp(cfg.testPaths)
  let n = 0
  while (n < mine.length && mine[n].files.every((f) => testPaths.test(f.path))) n++
  const leading = mine.slice(0, Math.max(n, 1))
  let index = leading.length - 1
  let proof = null
  if (dir && n) {
    for (let i = leading.length - 1; i >= 0 && !proof; i--) {
      proof = redRecord(dir, leading[i], patch)
      if (proof) index = i
    }
  }
  const commit = leading[index]
  const paths = [...new Set(leading.flatMap((c) => c.files.filter((f) => f.status !== 'D').map((f) => f.path)))]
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

// Red's record of a tests commit: the one named after it, else one made at a commit with the same tree, else, given
// `patch`, one that kept the same patch-id from its base (the tests commit rebased, its change as it was).
export const redRecord = (dir, commit, patch = null) => {
  const own = readJson(path.join(dir, `red-${commit.sha}.json`))
  if (own) return own
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => /^red-[0-9a-f]{40}\.json$/.test(n))
  } catch {
    return null
  }
  const all = names.map((n) => readJson(path.join(dir, n))).filter(Boolean)
  const same = commit.tree ? all.filter((r) => r.tree === commit.tree) : []
  if (same.length) return same.sort(byTime).pop()
  const want = patch && all.some((r) => r.patch) ? patch(commit.sha) : null
  return (want && all.filter((r) => r.patch === want).sort(byTime).pop()) || null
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
// highest re-rating, lower as well as higher; never below its floors, which a script reads and no one's word moves:
// what the branch's diff triggers as git reports it, and a spec's own `Risk:` sentence in its done check. A brief
// written before stories declared their risk has its own level in the declared one's place.
export const riskNow = (root, cfg, said, mine, rerating = null) => {
  const fromDiff = diffRisk(cfg, mine)
  const spec = said?.risk?.spec || null
  const floor = higher(fromDiff.level, spec || 'low')
  const judged = rerating?.risk || said?.risk?.declared || said?.risk?.level || 'low'
  return { ...(said?.risk || {}), level: higher(judged, floor), diff: fromDiff.level, floor, rerated: rerating?.risk || null, triggers: fromDiff.triggers }
}

// The sizes a story may have, smallest first, as the epics index gives them; past the largest it should have split.
export const SIZES = ['XS', 'S', 'M']

// The project's files: git's list where git is there, else a walk of the tree (a check's copy) that leaves out what
// the config ignores and the folders named.
export const files = (root, cfg, { walk = false, ignored = [] } = {}) => {
  const ignore = [...(cfg.domains?.ignore || []), ...ignored.flatMap((d) => [`${d}/**`, `**/${d}/**`])]
  let list = null
  if (!walk) {
    const out = git(['ls-files', '-z'], { cwd: root, allow: true })
    if (out !== null) list = out.split('\0').filter(Boolean)
  }
  if (list === null) {
    list = []
    const visit = (dir, rel) => {
      for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
        const r = rel ? `${rel}/${e.name}` : e.name
        if (matches(ignore, r) || matches(ignore, `${r}/`)) continue
        if (e.isDirectory()) {
          if (ignored.includes(e.name) || e.name === '.git') continue
          visit(path.join(dir, e.name), r)
        } else if (e.isFile()) list.push(r)
      }
    }
    visit(root, '')
  }
  return list.filter((f) => fs.existsSync(path.join(root, f)) && !matches(ignore, f)).sort()
}

// The domain map: each derived domain once per directory its `each` glob finds, then each declared one. A domain is
// its name, the names Touches may call it by, its path globs and the strings that show another domain depends on it.
export const domains = (cfg, list) => {
  const out = []
  const dirs = new Set()
  for (const f of list) {
    const parts = f.split('/')
    for (let i = 1; i < parts.length; i++) dirs.add(parts.slice(0, i).join('/'))
  }
  for (const rule of cfg.domains?.derived || []) {
    const re = globRe(rule.each)
    for (const dir of [...dirs].sort()) {
      if (!re.test(dir)) continue
      const name = dir.split('/').pop()
      // {ident}: the name as a Rust path segment (pinax-fs → pinax_fs), for the refs that show a crate in use.
      const fill = (s) => s.replaceAll('{name}', name).replaceAll('{ident}', name.replaceAll('-', '_'))
      out.push({
        name: fill(rule.name),
        aliases: (rule.aliases || []).map(fill),
        paths: rule.paths.map(fill),
        refs: (rule.refs || []).map(fill),
      })
    }
  }
  for (const d of cfg.domains?.declared || []) out.push({ aliases: [], refs: [], ...d })
  return out
}
// The loop's own files, as globs: the paths of the domain the retro's config names (EP16's AC20), so the loop is mapped
// once, in the domain map, never in a list of its own.
export const loopGlobs = (cfg) => (cfg.domains?.declared || []).find((d) => d.name === cfg.retro?.domain)?.paths || []
export const inNoDomain = (map, list) => list.filter((f) => !map.some((d) => matches(d.paths, f)))

// The domains a Touches entry names, by its head (what comes before the first colon outside a code span or a
// parenthesis): each name in it (joined by commas or "and") a domain's name or one of its aliases, case and a leading
// "the" aside; a name that carries its path in a parenthesis or a code span is the domain the path is in. Empty when
// the head names none, or names one no domain answers to.
const plain = (s) =>
  String(s)
    .toLowerCase()
    .replace(/^the\s+/, '')
    .replace(/`/g, '')
    .trim()
const headOf = (entry) => {
  let depth = 0
  let code = false
  const text = String(entry)
  for (let i = 0; i < text.length; i++) {
    const c = text[i]
    if (c === '`') code = !code
    else if (!code && c === '(') depth++
    else if (!code && c === ')') depth = Math.max(0, depth - 1)
    else if (!code && !depth && c === ':') return text.slice(0, i)
  }
  return text
}
const byName = (map, name) => map.find((d) => [d.name, ...d.aliases].some((n) => plain(n) === plain(name))) || null
const byPath = (map, named) => {
  const file = named.replace(/^\.\//, '').replace(/\/$/, '')
  return map.find((d) => matches(d.paths, file) || matches(d.paths, `${file}/x`)) || null
}
const bare = (part) => part.replace(/\([^()]*\)|`[^`]*`/g, ' ').replace(/\s+/g, ' ').trim()
export const touchedAll = (map, entry) => {
  // A name that itself holds "and" (the docs and AGENTS.md) is taken whole first.
  const whole = byName(map, bare(headOf(entry)))
  if (whole) return [whole]
  const found = []
  for (const part of headOf(entry).split(/,\s*|\s+and\s+/)) {
    const paths = [...part.matchAll(/\(([^()]*)\)|`([^`]*)`/g)].map((m) => (m[1] ?? m[2]).replace(/`/g, '').trim())
    const d = byName(map, bare(part)) || paths.map((p) => byPath(map, p)).find(Boolean) || null
    if (!d) return []
    if (!found.includes(d)) found.push(d)
  }
  return found
}
export const touched = (map, entry) => touchedAll(map, entry)[0] || null

// Each line of a file's text, for a domain's size.
export const lineCount = (root, file) => {
  try {
    const text = fs.readFileSync(path.join(root, file), 'utf8')
    return text ? text.split('\n').length - (text.endsWith('\n') ? 1 : 0) : 0
  } catch {
    return 0
  }
}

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
// What the JUnit reports a run wrote in a folder since `since` (milliseconds) name: each test case's file, as node's
// reporter gives it (absolute), and each suite and class, as nextest names a test binary (<package>::<binary>). The
// evidence the gate reads of what the full check ran, from the check's own run (P35, AGENTS.md rule 4).
export const junitNames = (dir, since = 0) => {
  const out = { files: new Set(), suites: new Set() }
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => n.endsWith('.xml'))
  } catch {
    return out
  }
  for (const name of names.sort()) {
    const file = path.join(dir, name)
    if (fs.statSync(file).mtimeMs + 1000 < since) continue
    const parser = sax.parser(true)
    parser.onopentag = ({ name: tag, attributes }) => {
      if (tag === 'testsuite' && attributes.name) out.suites.add(attributes.name)
      if (tag !== 'testcase') return
      if (attributes.file) out.files.add(path.resolve(attributes.file))
      if (attributes.classname) out.suites.add(attributes.classname)
    }
    try {
      parser.write(fs.readFileSync(file, 'utf8')).close()
    } catch {
      // A report that cannot be read names nothing: the done command it would have covered runs as before.
    }
  }
  return out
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

// What a role's cache lifetime cost, from its requests ({at, model, usage}, in order): the longest wait between two
// requests (seconds), which a 5-minute cache would not have outlived, and its cache writes as billed (each token at its
// own cache's rate) against all of them at the 5-minute rate. A request of a model with no price adds tokens alone.
export const cacheLifetime = (requests, prices) => {
  const times = requests.map((r) => r.at).filter(Number.isFinite)
  let wait = 0
  for (let i = 1; i < times.length; i++) wait = Math.max(wait, times[i] - times[i - 1])
  const out = { tokens: 0, dollars: 0, at_5m: 0 }
  for (const r of requests) {
    const u = r.usage || {}
    const tokens = u.cache_creation_input_tokens || 0
    const hour = Math.min(tokens, u.cache_creation?.ephemeral_1h_input_tokens || 0)
    out.tokens += tokens
    const p = priceOf(prices, r.model)
    if (!p) continue
    out.dollars += ((tokens - hour) * p.cache_write_5m + hour * p.cache_write_1h) / 1e6
    out.at_5m += (tokens * p.cache_write_5m) / 1e6
  }
  const round = (n) => Math.round(n * 1e4) / 1e4
  return { longest_wait_seconds: Math.round(wait / 1000), cache_writes: { tokens: out.tokens, dollars: round(out.dollars), at_5m: round(out.at_5m) } }
}

// Claude Code's records of this checkout: its project directory under $CLAUDE_CONFIG_DIR/projects (by default
// ~/.claude/projects), named after its path, every character but a letter or a digit made `-`.
export const projectDir = (root) => {
  const home = process.env.CLAUDE_CONFIG_DIR || path.join(process.env.HOME || '', '.claude')
  return path.join(home, 'projects', root.replace(/[^A-Za-z0-9]/g, '-'))
}
export const sessionId = (given) => {
  const id = given || process.env.CLAUDE_CODE_SESSION_ID
  if (!id) refuse('no session: run it in the Claude Code session that built the story, or give --session <id>')
  return id
}

// An agent of the session: its meta and its transcript.
export const agentOf = (root, session, agent) => {
  const folder = path.join(projectDir(root), session, 'subagents')
  const id = agent.replace(/^agent-/, '')
  const transcript = path.join(folder, `agent-${id}.jsonl`)
  if (!fs.existsSync(transcript)) refuse(`no agent ${id} in this session's records (${folder})`)
  return { id, transcript, meta: readJson(path.join(folder, `agent-${id}.meta.json`), {}) }
}

// The JSON an agent's last message ends with, in a ```json fence: what the agent itself said, read from its own
// transcript, never retold. A fence whose JSON does not parse gives no data and the parser's message, so a block that
// is there but broken is told from one that is missing (P29).
export const finalJson = (transcript) => {
  const lines = readLines(transcript)
  for (let i = lines.length - 1; i >= 0; i--) {
    const m = lines[i].message
    if (lines[i].type !== 'assistant' || !m || !Array.isArray(m.content)) continue
    // Its text, and what it handed back to its caller (a subagent may end by a hand-back tool, its report the input).
    const text = m.content
      .map((b) => (b && b.type === 'text' ? b.text : b && b.type === 'tool_use' && /handback/i.test(b.name || '') ? String(b.input?.message || b.input?.report || '') : ''))
      .filter(Boolean)
      .join('\n')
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
