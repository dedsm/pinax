export const meta = {
  name: 'review',
  description: 'Reviews one change: read-only lenses chosen by its size and its risk run in parallel, one verifier keeps or drops each finding against the code, then the checks run',
  whenToUse: 'Called by /pinax:review and by the feat workflow; not run directly.',
  phases: [{ title: 'Diff' }, { title: 'Lenses' }, { title: 'Verify' }, { title: 'Checks' }],
}

// args: {checkout, runDir, size, risk, target, story?, passed?}
//   checkout, runDir, story: absolute paths. runDir need not exist (feat hands review <its run dir>/review-<n>, which
//   nobody makes): run.sh makes it, and the diff is written there.
//   size: XS, S or M, the epic's size; it picks the size's lenses (LENSES).
//   risk: {level, triggers?}, as feat's triage rated it: level low, medium or high; triggers the risk triggers found
//   (each a string, from feat's fixed list, with where), none when omitted. Any trigger adds the risk's lenses
//   (RISK_LENSES): the review takes the union. Every lens is told the risk and its triggers.
//   target: "local" (uncommitted changes, untracked files included) or "<base>...<head>" (a committed range).
//   passed: from feat only, its last full check that passed ({label, hash}) and the working tree's hash (TREE_HASH)
//   it passed on. Review changes nothing: while the tree's hash is still that one, it reports that check as reused
//   instead of running it again; run alone, or on any other hash, it runs the check.
// The result gives, beside the findings and the checks, the timing of each lens, the verifier and each command run
// ({step, phase, model, effort, start, end}, a command's exit, verdict and load too), which feat carries into its
// report; each agent runs on the model and at the effort its role's row of ROLES names (Proofhouse's M0.01i). Its rules
// are tested offline by workflows/test/run.mjs.

// The lenses by size, and those any risk trigger adds.
const LENSES = {
  XS: ['correctness'],
  S: ['correctness', 'docs'],
  M: ['correctness', 'docs', 'architecture'],
}
const RISK_LENSES = ['security']
const RISKS = ['low', 'medium', 'high']
const FOCUS = {
  correctness:
    'Does the change do what the story and its epic say, and nothing else? Wrong behaviour, missed cases, broken error paths, tests that pass without proving the criterion, and a done check that would not hold.',
  security:
    'Secrets printed, logged or passed where they should not be; commands built from untrusted input; files read or written outside the worktree; file system, process, clock or network calls outside an adapter crate; plaintext that could reach the git history of a store, or a commit gate, hook or check made weaker; anything that would let a PR change what judges it. Look hardest where the risk triggers point.',
  docs: 'Docs in the same change: every behaviour, command or file the change adds or alters is described in docs/ or the README, and nothing documented is now false.',
  architecture:
    'The change against AGENTS.md, docs/design/architecture/architecture.toml and the patterns: each context reads another only through its public surface and only as the declaration allows, the domain is free of I/O and reaches outside systems through ports with one adapter each, one purpose per change, ready-made crates before our own code, a failing fixture for every conformance check. Also whether a test forced a design the story did not ask for: a test that pins down an internal function, a call order or a private file where the story names only a command or the public API of a crate, and the code bent to fit it.',
}
const SEVERITIES = ['critical', 'high', 'medium', 'low']
// Each agent role's model and effort (Proofhouse's M0.01i), as feat.js's ROLES give feat's: each lens its own (opus
// where judgment matters, sonnet for the docs), the verifier opus, and the relay, which only starts run.sh, polls it and
// reads its runs' output (the diff, the tree's hash, the checks), sonnet: haiku did not recover when a command-output
// filter cut what it read. Each step of the result's timing records its agent's.
const ROLES = {
  lenses: {
    correctness: { model: 'opus', effort: 'high' },
    docs: { model: 'sonnet', effort: 'medium' },
    architecture: { model: 'opus', effort: 'high' },
    security: { model: 'opus', effort: 'high' },
  },
  verifier: { model: 'opus', effort: 'high' },
  runner: { model: 'sonnet', effort: 'low' },
}

