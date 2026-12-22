// records.mjs: the loop's records (each run's report, each retro's entry) written clean and shared through the
// repository, on a branch of origin of their own (the config's recordsBranch), so every machine's tally, health and
// retro count every machine's (D-037). The repository is public and a push is past recall, so a record is cleaned as it
// is written: no path under a home directory, no person's name, no host name, wherever it stood, the machine and the
// checkout it was measured in named by an identity that says neither; and each is read again before its push, which one
// that still holds any of them, an email address or a key never passes. A clone keeps what it recorded in its shared git
// directory; what of that origin's branch lacks waits, whatever kept it back, and goes with the next push. A record from
// before (it does not say it was cleaned) is never pushed but by `records carry --push`.
import crypto from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { HERE, blobAt, blobsOf, ciWaitOf, config, git, oldShape, readJson, readLines, refuse, run, sharedDir, top } from './lib.mjs'

const quoted = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
const quietly = (f) => {
  try {
    return f()
  } catch {
    return null
  }
}

// ---- What a record never holds ----

// What stands where one of them did.
const MARK = { path: '<home path>', host: '<host>', name: '<name>' }
// A key, by the form its issuer gives it: a private key's block, a GitHub, Anthropic or AWS token, and a Cachix one (a
// JSON web token, or a cache's own secret signing key, twice a public one's length). Written here, not taken from a
// scanner: D-037. None asks what stands before it: a key run into a word is a key.
// AWS's secret has no form of its own, only its field's name before it.
const AWS_SECRET = /(?:secret[_\s]?access[_\s]?key|session[_\s]?token)[\\"'\s=:|>]{1,12}[A-Za-z0-9/+=]{20,}/gi
const KEYS = [
  ['a private key', /-----BEGIN (?:[A-Z0-9]+ )*PRIVATE KEY(?: BLOCK)?-----/g],
  ['a GitHub token', /gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}/g],
  ['an Anthropic key', /sk-ant-[A-Za-z0-9_-]{16,}/g],
  ['an AWS key', /(?:AKIA|ASIA)[A-Z0-9]{16}/g],
  ['an AWS key', AWS_SECRET],
  ['a Cachix token', /eyJ[A-Za-z0-9_-]{8,2000}\.[A-Za-z0-9_-]{8,4000}\.[A-Za-z0-9_-]{8,}|-\d{1,9}:[A-Za-z0-9+/]{80,}={0,2}/g],
]
// An address, in any letters, a part of it cleaned already or not. `git@<host>:` and `git@<host>/` are how git names a
// remote, and no one's.
const EMAIL = /(?<![\p{L}\p{N}._%+<>-])(?!git@[\w.<>-]+[:/])[\p{L}\p{N}._%+<>-]+@(?:[\p{L}\p{N}<>-]+\.)+\p{L}{2,}/u
const joined = (res) => new RegExp(`(${res.map((r) => r.source).join('|')})`, 'gi')
const UUID = /\b[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}\b/
const MARKS = new RegExp(Object.values(MARK).map(quoted).join('|'))
// What each pass leaves as it is: a key, whose form is what the push is refused by, and a mark; and for the names a
// session's id and a model's, which name no one (`word`, with the families of models the config prices).
// A path is taken out from where a secret could stand: what is left after its field's name is then read as any text.
const KEPT = { path: joined([...KEYS.map(([, re]) => re).filter((re) => re !== AWS_SECRET), MARKS]), word: (families) => joined([...KEYS.map(([, re]) => re), MARKS, UUID, ...(families.length ? [new RegExp(`claude-(?:${families.map(quoted).join('|')})(?:-\\d+)*(?:\\[\\w+\\])?`)] : [])]) }
const outside = (kept, text, f) => text.split(kept).map((part, i) => (i % 2 ? part : f(part))).join('')
// What stands before a word, or a path, and ends in a letter or a digit though it is none of the word's: a colour as the
// terminal reads it or written out, a character written as an escape (`\n`, `\u002f`, `%2F`). A word may start after one, as
// after what is no letter; the text is never cut at one, since `\alice` is also a name after a backslash.
const AFTER_ESCAPE = '(?<=\\[[0-9;?]{0,20}[a-z]|\\\\(?:u[0-9a-f]{4}|x[0-9a-f]{2}|[0-7]{3}|[a-z0])|%(?:25){0,4}[0-9a-f]{2})'
// A text as what it is written for would read it: its colours gone, its escapes the characters they name.
const decoded = (text) => {
  let out = text
  for (let i = 0; i < 4; i++) {
    const next = out
      .replace(/(?:\x1b|\\(?:x1b|u001b|e|033))\[[0-9;?]*[a-z]/gi, ' ')
      .replace(/\\u([0-9a-f]{4})|\\x([0-9a-f]{2})|%([0-9a-f]{2})/gi, (_, u, x, c) => String.fromCharCode(parseInt(u || x || c, 16)))
      .replace(/\\[nrt]/g, ' ')
      .replace(/\\(["'/\\])/g, '$1')
    if (next === out) break
    out = next
  }
  return out
}

// A person's name is a word of its own, in any case: letters or digits beside it make another word, an underscore none.
const wordsRe = (words) => (words.length ? new RegExp(`(?:(?<![\\p{L}\\p{N}])|${AFTER_ESCAPE})(?:${[...words].sort((a, b) => b.length - a.length).map(quoted).join('|')})(?![\\p{L}\\p{N}])`, 'giu') : null)
// The words of a name, its initials left out: one letter names no one, and is a size here.
const wordsOf = (name) => String(name || '').normalize('NFC').split(/[^\p{L}\p{N}]+/u).filter((w) => [...w].length > 1 && /\p{L}/u.test(w))
// The names the prose check refuses, read from its own list (each row's pattern, `|`, then what it names), as the base
// has it; a list with no such row is a check this no longer reads, and stops the step rather than publish its names.
const PROSE = 'scripts/check.d/prose'
const proseNames = (root, cfg) => {
  const text = blobAt(root, cfg.base, PROSE)?.toString('utf8') ?? quietly(() => fs.readFileSync(path.join(root, PROSE), 'utf8'))
  if (text === null) return []
  const rows = [...text.matchAll(/^\s*'(.+?)\|a person/gm)].map((m) => m[1].replace(/\\b/g, ' '))
  if (!rows.length) throw new Error(`${PROSE} holds no row of persons' names this reads: no record is written until it does`)
  return rows.flatMap(wordsOf)
}

// Each word the config holds as a key or a whole value: a model, an effort, a check's name.
const configWords = (cfg) => {
  const words = new Set()
  JSON.stringify(cfg, (key, value) => {
    for (const w of [key, value]) if (typeof w === 'string' && /^[\w./:-]+$/.test(w)) words.add(w)
    return value
  })
  return [...words]
}
const familiesOf = (cfg) => [...new Set(configWords(cfg).map((w) => /^claude-([a-z]+)-\d/.exec(w)?.[1]).filter(Boolean))]
// The loop's own words: what its code and its config write as a field or a value (a role, a step, a size), the code's
// comments aside. A key, or a whole value, that is one of them, or a path of them (a phase's, `scripts/check.d/loop`), is the loop's whoever is named so, and the measures read it; in a sentence it is a
// name as any other.
const ownWords = (cfg, names) => {
  const words = new Set(configWords(cfg).flatMap((w) => w.split(/[:/.]/)).filter(Boolean))
  for (const file of fs.readdirSync(HERE).filter((n) => n.endsWith('.mjs'))) {
    const code = fs.readFileSync(path.join(HERE, file), 'utf8').replace(/^\s*\/\/.*$/gm, '')
    for (const [w] of code.matchAll(/[A-Za-z_][A-Za-z0-9_]*/g)) words.add(w)
  }
  const taken = new Set(names.map((n) => n.toLowerCase()))
  return new Set([...words].filter((w) => !taken.has(w.toLowerCase())))
}

// Up to the next space or quote, an escaped space in it: more of a path than less.
const REST = '(?:\\\\\\s|[^\\s"\'`<>])*'
const pathsRe = (homes) => {
  // A separator as Unix, Windows, a string (`\/`, `\u002f`, `\x2f`) and an address (`%2F`) write it, doubled or not. Each run
  // here is bounded: a record holds what a program printed, however long, and a run without end is tried from each start.
  const sep = '(?:/|\\\\(?:u00(?:2f|5c)|x(?:2f|5c))?|%(?:25){0,4}(?:2f|5c)){1,8}'
  const segment = '[^\\s/\\\\%"\'`<>]+'
  const own = (h) => `${h.split('/').map(quoted).join(sep)}(?![\\w-])${REST}`
  const forms = [
    ...homes.map(own),
    `(?:[A-Za-z]:)?${sep}(?:${segment}${sep}){0,40}(?:home|users)${sep}${segment}${REST}`,
    `/root(?![\\w.-])${REST}`,
    `~(?:[A-Za-z_][\\w.-]*)?/${REST}`,
    `\\$(?:HOME|\\{HOME\\})(?![\\w])${REST}`,
    // As Claude Code names a project's folder after its path.
    '-(?:home|Users)-[\\w-]+',
  ]
  // Where a path starts: never inside a relative one (docs/home/x), but after an option (-I/home/x), or up from a folder
  // (../../home/x). The user's own home, two folders deep or more, is no part of any other path: it is taken anywhere.
  const anywhere = homes.filter((h) => h.split('/').length > 2).map(own)
  return new RegExp([`(?:(?<![\\w.])|${AFTER_ESCAPE}|(?<=(?:^|[\\s"'=])--?[A-Za-z][\\w-]{0,40}))(?:\\.\\.(?:/\\.\\.){0,40})?(?:${forms.join('|')})`, ...anywhere].join('|'), 'gi')
}

// ---- What a machine and a checkout are called ----

// The secret a machine keeps for the loop in its user's state folder, made once and never published: an identity made
// with it is the same from run to run and in every clone of the machine, says nothing of what it names, and is no other
// machine's, whatever their checkouts are called.
const secretOf = () => {
  const dir = path.join(process.env.XDG_STATE_HOME || path.join(os.homedir(), '.local', 'state'), 'pinax-loop')
  const file = path.join(dir, 'identity')
  const read = () => quietly(() => fs.readFileSync(file, 'utf8').trim()) || null
  if (read()) return read()
  fs.mkdirSync(dir, { recursive: true })
  // Written whole beside it, then linked: of two runs that make it at once, one's stands and both read it.
  const own = `${file}.${process.pid}`
  fs.writeFileSync(own, `${crypto.randomBytes(32).toString('hex')}\n`, { mode: 0o600 })
  quietly(() => fs.linkSync(own, file))
  fs.rmSync(own, { force: true })
  if (!read()) throw new Error(`the machine's identity could not be kept at ${file}`)
  return read()
}
let secret = null
const identity = (kind, what) => `${kind}-${crypto.createHmac('sha256', (secret ??= secretOf())).update(`${kind}\0${what}`).digest('hex').slice(0, 16)}`
const IDENTITY = /^machine-[0-9a-f]{16}$/
const machineId = (id) => (IDENTITY.test(id) ? id : identity('machine', id === os.hostname() ? '' : id))
const checkoutId = (at) => (path.isAbsolute(at) ? identity('checkout', at) : at)
// Whether a kept check was measured in this checkout of this machine: by its identity, or by its path in a record this
// checkout holds from before.
export const sameCheckout = (root, checkout) => checkout === root || checkout === checkoutId(root)
// A report as this machine reads its own from before: its machine and checkouts under the identities it now writes.
const identified = (r) => {
  const own = (s) => s && typeof s === 'object' && (s.machine?.id === os.hostname() || path.isAbsolute(String(s.checkout || '')))
  if (!Array.isArray(r.suite) || !r.suite.some(own)) return r
  return { ...r, suite: r.suite.map((s) => (own(s) ? { ...s, ...(typeof s.checkout === 'string' ? { checkout: checkoutId(s.checkout) } : {}), ...(s.machine?.id === os.hostname() ? { machine: { ...s.machine, id: machineId(s.machine.id) } } : {}) } : s)) }
}

// ---- Cleaning, and reading what is left ----

// Whose names, hosts and homes this machine's records could hold: the git identity's name, by whatever gives it, the
// account's, the names the prose check refuses; the machine's host name, whole and short; the user's home.
export const whoOf = (root, cfg) => {
  const ident = (key) => (git(['var', key], { cwd: root, allow: true }) || '').replace(/\s*<[^<>]*>[^<>]*$/, '')
  const prose = proseNames(root, cfg)
  const account = quietly(() => os.userInfo())
  const names = [ident('GIT_AUTHOR_IDENT'), ident('GIT_COMMITTER_IDENT'), git(['config', 'user.name'], { cwd: root, allow: true }), run(['id', '-un']).stdout.trim() || account?.username, process.env.USER, process.env.LOGNAME].flatMap(wordsOf)
  const homes = [os.homedir(), process.env.HOME, account?.homedir].filter((h) => h && path.isAbsolute(h)).map((h) => h.replace(/\/+$/, '')).filter(Boolean)
  return { root, names: wordsRe([...new Set([...names, ...prose].map((n) => n.toLowerCase()))]), hosts: hostsRe([os.hostname()]), paths: pathsRe([...new Set(homes)].sort((a, b) => b.length - a.length)), own: ownWords(cfg, prose), kept: KEPT.word(familiesOf(cfg)) }
}
const hostsRe = (hosts) => wordsRe([...new Set(hosts.flatMap((h) => [h, h.split('.')[0]]))].filter((h) => h.length > 1 && /\p{L}/u.test(h)))
// The passes over a text, each what it takes out, in order: a path holds names, and a host name may.
const PASSES = [
  [
    'a path under a home directory',
    (who, text) =>
      outside(KEPT.path, text, (part) =>
        // A path in the checkout is told from its root, as git tells it.
        part.replaceAll(`${who.root}/`, '').replace(who.paths, (m) => `${MARK.path}${/[.,;:!?)\]}]*$/.exec(m)[0]}`),
      ),
  ],
  ['a host name', (who, text) => (who.hosts ? outside(who.kept, text, (part) => part.replace(who.hosts, MARK.host)) : text)],
  ["a person's name", (who, text) => (who.names ? outside(who.kept, text, (part) => part.replace(who.names, MARK.name)) : text)],
]
// Whether a value, or a key (`review run`, `reviewer:general`), is made of the loop's own words alone.
const isOwn = (who, text, key) => text.split(key ? /[:/. ]/ : /[:/.]/).every((w) => who.own.has(w))
// A text cleaned, and what was in it.
const cleanText = (who, text, key = false) => {
  let out = text.normalize('NFC')
  const held = []
  for (const [what, pass] of PASSES) {
    const next = isOwn(who, out, key) ? out : pass(who, out)
    if (next !== out) held.push(what)
    out = next
  }
  return { out, held }
}
// What a cleaned text still holds that is never taken out: an address, a key, and what only its reader would see, a path or a
// name an escape hides in (`%41da`), told from the text as it is read.
const unsafeIn = (who, text) => {
  const read = decoded(text)
  const hidden = read === text ? [] : cleanText(who, read).held
  return [...(EMAIL.test(read) ? ['an email address'] : []), ...KEYS.filter(([, re]) => text.search(re) >= 0 || read.search(re) >= 0).map(([what]) => what), ...hidden]
}

// A record cleaned (`record`), each field something was taken from (`cleaned`), and each that still holds what no record
// may (`unsafe`), a field named by its path and never by what it holds. A key is cleaned as a value is, the loop's own
// words left; two that come out alike are both kept.
export const cleanRecord = (who, record) => {
  const cleaned = []
  const unsafe = []
  // The hosts a record of another machine, or of this one under another name, says it was measured on.
  const seen = []
  const machines = (v) => {
    if (!v || typeof v !== 'object') return
    if (typeof v.machine?.id === 'string' && !IDENTITY.test(v.machine.id)) seen.push(v.machine.id)
    Object.values(v).forEach(machines)
  }
  machines(record)
  const as = seen.length ? { ...who, hosts: hostsRe([os.hostname(), ...seen]) } : who
  const text = (value, field, key = false) => {
    const { out, held } = cleanText(as, value, key)
    for (const what of held) cleaned.push({ field, what })
    for (const what of unsafeIn(as, out)) unsafe.push({ field, what })
    return out
  }
  const walk = (value, field, key, parent) => {
    if (typeof value === 'string') {
      const named = key === 'checkout' && path.isAbsolute(value) ? checkoutId(value) : key === 'id' && parent === 'machine' ? machineId(value) : null
      if (named === null) return text(value, field)
      if (named !== value) cleaned.push({ field, what: key === 'id' ? 'a host name' : 'a path under a home directory' })
      return named
    }
    if (Array.isArray(value)) return value.map((v, i) => walk(v, `${field}[${i}]`, null, key))
    if (!value || typeof value !== 'object') return value
    const taken = new Set()
    return Object.fromEntries(
      Object.entries(value).map(([k, v]) => {
        let name = text(k, `${field || 'the record'} (a key of it)`, true)
        while (taken.has(name)) name += '+'
        taken.add(name)
        const shown = unsafeIn(as, name).length ? '<key>' : name
        return [name, walk(v, field ? `${field}.${shown}` : shown, k, key)]
      }),
    )
  }
  return { record: { ...walk(record, '', null, null), cleaned: true }, cleaned, unsafe }
}
// What a record about to be pushed still holds: what cleaning it again would take out, and what is never cleaned.
const heldBy = (who, record) => {
  const { cleaned, unsafe } = cleanRecord(who, record)
  return [...cleaned, ...unsafe]
}
const heldText = (held) => Object.entries(Object.groupBy(held, (h) => h.field)).map(([field, xs]) => `${field} holds ${[...new Set(xs.map((x) => x.what))].join(' and ')}`).join('; ')

// ---- Where records are kept ----

const slug = (s) => String(s).replace(/[^\w.-]+/g, '-')
const textOf = (record) => `${JSON.stringify(record, null, 2)}\n`
// When a build landed: its merge's time, whenever it was reported; a report from before names none, and counts by its own.
export const landedAt = (r) => Date.parse(r.landed_at || r.at)
const later = (a, b) => Date.parse(a?.at) > Date.parse(b?.at)
const retroKey = (r) => `${r.at}\0${r.agent || ''}`
const runKey = (r) => `${r.story}\0${r.session || r.at || ''}`
const reportName = (r) => `${slug(r.story)}--${slug(r.session || r.at)}`
const RETROS = 'retros.jsonl'
// A record as it is shared: its path on the branch, one file each so two machines' never meet in one, and its name here.
const reportEntry = (record, file) => ({ path: `reports/${reportName(record)}.json`, name: reportName(record), file, record })
const retroEntry = (record, file) => ({ path: `retros/${slug(record.at)}--${slug(record.agent || 'retro')}.json`, name: `the retro of ${slug(record.at)}`, file, record })

const branchOf = (cfg) => {
  const remote = String(cfg.base).split('/')[0]
  return { remote, branch: cfg.recordsBranch, ref: `refs/remotes/${remote}/${cfg.recordsBranch}`, name: `${remote}/${cfg.recordsBranch}` }
}
const reach = (root, args, seconds = 30) => run(['git', ...args], { cwd: root, env: { ...process.env, GIT_TERMINAL_PROMPT: '0' }, timeout: seconds * 1000 })
// Git's last word on why, a credential in an address left out.
const saidBy = (done) => ((done.stderr || done.error || '').trim().split('\n').filter((l) => !/^hint:/.test(l)).pop() || 'no answer').replace(/\/\/[^/@\s]*@/g, '//').trim()
// The branch as origin has it, brought here: `why` when origin cannot be reached; an origin with no such branch yet is
// one that holds no record.
export const fetchRecords = (root, cfg) => {
  const { remote, branch, ref } = branchOf(cfg)
  const done = reach(root, ['fetch', '--quiet', '--no-tags', remote, `+refs/heads/${branch}:${ref}`])
  if (done.status === 0) return { why: null }
  // Refused for want of the branch, or unreachable: one that gave no answer in its time is not asked twice.
  if (done.status === null || reach(root, ['ls-remote', '--exit-code', remote, `refs/heads/${branch}`]).status !== 2) return { why: saidBy(done) }
  git(['update-ref', '-d', ref], { cwd: root, allow: true })
  return { why: null }
}
// The branch's records as last fetched, each with its path and blob.
const onBranch = (root, cfg) => {
  const { ref, name } = branchOf(cfg)
  const tip = git(['rev-parse', '--verify', '-q', ref], { cwd: root, allow: true })
  if (!tip) return { tip: null, held: [] }
  const listed = (git(['ls-tree', '-r', '-z', tip], { cwd: root }) || '')
    .split('\0')
    .map((l) => /^\d+ blob ([0-9a-f]+)\t((?:reports|retros)\/.+\.json)$/.exec(l))
    .filter(Boolean)
  const blobs = blobsOf(root, listed.map(([, oid]) => oid))
  return { tip, held: listed.map(([, oid, at], i) => ({ path: at, oid, file: `${name}:${at}`, record: quietly(() => JSON.parse(blobs[i].toString('utf8'))) })).filter((h) => h.record && typeof h.record === 'object') }
}

// This clone's own reports: each in a checkout of it (`where`, its records beside it), then each kept in its shared git
// directory.
const localReports = (root, cfg) => {
  const trees = (git(['worktree', 'list', '--porcelain'], { cwd: root, allow: true }) || '').split('\n').filter((l) => l.startsWith('worktree ')).map((l) => l.slice('worktree '.length))
  const kept = path.join(sharedDir(root), 'reports')
  const names = (dir) => quietly(() => fs.readdirSync(dir).sort()) || []
  const files = [
    ...[...new Set([root, ...trees])].flatMap((tree) => names(path.join(tree, cfg.records)).map((n) => ({ where: tree, file: path.join(tree, cfg.records, n, 'report.json') }))),
    ...names(kept).filter((n) => n.endsWith('.json')).map((n) => ({ where: kept, file: path.join(kept, n) })),
  ]
  const seen = new Set()
  return files.flatMap(({ where, file }) => {
    const real = quietly(() => fs.realpathSync(file))
    if (!real || seen.has(real)) return []
    seen.add(real)
    const record = readJson(file)
    return record && typeof record === 'object' ? [{ where, file, record }] : []
  })
}
// Every run a clone knows, once each, by its story and its session, its latest report: this clone's own first, then the
// branch's as last fetched (`shared`, unless it is false). One in a shape from before is named in `passedOver`, never
// counted.
export const runsOf = (root, cfg, { passedOver = [], shared = true } = {}) => {
  const runs = new Map()
  const theirs = shared ? onBranch(root, cfg).held.filter((h) => h.path.startsWith('reports/')).map((h) => ({ where: h.file, ...h })) : []
  for (const f of [...localReports(root, cfg), ...theirs]) {
    const why = oldShape(f.record)
    if (why) {
      passedOver.push({ file: f.file, why })
      continue
    }
    const was = runs.get(runKey(f.record))
    if (!was || later(f.record, was.record)) runs.set(runKey(f.record), f)
  }
  return [...runs.values()].map((f) => ({ ...f, record: identified(f.record) }))
}
// Every retro held on any machine, oldest first.
export const retrosOf = (root, cfg, { shared = true } = {}) => {
  const all = [...readLines(path.join(sharedDir(root), RETROS)), ...(shared ? onBranch(root, cfg).held.filter((h) => h.path.startsWith('retros/')).map((h) => h.record) : [])]
  return [...new Map(all.reverse().map((r) => [retroKey(r), r])).values()].sort((a, b) => (Date.parse(a.at) || 0) - (Date.parse(b.at) || 0))
}
// A build's own minutes (P22): its run's, less what it waited on CI from push to the verdict. A report from before
// records none: its wait is read from its story's events where a checkout still holds them, else it counts whole.
export const buildMinutesOf = (root, cfg, r) => {
  if (Number.isFinite(r.usage?.build_minutes)) return r.usage.build_minutes
  if (!Number.isFinite(r.usage?.minutes)) return null
  if (r.build_minutes_read === undefined) {
    const file = [r.where, root].map((w) => w && path.join(w, cfg.records, r.story, 'events.jsonl')).find((f) => f && fs.existsSync(f))
    const start = Date.parse(r.span?.start || '')
    const end = Date.parse(r.span?.end || '')
    const inside = (t) => Number.isFinite(t) && (!Number.isFinite(start) || t >= start) && (!Number.isFinite(end) || t <= end)
    r.build_minutes_read = file ? Math.round(Math.max(0, r.usage.minutes - ciWaitOf(readLines(file), inside)) * 10) / 10 : r.usage.minutes
  }
  return r.build_minutes_read
}

// A run's report, or a retro's entry, kept in the clone's shared git directory, cleaned by the step that made it.
export const keepReport = (root, record) => {
  const file = path.join(sharedDir(root), 'reports', `${reportName(record)}.json`)
  fs.mkdirSync(path.dirname(file), { recursive: true })
  fs.writeFileSync(file, textOf(record))
}
export const keepRetro = (root, record) => {
  fs.mkdirSync(sharedDir(root), { recursive: true })
  fs.appendFileSync(path.join(sharedDir(root), RETROS), `${JSON.stringify(record)}\n`)
}

// ---- Pushing ----

// Of the entries given, those the branch lacks, or holds an earlier report of; one of the same time stands as the branch
// has it, so what was taken out of it there by hand is never put back.
const lacking = (entries, held) => {
  const there = new Map(held.map((h) => [h.path, h]))
  return entries.filter((e) => {
    const h = there.get(e.path)
    return !h || later(e.record, h.record)
  })
}
// What this clone recorded that waits for the branch: its records that say they were cleaned, less those it holds.
const waitingIn = (root, held) => {
  const kept = path.join(sharedDir(root), 'reports')
  const retros = path.join(sharedDir(root), RETROS)
  const reports = (quietly(() => fs.readdirSync(kept)) || []).filter((n) => n.endsWith('.json')).sort().map((n) => path.join(kept, n)).map((f) => ({ f, r: readJson(f) })).filter(({ r }) => r?.cleaned === true && r.story)
  return lacking([...reports.map(({ f, r }) => reportEntry(r, f)), ...readLines(retros).filter((r) => r.cleaned === true && r.at).map((r) => retroEntry(r, retros))], held)
}
// A commit of the entries on the branch's tip (none: the branch's first, which no other history leads to), made beside
// the checkout, its index and HEAD untouched. It names no one: its author is the loop, its time is in UTC.
const commitOf = (root, tip, entries) => {
  const index = path.join(sharedDir(root), `index-${process.pid}`)
  const own = { ...process.env, GIT_INDEX_FILE: index, TZ: 'UTC' }
  for (const who of ['AUTHOR', 'COMMITTER']) Object.assign(own, { [`GIT_${who}_NAME`]: 'pinax loop', [`GIT_${who}_EMAIL`]: 'loop@pinax.invalid' })
  const made = (args, input) => {
    const done = run(['git', ...args], { cwd: root, env: own, input })
    if (done.status !== 0) throw new Error(`git ${args[0]} failed: ${saidBy(done)}`)
    return done.stdout.trim()
  }
  fs.mkdirSync(sharedDir(root), { recursive: true })
  try {
    made(tip ? ['read-tree', tip] : ['read-tree', '--empty'])
    const rows = entries.map((e) => `100644 ${made(['hash-object', '-w', '--stdin'], textOf(e.record))}\t${e.path}\n`)
    made(['update-index', '--add', '--index-info'], rows.join(''))
    return made(['commit-tree', made(['write-tree']), ...(tip ? ['-p', tip] : []), '-m', `records: ${entries.length === 1 ? entries[0].name : `${entries.length} records`}`])
  } finally {
    fs.rmSync(index, { force: true })
  }
}
// The records that wait, and those given beside them, pushed to the branch: each read again first, one that holds what
// no record may left out and named. A push another clone's came before is made again on what that one left; one origin
// refuses, or that cannot reach it, leaves the records waiting, and never fails the step that recorded.
const TRIES = 8
export const shareRecords = (root, cfg, more = []) => {
  const { remote, branch, ref } = branchOf(cfg)
  const who = whoOf(root, cfg)
  const leftOf = ({ held }) => [...new Map([...lacking(more, held), ...waitingIn(root, held)].map((e) => [e.path, e])).values()]
  let on = onBranch(root, cfg)
  let why = null
  let pushed = []
  let last
  // Whatever git fails at here, a full disk or another program's lock, the records are kept and wait as for a refusal.
  try {
    for (let i = 0; i < TRIES; i++) {
      why = fetchRecords(root, cfg).why
      if (why) break
      on = onBranch(root, cfg)
      // The push before this one was refused though nothing came before it: trying again would be refused again.
      if (last && last.tip === on.tip) {
        why = last.why
        break
      }
      const due = leftOf(on).filter((e) => !heldBy(who, e.record).length)
      if (!due.length) break
      const commit = commitOf(root, on.tip, due)
      const done = reach(root, ['push', '--quiet', remote, `${commit}:refs/heads/${branch}`], 120)
      if (done.status === 0) {
        pushed = due
        // The clone's own name for the branch, which the next fetch sets when a lock keeps it from being set here.
        git(['update-ref', ref, commit], { cwd: root, allow: true })
        break
      }
      last = { tip: on.tip, why: saidBy(done) }
      why = last.why
    }
  } catch (e) {
    why = String(e.message || e).split('\n')[0]
  }
  const left = leftOf({ held: [...on.held, ...pushed] }).map((e) => ({ ...e, held: heldBy(who, e.record) }))
  return { pushed, waiting: left.filter((e) => !e.held.length), refused: left.filter((e) => e.held.length), why }
}
const namesOf = (entries) => entries.map((e) => e.name).join(', ')
const refusedText = (refused) => refused.map((e) => `records: ${e.name} is not pushed, and never will be while ${heldText(e.held)}: clean it in ${e.file}`)
// What a step that recorded says of its push.
export const shareText = (cfg, { pushed, waiting, refused, why }) =>
  [
    ...(pushed.length ? [`records: ${namesOf(pushed)} pushed to ${branchOf(cfg).name}`] : []),
    ...(waiting.length ? [`records: ${namesOf(waiting)} waits in this clone (${why || 'not pushed yet'}): it goes with the next one that is pushed`] : []),
    ...refusedText(refused),
  ].join('\n')
// The records as the tally, health and the retro read them: fetched first, and what to say when a count may be behind.
export const readRecords = (root, cfg) => {
  const { why } = fetchRecords(root, cfg)
  const waiting = waitingIn(root, onBranch(root, cfg).held)
  const text = [
    ...(why ? [`records: origin could not be reached (${why}): this counts what the clone has, and may be behind`] : []),
    ...(waiting.length ? [`records: ${namesOf(waiting)} not on ${branchOf(cfg).name} yet: another clone's count may be behind`] : []),
  ].join('\n')
  return { data: { branch: branchOf(cfg).name, behind: Boolean(why), waiting: waiting.map((e) => e.name) }, text }
}

// ---- What a clone recorded before ----

// `records carry`: this clone's records the branch lacks, from before they were shared, cleaned as a new one is, each
// written whole where a person reads it, and pushed only with --push. A build's own minutes are written into its report:
// the events they were told from stay in the checkout.
export const records = async (args) => {
  const [sub, ...flags] = args
  if (sub !== 'carry' || flags.some((f) => f !== '--push')) refuse('usage: records carry [--push]')
  const root = top()
  const cfg = config()
  const { name } = branchOf(cfg)
  const who = whoOf(root, cfg)
  const { why } = fetchRecords(root, cfg)
  const passedOver = []
  const reports = runsOf(root, cfg, { passedOver, shared: false }).map(({ where, file, record }) => {
    const minutes = buildMinutesOf(root, cfg, { ...record, where })
    const whole = Number.isFinite(minutes) && !Number.isFinite(record.usage.build_minutes) ? { ...record, usage: { ...record.usage, build_minutes: minutes } } : record
    const c = cleanRecord(who, whole)
    return { ...reportEntry(c.record, file), ...c }
  })
  const retros = retrosOf(root, cfg, { shared: false }).map((r) => {
    const c = cleanRecord(who, r)
    return { ...retroEntry(c.record, path.join(sharedDir(root), RETROS)), ...c }
  })
  const due = lacking([...reports, ...retros], onBranch(root, cfg).held)
  const good = due.filter((e) => !e.unsafe.length)
  const refused = refusedText(due.filter((e) => e.unsafe.length).map((e) => ({ ...e, held: e.unsafe })))
  const count = (xs, what) => `${xs.length} ${what}${xs.length === 1 ? '' : 's'}`
  const counts = (xs) => [count(xs.filter((e) => e.record.story), 'report'), count(xs.filter((e) => !e.record.story), 'retro')].join(' and ')
  const behind = why ? [`records: origin could not be reached (${why}): what ${name} holds may be behind`] : []
  const passed = passedOver.length ? [`left in the clone, in a shape no tally reads: ${passedOver.map((p) => p.file).join(', ')}`] : []
  if (flags.length) {
    if (!good.length) return { text: [...behind, `nothing to carry: ${name} holds every record this clone may publish`, ...refused, ...passed].join('\n') }
    const done = shareRecords(root, cfg, good)
    const left = lacking(good, [...onBranch(root, cfg).held, ...done.pushed])
    return {
      status: left.length ? 1 : 0,
      text: [left.length ? `not carried: ${counts(left)} (${done.why || 'refused'}): run it again` : `carried ${counts(good)} onto ${name}`, ...refused, ...passed].join('\n'),
    }
  }
  const dir = path.join(root, cfg.records, 'carry')
  fs.rmSync(dir, { recursive: true, force: true })
  for (const e of good) {
    fs.mkdirSync(path.dirname(path.join(dir, e.path)), { recursive: true })
    fs.writeFileSync(path.join(dir, e.path), textOf(e.record))
  }
  const line = (e) => {
    const r = e.record
    const what = r.story ? `${r.kind} ${r.status}, ${String(r.at).slice(0, 10)}, $${r.usage?.dollars ?? '?'}, ${r.usage?.build_minutes ?? '?'} build min` : `${(r.proposals || []).length} proposals`
    return `  ${e.name}: ${what}; cleaned: ${[...new Set(e.cleaned.map((c) => `${c.field} (${c.what})`))].join(', ') || 'nothing'}`
  }
  return {
    data: { publish: good.map((e) => e.path), refused: due.length - good.length },
    text: [
      ...behind,
      ...(good.length
        ? [`${counts(good)} of this clone would be published on ${name}, which is public and past recall:`, ...good.map(line), `Each is written whole, as it would go, in ${dir} : read them, then run records carry --push. Nothing was pushed.`]
        : [`nothing to carry: ${name} holds every record this clone may publish`]),
      ...refused,
      ...passed,
    ].join('\n'),
  }
}
