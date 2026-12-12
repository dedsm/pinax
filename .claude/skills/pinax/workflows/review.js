export const meta = {
  name: 'review',
  description: 'Reviews one change: read-only lenses chosen by its size and its risk run in parallel, one verifier keeps or drops each finding against the code, then the checks run',
  whenToUse: 'Called by /pinax:review and by the feat workflow; not run directly.',
  phases: [{ title: 'Diff' }, { title: 'Lenses' }, { title: 'Verify' }, { title: 'Checks' }],
}
// The project's specifics (config.js): feat passes them (args.config); run alone, the review loads them
// (args.configScript, by its absolute path). Nothing below names the project.
const CONFIG = args.config || (await workflow({ scriptPath: args.configScript }))

// args: {checkout, runDir, size, risk, target, story?, passed?, unsettled?}
//   checkout, runDir, story: absolute paths. runDir need not exist (feat hands review <its run dir>/review-<n>, which
//   nobody makes): run.sh makes it, and the diff is written there.
//   size: XS, S or M, the epic's size; it picks the size's lenses (LENSES).
//   risk: {level, triggers?}, as feat's triage rated it: level low, medium or high; triggers the risk triggers found
//   (each a string, from feat's fixed list, with where), none when omitted. Any trigger adds the risk's lenses
//   (RISK_LENSES): the review takes the union. Every lens is told the risk and its triggers.
//   target: "local" (uncommitted changes, untracked files included) or "<base>...<head>" (a committed range; the skill
//   resolves it to commit ids first, but a ref with ~ or ^ is taken too).
//   unsettled: from feat only, the run directories no relay saw to their end: review stops them before its first run,
//   and returns those it leaves itself (unsettled), for feat to stop before its next.
// A failure the review cannot go on from (a diff that could not be taken, HEAD moving) is returned as {error, loop,
// unsettled}, never thrown, so its caller keeps the loop faults and the unsettled runs it had.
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
const FOCUS = CONFIG.focus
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
// run.sh, which stamps each run and gives the load after it; one agent relays its poll result, in feat's RUNS shape
// (feat.js declares the same): no command and no output passes through it.
const RUNS = {
  type: 'object',
  properties: {
    final: { type: 'boolean' },
    count: { type: 'integer' },
    digest: { type: 'string' },
    t0: { type: 'string' },
    moved: { type: 'integer' },
    sig: { type: 'string' },
    runs: { type: 'array', items: { type: 'array' } },
  },
  required: ['final', 'count', 'digest', 't0', 'moved', 'sig', 'runs'],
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


// Where the checkout is, for an agent whose Bash tool may run elsewhere: every path the workflow writes is absolute.
const CHECKOUT = args.checkout.replace(/\/+$/, '')
const READ_ONLY =
  `Your checkout is ${CHECKOUT}. The Bash tool's working directory may be elsewhere: never cd. Run project commands by absolute path (\`${CHECKOUT}/${CONFIG.dev} test …\`, ${CONFIG.devNote}), use \`git -C ${CHECKOUT}\` for git, and read and edit files by absolute path. You only read: run each command directly, never through bash -c or sh -c and never after a cd chain; never edit, create or delete a file, never run a command that changes the worktree, the index or a branch, and never start other agents. Read-only git, grep and file reads are fine.`

// Every command runs under timeout, through run.sh: the checks (a long run, through watch.sh) for 30 minutes at most,
// anything else (the diff, the tree's hash) for 5; a minute past its limit, a command that ignored it is killed
// (timeout exits 124 or 137, a failed run: timed out).
const CHECK = `${CHECKOUT}/${CONFIG.check}`
// The loop's scripts, by their absolute path: feat's copy of the loop when feat runs this review (args.loop), else the
// directory of the config script it is launched with.
const LOOP = args.loop || String(args.configScript).replace(/\/[^/]*$/, '')
// The CPU source watch.sh reads, when the project names one (else the run's process tree), and the project's teardown
// after a run is stopped, as feat.js gives them.
const CPU = (CONFIG.cpu || '').split('{loop}').join(LOOP)
const ON_STOP = (CONFIG.onStop || '').split('{loop}').join(LOOP)
// The working tree's hash, as feat.js takes it (the same command): tracked and untracked files, the ignored paths aside.
const TREE_HASH = `${LOOP}/bin/tree-hash.sh${CONFIG.ignore.map((p) => ` ${p}`).join('')}`
// The change as a patch in <out> and its changed paths in <out>.files, the ignored paths aside; it prints `files <n>`,
// or fails.
const DIFF = `${LOOP}/bin/diff.sh`
const LIMIT = '5m'
const TIMED_OUT = [124, 137]
const quote = (s) => `'${String(s).split("'").join("'\\''")}'`
// Every command under timeout is one plain command (a script under bin/ for anything longer), never through bash -c:
// an agent's own bash -c asks the person at the desk for approval. run.sh runs each command line with bash itself.
const timed = (limit, cmd) => {
  if (!/^[A-Za-z0-9_.\/:=+@,%~^ -]+$/.test(cmd)) throw new Error(`not one plain command: ${cmd}`)
  return `timeout -k 1m ${limit} ${cmd}`
}
const arg = (s) => (/^[A-Za-z0-9_.\/:=@%+-]+$/.test(s) ? s : quote(s))
// The time and the load, as feat.js stamps them (the same command): the UTC time on its first line, the load average
// (1, 5 and 15 minutes) from /proc/loadavg on its second.
const STAMP = `${LOOP}/bin/stamp.sh`
const STAMPING = `Stamp your own time, since the workflow cannot read a clock: first of all, run \`${timed(LIMIT, STAMP)}\` with the Bash tool, in the foreground under its \`timeout\` and never in the background, and report the time it prints as start; last of all, once everything else is done, run it again and report the time it prints as end.`
// Each step's start and end, with the model and the effort its agent ran on, its role's in ROLES ({step, phase, model,
// effort, start, end}, and a command's exit, verdict and load; a command's model and effort are its relay's), for the
// result's timing.
const timing = []
const clock = (step, phase, r, role, extra = {}) => {
  if (r && (r.start || r.end)) timing.push({ step, phase, model: role.model, effort: role.effort, start: r.start || null, end: r.end || null, ...extra })
}

// run.sh, as feat.js runs it: `run.sh start <dir> -- <command>…` starts the commands, detached, and returns at once,
// printing the list's digest; `run.sh poll <dir>` waits 9 minutes at most and prints one compact JSON result in RUNS's
// shape, final once every command ended, with no output text in it, so nothing a command-output filter (rtk) would cut.
const RUN = `${LOOP}/run.sh`
const POLL_LIMIT = '570s'
// A relay with no valid result is followed by one that polls the same directory again, at most this many times.
const RELAYS = 2
const LONG = '--long'
// Review runs no red run: run.sh is given no patterns.
const RED_PATTERNS = { red: '', notRed: '' }
// Under the run directory, one directory per run; a run no relay saw to its end is stopped by the next first.
const RUNS_ROOT = `${args.runDir.replace(/\/+$/, '')}/runs`
const absolute = (p) => (String(p).startsWith('/') ? String(p) : `${CHECKOUT}/${p}`)
const unsettled = Array.isArray(args.unsettled) ? args.unsettled.map(String) : []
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
// The loop's own faults, apart from the epic's (the result's loop section): each event the loop itself caused or
// suffered, {kind, step, label, at, end, detail, agents}: a relay rejected (rejected-relay), another relay on the same
// run (relay-retry), a hung or timed-out run run again (hung, timed-out), a run lost (runner-stop), a stop for the
// environment or the workflow itself (environment-stop, workflow-error), a folder moved aside (stale-folder), a test
// command in a form the loop does not run (forms-retry); at and end are run.sh's or the agent's stamps, agents the
// agent calls it cost. relayLabels: every relay agent's label, so its tokens can be attributed later.
const faults = []
const relayLabels = []
const fault = (kind, step, label, detail, span = {}, agents = 0) =>
  faults.push({ kind, step, label, at: span.start || null, end: span.end || null, detail: String(detail || '').slice(0, 300), agents })
// The digest of a command list as run.sh takes it (`red`, the red pattern, `notred`, the not-red pattern, `cpu`, the
// CPU source, `onstop`, the teardown, `checkout`, the checkout the commands run from (-C), then each
// mark, fact and command, every one followed by a NUL byte), and the sig of a result (t0, a newline, and the runs
// array exactly as run.sh prints it).
const listDigest = (pats, list) =>
  digest16(['red', pats.red, 'notred', pats.notRed, 'cpu', CPU, 'onstop', ON_STOP, 'checkout', CHECKOUT, ...list.flatMap((c) => [c.mark === LONG ? 'long' : 'plain', c.fact || 'none', c.command])].map((x) => `${x}\0`).join(''))
const runsSig = (t0, moved, runs) => digest16(`${t0}\n${moved}\n${JSON.stringify(runs)}`)
// A run.sh stamp: t0, a UTC time, and seconds after it.
const at = (t0, s) => new Date(new Date(t0).getTime() + s * 1000).toISOString().replace(/\.\d{3}Z$/, 'Z')
// The resume key. Each run's directory is named after its label and a short hash of every answer an agent other than a
// runner gave so far in this run (and the key its caller passed in, args.key): a resumed workflow replays the same
// answers from its cache, so its runs find their own directories and start nothing again; when an earlier agent ran
// fresh (its answer is new), every run after it gets a directory of its own and runs fresh too, so no result of an
// earlier tree passes for this one's. ask() is agent() for every agent but the runner, noting its answer.
const answered = []
const note = (label, v) => {
  answered.push(`${label}\0${JSON.stringify(v === undefined ? null : v)}`)
  return v
}
const runKey = () => digest16([String(args.key || ''), ...answered.slice().sort()].join('\n')).slice(0, 8)
const ask = async (prompt, opts) => note(opts.label, await agent(prompt, opts))
// One relay: start (idempotent: it starts nothing when the directory already holds the same list), then poll until
// final; it returns what the last poll printed, verbatim, and never writes a stamp, a status or a line of its own.
// Start prints the list's digest, which the prompt gives too: a start typed wrong is typed again at once.
const relay = (start, poll, digest, label, phase) =>
  agent(
    `The Bash tool's working directory may be anywhere: never cd. Every command below names its paths absolutely: run each exactly as written, with the Bash tool, each as its own call, in the foreground and never in the background. When the start or the poll command itself cannot run (exit 126 or 127, or "No such file or directory"), stop there and return final false, count 0, digest, t0 and sig empty, moved 0 and runs empty: invent nothing. ${BYPASS}\n\nFirst run this start command once. It runs under \`timeout\` and returns at once: it starts the workflow's commands through run.sh, detached, and they go on without you; when an earlier agent started them already it starts nothing and says so, which is fine. Its last line is \`digest <16 hex digits>\`, which must be digest ${digest}. When it prints another digest, the command was not run exactly as written: run the start command again at once, character for character as written here (it stops the run the other one started and moves it aside), at most twice more.\n\n${start}\n\nThen run \`${poll}\` again and again, each time as its own call, until the JSON it prints says "final": true. Each poll waits 9 minutes at most and ends on its own, under its own \`timeout\`; give each Bash tool call the tool's longest timeout (600000 ms), and poll again whenever it prints "final": false or nothing at all, or the tool stopped it: the commands go on regardless. Return final, count, digest, t0, moved, sig and runs exactly as the last poll printed them, every run's array unchanged. Add, drop or change nothing: never write a time, a status or a line yourself. Run nothing else, read no output, change nothing, and do not try to fix a failure.`,
    { label, phase, schema: RUNS, model: ROLES.runner.model, effort: ROLES.runner.effort },
  )
// Checks a relay's result against what run.sh wrote: {runs} when it is final, whole and this list's, else {why}. Each
// run comes back as {n, command, verdict, exit, start, end, load, fact, output_file, log}: its command the workflow's
// own, its stamps run.sh's, its output in output_file and log (both absolute).
const checked = (r, all, pats, dir) => {
  if (!r) return { why: 'the relay did not answer' }
  if (r.final !== true) return { why: "the relay's result was not final" }
  if (r.count === 0 && Array.isArray(r.runs) && !r.runs.length) return { why: 'the run directory held no run: the start never ran' }
  if (r.count !== all.length || r.digest !== listDigest(pats, all)) return { why: "the relay's result is not this command list's (count or digest)" }
  if (!Array.isArray(r.runs) || r.runs.length !== all.length) {
    return { why: `the run ended before its last command, or the relay dropped a run (${Array.isArray(r.runs) ? r.runs.length : 0} of ${all.length})` }
  }
  const shape = (x, i) =>
    Array.isArray(x) && x.length === 7 && x[0] === i + 1 && ['done', 'hung', 'timed out'].includes(x[1]) && [x[2], x[3], x[4]].every(Number.isInteger) && typeof x[5] === 'string' && typeof x[6] === 'string'
  if (!r.runs.every(shape)) return { why: "a run in the relay's result is not in run.sh's shape" }
  if (!/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/.test(String(r.t0))) return { why: "the relay's t0 is not a time" }
  if (!Number.isInteger(r.moved)) return { why: "the relay's moved is not a number" }
  if (r.sig !== runsSig(r.t0, r.moved, r.runs)) return { why: "the relay changed a run's field (its sig does not match)" }
  return {
    runs: r.runs.map(([n, verdict, exit, s, e, load, fact], i) => ({
      n,
      command: all[i].command,
      verdict,
      exit,
      start: at(r.t0, s),
      end: at(r.t0, e),
      load,
      fact,
      output_file: `${dir}/out/${n}`,
      log: absolute(`${dir}/out/${n}`),
    })),
  }
}
// An environment verdict: the run never got to its end on its own (hung, timed out, killed).
const environmental = (x) => x.verdict !== 'done' || x.exit === 137
// A command as run.sh's start takes it: its mark, its fact, then the command line, quoted.
const entry = (c) => `${c.mark ? `${c.mark} ` : ''}${c.fact ? `--fact ${c.fact} ` : ''}${quote(c.command)}`
// One list of commands through run.sh, in a directory of its own under RUNS_ROOT named after its label and the resume
// key. Any run no relay saw to its end is stopped first, in the same list (run.sh stop), so no two runs of the check
// or the tests share the worktree. A relay only starts run.sh as the workflow wrote it and polls it until the result is
// final; the workflow, not the agent, checks it (checked). A result that is not valid is followed by another relay on
// the same directory, at most RELAYS times: its start starts nothing when the run is there already, and its poll is
// idempotent on a run that ended; then the run counts as lost (null), its directory unsettled. A relay's failure is
// the runner's, never an attempt's.
const runOnce = async (label, phase, list) => {
  const stops = unsettled.map((dir) => ({ command: timed(LIMIT, `${RUN} stop ${dir}`), mark: null, fact: null, allowed: true }))
  const all = [...stops, ...list]
  const pats = all.some((c) => c.fact === 'red') ? RED_PATTERNS : { red: '', notRed: '' }
  const dir = `${RUNS_ROOT}/${label}-${runKey()}`
  const start = `timeout -k 1m ${LIMIT} ${RUN} start ${arg(dir)} -C ${arg(CHECKOUT)}${pats.red ? ` --red ${quote(pats.red)} --not-red ${quote(pats.notRed)}` : ''}${CPU ? ` --cpu ${quote(CPU)}` : ''}${ON_STOP ? ` --on-stop ${quote(ON_STOP)}` : ''} -- ${all.map(entry).join(' ')}`
  const poll = `timeout -k 10s ${POLL_LIMIT} ${RUN} poll ${arg(dir)}`
  const digest = listDigest(pats, all)
  for (let k = 0; k <= RELAYS; k++) {
    const relayLabel = k === 0 ? label : `${label}-relay-${k + 1}`
    relayLabels.push(relayLabel)
    if (k > 0) fault('relay-retry', label, relayLabel, 'another relay polls the same folder', {}, 1)
    const r = await relay(start, poll, digest, relayLabel, phase)
    const v = checked(r, all, pats, dir)
    if (v.runs) {
      if (r.moved) fault('stale-folder', label, relayLabel, `start moved an earlier ${dir} aside`)
      unsettled.length = 0
      const runs = v.runs.slice(stops.length)
      runs.forEach((x, i) => clock(runs.length === 1 ? label : `${label}-${i + 1}`, phase, x, ROLES.runner, { command: x.command, verdict: x.verdict, exit: x.exit, load: x.load || null }))
      relaySettled()
      return runs
    }
    if (r) fault('rejected-relay', label, relayLabel, v.why)
    relayFailed(relayLabel, phase, v.why, k === RELAYS)
  }
  fault('runner-stop', label, label, `no relay gave a valid result in ${RELAYS + 1} tries`)
  unsettled.push(dir)
  return null
}
const relayFailed = (label, phase, why, last) => log(`${label}: ${why}${last ? '' : '; another relay polls it again'}`)
const relaySettled = () => {}
// A list of commands (run.sh), its environment verdicts run again once, under a label of its own, before they count:
// feat adds no other run on top, so a review runs its full check twice at most.
const run = async (label, phase, commands) => {
  const list = commands.map((c) => ({ mark: null, fact: null, allowed: true, ...c }))
  const runs = await runOnce(label, phase, list)
  if (!runs || !runs.some(environmental)) return runs
  runs.filter(environmental).forEach((x, i) => fault(x.verdict === 'hung' ? 'hung' : 'timed-out', label, label, `${x.command}: ${x.verdict}, exit ${x.exit}`, x, i === 0 ? 1 : 0))
  log(`${label}: an environment verdict (${runs.filter(environmental).map((x) => `${x.command}: ${x.verdict}, exit ${x.exit}`).join('; ')}): run again once`)
  return await runOnce(`${label}-rerun`, phase, list)
}
const sh = async (label, phase, cmd) => {
  const runs = await run(label, phase, [cmd])
  return runs ? runs[0] : null
}
// Whether a run ended done with exit 0, and the commit id it printed when it did (else null).
const ok = (r) => !!r && r.verdict === 'done' && r.exit === 0
const commitOf = (r) => (ok(r) && /^[0-9a-f]{40,64}$/.test(String(r.fact)) ? r.fact : null)
// A run as an agent is told of it: its command, its exit, and the file that keeps its whole output.
const shown = (r) => (r ? `\`${r.command}\` ended ${r.verdict}, exit ${r.exit}; its whole output is in ${r.log}` : 'no run')

// feat's last passing check is reused while the tree's hash is still the one it passed on; otherwise the check runs, a
// long run through watch.sh.
const runChecks = async () => {
  const passed = args.passed && /^[0-9a-f]{64}$/.test(String(args.passed.hash)) ? args.passed : null
  const hashed = passed ? await sh('tree-hash', 'Checks', { command: timed(LIMIT, TREE_HASH), fact: 'last' }) : null
  const found = ok(hashed) ? String(hashed.fact).match(/^([0-9a-f]{64})\b/) : null
  const treeHash = found ? found[1] : null
  if (passed && treeHash === passed.hash) return { command: CHECK, verdict: 'done', exit: 0, reused: true, hash: treeHash, from: passed.label }
  return await sh('checks', 'Checks', { command: CHECK, mark: LONG })
}
// The loop's section of every result: its faults, its relays' labels, the runs it left unsettled.
const loopOf = () => ({ faults, relays: relayLabels })
const main = async () => {
if (!LENSES[args.size]) throw new Error(`size must be XS, S or M, not ${args.size}`)
const risk = args.risk && typeof args.risk === 'object' ? args.risk : {}
if (!RISKS.includes(risk.level)) throw new Error(`risk.level must be ${RISKS.join(', ')}, not ${risk.level}`)
const triggers = Array.isArray(risk.triggers) ? risk.triggers.map(String) : []
const lenses = [...new Set([...LENSES[args.size], ...(triggers.length ? RISK_LENSES : [])])]
const riskNote = `Its risk is ${risk.level}, ${triggers.length ? `for these triggers: ${triggers.join('; ')}` : 'with no risk trigger found'}.`
const local = args.target === 'local'
if (!local && !/^[A-Za-z0-9._\/~^-]+\.\.\.[A-Za-z0-9._\/~^-]+$/.test(args.target)) {
  throw new Error(`target must be "local" or "<base>...<head>", not ${args.target}`)
}
// checksOnly (feat, when a review's checks gave no result): the checks alone, no diff and no lens.
if (args.checksOnly) {
  phase('Checks')
  const only = await runChecks()
  return { checks: only, findings: [], notRun: [], timing, loop: loopOf(), unsettled }
}

phase('Diff')
const diffFile = `${args.runDir.replace(/\/+$/, '')}/diff.patch`
const filesFile = `${diffFile}.files`
const head = { command: timed(LIMIT, 'git rev-parse HEAD'), fact: 'last' }
// The run directory, made first (run.sh makes its own directory and those above it, and diff.sh the patch's, but
// nothing here relies on that); HEAD before and after the diff, and the diff itself (DIFF): the patch in diffFile, the
// changed paths in filesFile, and on success one line, `files <n>`. Any failure (a run with no report, a command that
// failed, a count it did not print) stops the review: a change is never passed as "nothing to review" because a
// directory was missing or the diff could not be taken.
const made = { command: timed(LIMIT, `mkdir -p ${args.runDir.replace(/\/+$/, '')}`) }
const ignored = CONFIG.ignore.length ? ` -- ${CONFIG.ignore.join(' ')}` : ''
const taken = await run('diff', 'Diff', [made, head, { command: timed(LIMIT, local ? `${DIFF} ${diffFile}${ignored}` : `${DIFF} ${diffFile} ${args.target}${ignored}`), fact: 'last' }, head])
if (!taken) throw new Error('the diff was not taken: its relays gave no valid result for the commands they were given')
const [dirMade, before, wrote, after] = taken
if (!ok(dirMade)) throw new Error(`the run directory ${args.runDir} could not be made: ${shown(dirMade)}`)
const headBefore = commitOf(before)
const headAfter = commitOf(after)
if (!headBefore || !headAfter) throw new Error(`HEAD could not be read: ${shown(before)}; ${shown(after)}`)
if (headBefore !== headAfter) throw new Error(`HEAD moved while the diff was taken (${headBefore} → ${headAfter}): review again`)
const counted = ok(wrote) ? String(wrote.fact).match(/^files (\d+)$/) : null
if (!counted) throw new Error(`the diff command failed: nothing was reviewed: ${shown(wrote)}`)
const fileCount = Number(counted[1])
if (!fileCount) return { head: headAfter, size: args.size, risk: risk.level, triggers, lenses, findings: [], notRun: [], checks: null, assessment: 'nothing to review', files: 0, timing, loop: loopOf(), unsettled }

phase('Lenses')
const story = args.story ? `The story it builds is ${args.story}; read it first.` : 'There is no story: judge the change on its own.'
const change = `The change is the diff in ${diffFile}, in the checkout ${args.checkout}; its ${fileCount} changed file(s) are listed one a line in ${filesFile}.`
const raw = await parallel(
  lenses.map((lens) => () =>
    ask(
      `You review one change through the ${lens} lens only. ${FOCUS[lens]}\n\n${story} ${riskNote} ${change} ${CONFIG.rules} ${READ_ONLY}\n\nReport only problems the change introduces or makes worse, each with the file and line, what is wrong, why it matters, and the evidence you read (a file:line, a rule, a test). No praise, no style preferences without a rule behind them, nothing outside the change. An empty list is a good answer.\n\n${STAMPING}`,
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
    (await ask(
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
const checks = await runChecks()
const kept = judged.filter((f) => f.kept)
const blocking = kept.some((f) => f.severity === 'critical' || f.severity === 'high')
const assessment = !checks || checks.exit !== 0 || blocking ? 'request changes' : notRun.length ? 'incomplete' : kept.length ? 'notes' : 'approve'

return { head: headAfter, size: args.size, risk: risk.level, triggers, lenses, notRun, files: fileCount, findings: judged, checks, assessment, timing, loop: loopOf(), unsettled }
}
try {
  return await main()
} catch (e) {
  const why = e && e.message ? e.message : String(e)
  fault('workflow-error', 'review', 'review', why)
  return { error: why, timing, loop: loopOf(), unsettled }
}