const str = { type: 'string' }
const obj = (properties, required = Object.keys(properties)) => ({ type: 'object', properties, required })
// Each agent that reads stamps its own start and end (STAMPING), since the Workflow runtime refuses a clock: the
// result's timing gives each lens's and the verifier's. The commands (the diff, the tree's hash, the checks) run through
// run.sh, which stamps each run and gives the load after it; one agent relays its result and the reads asked of it, in
// feat's RUNS shape (feat.js declares the same).
const RUNS = {
  type: 'object',
  properties: {
    final: { type: 'boolean' },
    count: { type: 'integer' },
    digest: { type: 'string' },
    sig: { type: 'string' },
    runs: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          n: { type: 'integer' },
          command: { type: 'string' },
          verdict: { type: 'string', enum: ['done', 'hung', 'timed out'] },
          exit: { type: 'integer' },
          bytes: { type: 'integer' },
          load: { type: 'string' },
          start: { type: 'string' },
          end: { type: 'string' },
          output_file: { type: 'string' },
        },
        required: ['n', 'command', 'verdict', 'exit', 'bytes', 'load', 'start', 'end', 'output_file'],
      },
    },
    reads: {
      type: 'array',
      items: {
        type: 'object',
        properties: { n: { type: 'integer' }, text: { type: 'string' } },
        required: ['n', 'text'],
      },
    },
  },
  required: ['final', 'count', 'digest', 'sig', 'runs', 'reads'],
}
const FINDINGS = obj({
  findings: {
    type: 'array',
    items: obj(
      { severity: { type: 'string', enum: SEVERITIES }, file: str, line: { type: 'integer' }, what: str, why: str, evidence: str },
      ['severity', 'file', 'what', 'why', 'evidence'],
    ),
  },
  start: str,
  end: str,
})
const VERDICTS = obj({
  verdicts: {
    type: 'array',
    items: obj(
      { id: str, keep: { type: 'boolean' }, severity: { type: 'string', enum: SEVERITIES }, evidence: str },
      ['id', 'keep', 'evidence'],
    ),
  },
  start: str,
  end: str,
})

if (!LENSES[args.size]) throw new Error(`size must be XS, S or M, not ${args.size}`)
const risk = args.risk && typeof args.risk === 'object' ? args.risk : {}
if (!RISKS.includes(risk.level)) throw new Error(`risk.level must be ${RISKS.join(', ')}, not ${risk.level}`)
const triggers = Array.isArray(risk.triggers) ? risk.triggers.map(String) : []
const lenses = [...new Set([...LENSES[args.size], ...(triggers.length ? RISK_LENSES : [])])]
const riskNote = `Its risk is ${risk.level}, ${triggers.length ? `for these triggers: ${triggers.join('; ')}` : 'with no risk trigger found'}.`
const local = args.target === 'local'
if (!local && !/^[A-Za-z0-9._\/-]+\.\.\.[A-Za-z0-9._\/-]+$/.test(args.target)) {
  throw new Error(`target must be "local" or "<base>...<head>", not ${args.target}`)
}

const READ_ONLY =
  'You only read: run each command directly, never through bash -c or sh -c and never after a cd chain; never edit, create or delete a file, never run a command that changes the worktree, the index or a branch, and never start other agents. Read-only git, grep and file reads are fine.'

// Every command runs under timeout, through run.sh: the checks (a long run, through watch.sh) for 30 minutes at most,
// anything else (the diff, the tree's hash) for 5; a minute past its limit, a command that ignored it is killed
// (timeout exits 124 or 137, a failed run: timed out).
const CHECK = 'scripts/dev check'
// The working tree's hash, as feat.js takes it (the same command): tracked and untracked files, tmp/ aside.
const TREE_HASH = '.claude/skills/pinax/workflows/bin/tree-hash.sh'
// The change as a patch in <out> and its changed paths in <out>.files; it prints `files <n>`, or fails.
const DIFF = '.claude/skills/pinax/workflows/bin/diff.sh'
const LIMIT = '5m'
const TIMED_OUT = [124, 137]
const quote = (s) => `'${String(s).split("'").join("'\\''")}'`
// Every command under timeout is one plain command (a script under bin/ for anything longer), never through bash -c:
// an agent's own bash -c asks the person at the desk for approval. run.sh runs each command line with bash itself.
const timed = (limit, cmd) => {
  if (!/^[A-Za-z0-9_.\/:= -]+$/.test(cmd)) throw new Error(`not one plain command: ${cmd}`)
  return `timeout -k 1m ${limit} ${cmd}`
}
const arg = (s) => (/^[A-Za-z0-9_.\/:=@%+-]+$/.test(s) ? s : quote(s))
// The time and the load, as feat.js stamps them (the same command): the UTC time on its first line, the load average
// (1, 5 and 15 minutes) from /proc/loadavg on its second.
const STAMP = '.claude/skills/pinax/workflows/bin/stamp.sh'
const STAMPING = `Stamp your own time, since the workflow cannot read a clock: first of all, run \`${timed(LIMIT, STAMP)}\` with the Bash tool, in the foreground under its \`timeout\` and never in the background, and report the time it prints as start; last of all, once everything else is done, run it again and report the time it prints as end.`
// Each step's start and end, with the model and the effort its agent ran on, its role's in ROLES ({step, phase, model,
// effort, start, end}, and a command's exit, verdict and load; a command's model and effort are its relay's), for the
// result's timing.
const timing = []
const clock = (step, phase, r, role, extra = {}) => {
  if (r && (r.start || r.end)) timing.push({ step, phase, model: role.model, effort: role.effort, start: r.start || null, end: r.end || null, ...extra })
}

// run.sh, as feat.js runs it: `run.sh start <dir> -- <command>…` starts the commands, detached, and returns at once;
// `run.sh poll <dir>` waits 9 minutes at most and prints one compact JSON result in RUNS's shape, final once every
// command ended, with no output text in it; `run.sh tail <dir> <n>` prints a run's output as the workflow reads it,
// under 1,800 characters, so nothing a command-output filter (rtk) would cut.
const RUN = '.claude/skills/pinax/workflows/run.sh'
const POLL_LIMIT = '570s'
// A relay with no valid result is followed by one that polls the same directory again, at most this many times.
const RELAYS = 2
const LONG = '--long'
const READ = { lines: 20 }
const BYPASS =
  'This machine may filter command output: first run `command -v rtk` once with the Bash tool. When it prints a path, run each run.sh command below as `rtk bypass <the command>`, exactly as written after the `rtk bypass `, so nothing cuts what it prints; when it prints nothing, run each exactly as written.'
// What run.sh writes, derived again from what a relay gives back, so a relay can neither drop, reorder nor invent a
// run, a stamp or a status, nor cut a read: the bytes of a string as UTF-8, and the first 16 hex digits of its sha256.
const utf8 = (s) => {
  const out = []
  for (const ch of String(s)) {
    const c = ch.codePointAt(0)
    if (c < 0x80) out.push(c)
    else if (c < 0x800) out.push(0xc0 | (c >> 6), 0x80 | (c & 63))
    else if (c < 0x10000) out.push(0xe0 | (c >> 12), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63))
    else out.push(0xf0 | (c >> 18), 0x80 | ((c >> 12) & 63), 0x80 | ((c >> 6) & 63), 0x80 | (c & 63))
  }
  return out
}
const SHA_K = []
const SHA_H = []
for (let n = 2, found = 0; found < 64; n++) {
  let prime = true
  for (let d = 2; d * d <= n; d++) if (n % d === 0) prime = false
  if (!prime) continue
  if (found < 8) SHA_H.push((Math.pow(n, 1 / 2) % 1) * 4294967296 | 0)
  SHA_K.push((Math.pow(n, 1 / 3) % 1) * 4294967296 | 0)
  found++
}
const digest16 = (s) => {
  const bytes = utf8(s)
  const bits = bytes.length * 8
  bytes.push(0x80)
  while (bytes.length % 64 !== 56) bytes.push(0)
  for (let i = 7; i >= 0; i--) bytes.push(i >= 4 ? 0 : (bits >>> (i * 8)) & 255)
  const h = SHA_H.slice()
  const w = new Array(64)
  const rot = (x, n) => (x >>> n) | (x << (32 - n))
  for (let off = 0; off < bytes.length; off += 64) {
    for (let i = 0; i < 16; i++) w[i] = (bytes[off + 4 * i] << 24) | (bytes[off + 4 * i + 1] << 16) | (bytes[off + 4 * i + 2] << 8) | bytes[off + 4 * i + 3]
    for (let i = 16; i < 64; i++) {
      const s0 = rot(w[i - 15], 7) ^ rot(w[i - 15], 18) ^ (w[i - 15] >>> 3)
      const s1 = rot(w[i - 2], 17) ^ rot(w[i - 2], 19) ^ (w[i - 2] >>> 10)
      w[i] = (w[i - 16] + s0 + w[i - 7] + s1) | 0
    }
    let [a, b, c, d, e, f, g, hh] = h
    for (let i = 0; i < 64; i++) {
      const t1 = (hh + (rot(e, 6) ^ rot(e, 11) ^ rot(e, 25)) + ((e & f) ^ (~e & g)) + SHA_K[i] + w[i]) | 0
      const t2 = ((rot(a, 2) ^ rot(a, 13) ^ rot(a, 22)) + ((a & b) ^ (a & c) ^ (b & c))) | 0
      hh = g
      g = f
      f = e
      e = (d + t1) | 0
      d = c
      c = b
      b = a
      a = (t1 + t2) | 0
    }
    ;[a, b, c, d, e, f, g, hh].forEach((x, i) => (h[i] = (h[i] + x) | 0))
  }
  return h.map((x) => (x >>> 0).toString(16).padStart(8, '0')).join('').slice(0, 16)
}
// The digest of a command list as run.sh takes it (each mark and command, each followed by a NUL byte), and the sig of
// a runs array as run.sh prints it (each run's fields in its order).
const listDigest = (list) => digest16(list.map((c) => `${c.mark === LONG ? 'long' : 'plain'}\0${c.command}\0`).join(''))
const runsSig = (runs) =>
  digest16(
    `[${runs
      .map((x) => JSON.stringify({ n: x.n, command: x.command, verdict: x.verdict, exit: x.exit, bytes: x.bytes, load: x.load, start: x.start, end: x.end, output_file: x.output_file }))
      .join(',')}]`,
  )
// A read as run.sh tail printed it: its text and its last line, `-- run <n>: <shown> of <total> bytes`; null when that
// line is missing or does not match the text before it or the run's whole output (a read cut on its way).
const readOf = (text, run) => {
  const t = String(text).replace(/\n+$/, '')
  const m = t.match(/(?:^|\n)-- run (\d+): (\d+) of (\d+) bytes$/)
  if (!m || Number(m[1]) !== run.n || Number(m[3]) !== run.bytes) return null
  const body = t.slice(0, t.length - m[0].length).replace(/\n+$/, '')
  return utf8(body).length === Number(m[2]) ? body : null
}
// One relay: start (idempotent: it starts nothing when the directory already holds the same list), poll until final,
// then each read; it returns what they printed, verbatim, and never writes a stamp, a status or a line of its own.
const relay = (start, poll, reads, label, phase) =>
  agent(
    `From ${args.checkout}, run the run.sh commands below with the Bash tool, each as its own call, in the foreground and never in the background. ${BYPASS}\n\nFirst run this start command once. It runs under \`timeout\` and returns at once: it starts the workflow's commands through run.sh, detached, and they go on without you; when an earlier agent started them already it starts nothing and says so, which is fine.\n\n${start}\n\nThen run \`${poll}\` again and again, each time as its own call, until the JSON it prints says "final": true. Each poll waits 9 minutes at most and ends on its own, under its own \`timeout\`; give each Bash tool call the tool's longest timeout (600000 ms), and poll again whenever it prints "final": false or nothing at all, or the tool stopped it: the commands go on regardless.${
      reads.length
        ? ` Then run each of these reads once, in this order, each as its own call:\n\n${reads.map((x) => `${x.n}. ${x.command}`).join('\n')}\n\nReturn final, count, digest, sig and runs exactly as the last poll printed them, every field of every run unchanged, and in reads one entry per read: its number (n) and everything it printed, its last line (\`-- run …\`) included, verbatim.`
        : ' Return final, count, digest, sig and runs exactly as the last poll printed them, every field of every run unchanged, and reads empty.'
    } Add, drop or change nothing: never write a time, a status or a line yourself. Run nothing else, change nothing, and do not try to fix a failure.`,
    { label, phase, schema: RUNS, model: ROLES.runner.model, effort: ROLES.runner.effort },
  )
// Checks a relay's result against what run.sh wrote: {runs, texts} when it is final and whole, else {why}.
const checked = (r, all, reads) => {
  if (!r) return { why: 'the relay did not answer' }
  if (r.final !== true) return { why: "the relay's result was not final" }
  if (!Array.isArray(r.runs) || (r.count === 0 && !r.runs.length)) return { why: 'the run directory held no run: the start never ran', none: true }
  if (r.count !== all.length || r.digest !== listDigest(all)) return { why: "the relay's result is not this command list's (count or digest)" }
  if (r.runs.length !== all.length || !r.runs.every((x, i) => x.n === i + 1 && x.command === all[i].command)) return { why: "the relay's result skipped, added or reordered a command" }
  if (r.sig !== runsSig(r.runs)) return { why: "the relay changed a run's field (its sig does not match)" }
  const given = new Map((Array.isArray(r.reads) ? r.reads : []).map((x) => [x.n, x.text]))
  const texts = new Map()
  for (const x of reads) {
    const body = given.has(x.n) ? readOf(given.get(x.n), r.runs[x.n - 1]) : null
    if (body === null) return { why: given.has(x.n) ? `read ${x.n} was cut or changed on its way (its byte counts do not match)` : `the relay's result lacked read ${x.n}` }
    texts.set(x.n, body)
  }
  return { runs: r.runs, texts }
}
// An environment verdict: the run never got to its end on its own (hung, timed out, killed). Such a run is run again
// once, under a label of its own, before it counts: a slow machine never costs an implementer's attempt.
const environmental = (x) => x.verdict !== 'done' || x.exit === 137
// One list of commands through run.sh, in a directory of its own under the run directory. A relay only starts run.sh as
// the workflow wrote it, polls it until the result is final, runs the reads and relays what they printed; the workflow,
// not the agent, checks it against what run.sh wrote (checked). A result that is not valid is followed by another
// relay on the same directory, at most RELAYS times: its start starts nothing again, and its poll is idempotent on a
// run that ended; then the run counts as no report (null). A run with an environment verdict (hung, timed out, killed)
// is run again once, under a label of its own. Each run returned carries its output as read (output) and the path of
// its whole output (log); the stamps are run.sh's.
const runOnce = async (label, phase, list) => {
  const dir = `${args.runDir.replace(/\/+$/, '')}/runs/${label}`
  const start = `timeout -k 1m ${LIMIT} ${RUN} start ${arg(dir)} -- ${list.map((c) => `${c.mark ? `${c.mark} ` : ''}${quote(c.command)}`).join(' ')}`
  const poll = `timeout -k 10s ${POLL_LIMIT} ${RUN} poll ${arg(dir)}`
  const reads = list
    .map((c, i) => ({ n: i + 1, read: c.read }))
    .filter((x) => x.read)
    .map((x) => ({ n: x.n, command: `timeout -k 1m ${LIMIT} ${RUN} tail ${arg(dir)} ${x.n} --lines ${x.read.lines}` }))
  for (let k = 0; k <= RELAYS; k++) {
    const r = await relay(start, poll, reads, k === 0 ? label : `${label}-relay-${k + 1}`, phase)
    const v = checked(r, list, reads)
    if (v.runs) {
      // Its verdict, as feat's runs give one: timed out when timeout stopped it (124) or killed it (137), else done; a
      // hung or timed-out long run counts as exit 124.
      const runs = v.runs.map((x, i) => {
        const one = { ...x, output: v.texts.get(x.n) || '', log: x.output_file }
        return one.verdict !== 'done' ? { ...one, exit: 124 } : list[i].mark !== LONG && TIMED_OUT.includes(one.exit) ? { ...one, verdict: 'timed out' } : one
      })
      runs.forEach((x, i) => clock(runs.length === 1 ? label : `${label}-${i + 1}`, phase, x, ROLES.runner, { exit: x.exit, verdict: x.verdict, load: x.load || null }))
      return runs
    }
    log(`${label}: ${v.why}${k < RELAYS ? '; another relay polls it again' : ''}`)
  }
  return null
}
const run = async (label, phase, commands) => {
  const list = commands.map((c) => (typeof c === 'string' ? { command: c, mark: null, read: READ } : c))
  const runs = await runOnce(label, phase, list)
  if (!runs || !runs.some(environmental)) return runs
  log(`${label}: an environment verdict (${runs.filter(environmental).map((x) => `${x.command}: ${x.verdict}, exit ${x.exit}`).join('; ')}): run again once`)
  return await runOnce(`${label}-rerun`, phase, list)
}
// One command, run exactly as given: its run, or null.
const sh = async (label, phase, cmd) => {
  const runs = await run(label, phase, [cmd])
  return runs ? runs[0] : null
}
// Whether a run ended done with exit 0, and the commit id it printed when it did (else null).
const ok = (r) => !!r && r.verdict === 'done' && r.exit === 0
const commitOf = (r) => {
  const m = ok(r) ? String(r.output).match(/\b[0-9a-f]{40,64}\b/) : null
  return m ? m[0] : null
}

phase('Diff')
const diffFile = `${args.runDir.replace(/\/+$/, '')}/diff.patch`
const filesFile = `${diffFile}.files`
const head = { command: timed(LIMIT, 'git rev-parse HEAD'), mark: null, read: { lines: 1 } }
// The run directory, made first (run.sh makes its own directory and those above it, and diff.sh the patch's, but
// nothing here relies on that); HEAD before and after the diff, and the diff itself (DIFF): the patch in diffFile, the
// changed paths in filesFile, and on success one line, `files <n>`. Any failure (a run with no report, a command that
// failed, a count it did not print) stops the review: a change is never passed as "nothing to review" because a
// directory was missing or the diff could not be taken.
const made = { command: timed(LIMIT, `mkdir -p ${args.runDir.replace(/\/+$/, '')}`), mark: null, read: { lines: 5 } }
const taken = await run('diff', 'Diff', [made, head, { command: timed(LIMIT, local ? `${DIFF} ${diffFile}` : `${DIFF} ${diffFile} ${args.target}`), mark: null, read: { lines: 5 } }, head])
if (!taken) throw new Error('the diff was not taken: its relays gave no valid result for the commands they were given')
const [dirMade, before, wrote, after] = taken
if (!ok(dirMade)) throw new Error(`the run directory ${args.runDir} could not be made: ${dirMade.output}`)
const headBefore = commitOf(before)
const headAfter = commitOf(after)
if (!headBefore || !headAfter) throw new Error(`HEAD could not be read: ${before.output} ${after.output}`)
if (headBefore !== headAfter) throw new Error(`HEAD moved while the diff was taken (${headBefore} → ${headAfter}): review again`)
const counted = ok(wrote) ? String(wrote.output).match(/(?:^|\n)files (\d+)(?:\n|$)/) : null
if (!counted) throw new Error(`the diff command failed (${wrote.verdict}, exit ${wrote.exit}): nothing was reviewed: ${wrote.output}`)
const fileCount = Number(counted[1])
if (!fileCount) return { head: headAfter, size: args.size, risk: risk.level, triggers, lenses, findings: [], notRun: [], checks: null, assessment: 'nothing to review', files: 0, timing }

phase('Lenses')
const story = args.story ? `The story it builds is ${args.story}; read it first.` : 'There is no story: judge the change on its own.'
const change = `The change is the diff in ${diffFile}, in the checkout ${args.checkout}; its ${fileCount} changed file(s) are listed one a line in ${filesFile}.`
const raw = await parallel(
  lenses.map((lens) => () =>
    agent(
      `You review one change through the ${lens} lens only. ${FOCUS[lens]}\n\n${story} ${riskNote} ${change} Read AGENTS.md there for the rules. ${READ_ONLY}\n\nReport only problems the change introduces or makes worse, each with the file and line, what is wrong, why it matters, and the evidence you read (a file:line, a rule, a test). No praise, no style preferences without a rule behind them, nothing outside the change. An empty list is a good answer.\n\n${STAMPING}`,
      { label: `lens:${lens}`, phase: 'Lenses', schema: FINDINGS, model: ROLES.lenses[lens].model, effort: ROLES.lenses[lens].effort },
    ),
  ),
)
raw.forEach((r, i) => clock(`lens:${lenses[i]}`, 'Lenses', r, ROLES.lenses[lenses[i]]))
const notRun = lenses.filter((_, i) => !raw[i])
const findings = []
raw.forEach((r, i) => (r ? r.findings : []).forEach((f) => findings.push({ id: `F${findings.length + 1}`, lens: lenses[i], ...f })))
log(`${findings.length} findings from ${lenses.length - notRun.length} of ${lenses.length} lenses`)

phase('Verify')
let verdicts = { verdicts: [] }
if (findings.length) {
  verdicts =
    (await agent(
      `You verify review findings against the code, one by one. ${READ_ONLY}\n\n${change} ${story}\n\nFor each finding below, read the code it names and decide: keep it only when the problem is real, in this change, and the evidence holds; otherwise drop it. When unsure, drop it. You may lower or raise a kept finding's severity. Give the evidence you read for each verdict.\n\n${STAMPING}\n\n${JSON.stringify(findings, null, 2)}`,
      { label: 'verify', phase: 'Verify', schema: VERDICTS, model: ROLES.verifier.model, effort: ROLES.verifier.effort },
    )) || { verdicts: [] }
  clock('verify', 'Verify', verdicts, ROLES.verifier)
}
const byId = Object.fromEntries(verdicts.verdicts.map((v) => [v.id, v]))
const judged = findings.map((f) => {
  const v = byId[f.id]
  return v
    ? { ...f, kept: v.keep, severity: v.keep && v.severity ? v.severity : f.severity, verdict: v.evidence }
    : { ...f, kept: true, verdict: 'not verified: kept until someone checks it' }
})

phase('Checks')
// feat's last passing check is reused while the tree's hash is still the one it passed on; otherwise the check runs, a
// long run through watch.sh.
const passed = args.passed && /^[0-9a-f]{64}$/.test(String(args.passed.hash)) ? args.passed : null
const hashed = passed ? await sh('tree-hash', 'Checks', { command: timed(LIMIT, TREE_HASH), mark: null, read: { lines: 1 } }) : null
const found = ok(hashed) ? String(hashed.output).match(/\b[0-9a-f]{64}\b/) : null
const treeHash = found ? found[0] : null
const reused = !!passed && treeHash === passed.hash
const checks = reused
  ? { exit: 0, output: `reused: ${CHECK} passed in feat's ${passed.label} on this tree (hash ${treeHash})`, reused, hash: treeHash, from: passed.label }
  : await sh('checks', 'Checks', { command: CHECK, mark: LONG, read: READ })
const kept = judged.filter((f) => f.kept)
const blocking = kept.some((f) => f.severity === 'critical' || f.severity === 'high')
const assessment = !checks || checks.exit !== 0 || blocking ? 'request changes' : notRun.length ? 'incomplete' : kept.length ? 'notes' : 'approve'

return { head: headAfter, size: args.size, risk: risk.level, triggers, lenses, notRun, files: fileCount, findings: judged, checks, assessment, timing }
