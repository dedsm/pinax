#!/usr/bin/env node
// loop.mjs <step> [args] [--json]: the build loop's one entry, which /pinax:feat, /pinax:review and /pinax:retro run
// on the host with node. Ported from Proofhouse's packs/sdlc/loop/ (at 6945572); Pinax's specifics are in config.json.
//
// The steps run as origin/main has them, never as the branch changes them (AC17): this file, as the branch has it,
// takes origin/main's copy of its own folder into the records (<records>/loop/<commit>/) and runs that, which names
// the commit and its digest in every record. PINAX_LOOP=branch runs the branch's own copy instead, for a change
// built while origin/main has no loop, and every record says so.
//
//   brief <epic> [<story>]       the story, its criteria, its done check, its risk, its section, and the next step
//   start <epic> <story>         the command line that starts the story's build session, at its brief's model and effort
//   next                         the one next step, from the branch's state
//   red                          the tests commit, proven failing on an assertion
//   gate                         the formatter, the check with no browser opened, the story's own tests and those that failed
//                                last, here or in CI, the size: a record per tree
//   send                         a gated change sent to its pull request as a draft, every reviewer it calls started beside
//                                CI, each result said as it comes, and the change merged once all have answered and
//                                nothing came back; else one list to answer, or, at ci.timeout, what has not answered (D-069)
//   mac-paths                    what of a done check's --nix CI does not run, on the head sent; send starts it
//   repeat                       each test of the browser the story adds or changes, run the config's repeat.times over, on
//                                the head sent; send starts it
//   review run [<kind>...]       the reviewers next names (or the kinds given), briefed, started by the loop side by side
//                                through claude -p and recorded from their answers (D-035)
//   review brief <kind>          a reviewer's brief, written by the script (general, docs, design, security,
//                                tests, architecture, closing; spec for a change to the specs alone)
//   review record <kind> <agent> the findings of a reviewer started by hand, read from its own transcript
//   review answer <id> --fixed <commit> | --reject <why>
//   ready                        whether anything is owed before HEAD may land but its checks: land asks it
//   push, ci, land               what send does, one step alone: the story squashed into one commit on the base's tip, sent
//                                to story/<id> with its pull request a draft (D-026); the CI runs of its head and their
//                                jobs, followed; and the pull request merged with a merge commit once nothing is owed and
//                                its checks passed (a branch behind the base rebased by GitHub first, its checks followed
//                                again), the checkout reset to the base
//   report [--status <s>]        the run's report from Claude Code's records, and its one line, shared through origin
//   tally | health               the loop's health over every machine's reports, fetched from origin first (D-037); health says
//                                when the retro is due
//   records carry [--push]       this clone's records from before they were shared, and any machine's already on the records'
//                                branch that hold what cleaning takes out, cleaned: shown, and pushed or replaced there only
//                                with --push; exits 1 while one there holds an address or a key, which a person cleans
//   retro run                    the proposer's brief written, the proposer started by the loop through claude -p, its
//                                proposals recorded (D-035)
//   retro brief                  the proposer's brief, the tally beside it, with each loop file's guarantees first
//   retro facts <path>...        whether each path is in the loop, and the guarantees it enforces
//   retro record <agent>         the proposals of a proposer started by hand, read from its transcript, into the project's list
//   retro decide <id> --accept <story> | --drop <reason>   David's decision on a proposal, in that list
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import module from 'node:module'
import path from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { HERE, Stop, blobId, blobsOf, config, currentStory, event, fault, fetchBase, git, now, refuse, top } from './lib.mjs'

// The steps whose every run is an event in the story's record, however it ends: the report reads them.
const EVENTS = new Set(['brief', 'red', 'gate', 'review', 'ready', 'send', 'mac-paths', 'repeat', 'push', 'ci', 'land', 'report'])

// The modules of a loop's folder that do not parse, by path: an import's error names none (node 24's SyntaxError
// stack holds only node's own frames), node --check names each. Run only once a module has failed to load.
const unparsed = (dir) =>
  fs
    .readdirSync(dir, { recursive: true })
    .filter((f) => String(f).endsWith('.mjs'))
    .map((f) => path.join(dir, String(f)))
    .filter((f) => spawnSync(process.execPath, ['--check', f], { stdio: 'ignore' }).status !== 0)

// Whether `dest` holds the files listed, each with the bytes of its blob, and nothing else.
const copied = (dest, rel, listed) => {
  let there
  try {
    there = fs.readdirSync(dest, { recursive: true, withFileTypes: true }).filter((e) => e.isFile())
  } catch {
    return false
  }
  if (there.length !== listed.length) return false
  return listed.every(({ oid, file }) => {
    try {
      return blobId(fs.readFileSync(path.join(dest, path.relative(rel, file)))) === oid
    } catch {
      return false
    }
  })
}
// The listed files' bytes, written to a staging folder renamed into `dest` whole.
const take = (root, commit, rel, listed, dest) => {
  const staging = `${dest}.tmp-${process.pid}`
  fs.rmSync(staging, { recursive: true, force: true })
  blobsOf(root, listed.map(({ file }) => `${commit}:${file}`)).forEach((bytes, i) => {
    const target = path.join(staging, path.relative(rel, listed[i].file))
    fs.mkdirSync(path.dirname(target), { recursive: true })
    fs.writeFileSync(target, bytes)
  })
  fs.mkdirSync(path.dirname(dest), { recursive: true })
  fs.rmSync(dest, { recursive: true, force: true })
  fs.renameSync(staging, dest)
}

// origin/main's copy, run in this process: the step reads the same argv, and the environment names the copy. One node
// per step instead of two, and one git process for every file of the copy instead of one each: a step through the copy
// cost 259 ms against 122 ms for the branch's own, most of a loop test's time (ST68).
const reexec = async () => {
  const root = top()
  const cfg = config()
  const rel = path.relative(root, HERE)
  if (rel.startsWith('..')) refuse(`the loop at ${HERE} is not inside ${root}`)
  // A report runs as the base holds the loop now: a story merged since the last fetch (outside the loop, too) reports
  // with the landed loop's measures.
  if (process.argv[2] === 'report') fetchBase(root, cfg)
  const commit = git(['rev-parse', '--verify', '-q', `${cfg.base}^{commit}`], { cwd: root, allow: true })
  if (!commit) refuse(`no ${cfg.base} here: fetch it (git fetch origin) before the loop runs`)
  // Each file of the loop as the commit holds it, with its blob's id: `<mode> blob <oid>\t<path>`.
  const listed = (git(['ls-tree', '-r', commit, '--', rel], { cwd: root, allow: true }) || '')
    .split('\n')
    .map((l) => /^\d+ blob ([0-9a-f]+)\t(.+)$/.exec(l))
    .filter(Boolean)
    .map(([, oid, file]) => ({ oid, file }))
  if (!listed.some((f) => f.file === `${rel}/loop.mjs`)) {
    refuse(
      `${cfg.base} holds no loop at ${rel}: the loop runs as ${cfg.base} has it. To build the loop itself before it ` +
        'is there, run with PINAX_LOOP=branch, and every record will say the branch ran it',
    )
  }
  const dest = path.join(root, cfg.records, 'loop', commit)
  // A copy taken before is run again only when each of its files hashes to the blob the commit holds and it holds no
  // other: a copy edited in the records judges nothing, and one that is not edited needs no second read of git (D-036).
  if (!copied(dest, rel, listed)) take(root, commit, rel, listed, dest)
  // Node's compile cache for the copy's modules, keyed by their bytes: a step's start reads them compiled (D-036).
  module.enableCompileCache?.(path.join(root, cfg.records, 'loop', '.compiled'))
  Object.assign(process.env, { LOOP_RUNNING: '1', LOOP_SOURCE: cfg.base, LOOP_COMMIT: commit })
  try {
    await import(pathToFileURL(path.join(dest, 'loop.mjs')).href)
  } catch (e) {
    // The modules loop.mjs imports as it loads; a step's own module loads later, in the copy's main (below).
    let failed = unparsed(dest)
    if (!failed.length) {
      const frame = String(e && e.stack).match(/file:\/\/[^\s:)]+/)
      failed = [frame ? fileURLToPath(frame[0]) : path.join(dest, 'loop.mjs')]
    }
    fault(`${cfg.base}'s copy of the loop failed to load: ${failed.map((f) => path.relative(root, f)).join(', ')}: ${e && e.stack ? e.stack : e}`)
  }
}

const STEPS = {
  brief: () => import('./brief.mjs').then((m) => m.brief),
  next: () => import('./brief.mjs').then((m) => m.next),
  start: () => import('./brief.mjs').then((m) => m.start),
  red: () => import('./red.mjs').then((m) => m.red),
  gate: () => import('./gate.mjs').then((m) => m.gate),
  ready: () => import('./gate.mjs').then((m) => m.ready),
  send: () => import('./send.mjs').then((m) => m.send),
  'mac-paths': () => import('./send.mjs').then((m) => m.macPaths),
  repeat: () => import('./now-and-then.mjs').then((m) => m.repeat),
  push: () => import('./gate.mjs').then((m) => m.push),
  ci: () => import('./gate.mjs').then((m) => m.ci),
  land: () => import('./gate.mjs').then((m) => m.land),
  review: () => import('./review.mjs').then((m) => m.review),
  report: () => import('./report.mjs').then((m) => m.report),
  tally: () => import('./tally.mjs').then((m) => m.tally),
  health: () => import('./tally.mjs').then((m) => m.health),
  retro: () => import('./tally.mjs').then((m) => m.retro),
  records: () => import('./records.mjs').then((m) => m.records),
}

// Exit once what was written to stdout has drained: a pipe takes 64 KiB at a time, and an exit before it drains cuts
// the output there (tally --json piped stopped at 131,068 bytes).
const exitAfter = (status) => {
  process.exitCode = status
  if (!process.stdout.writableLength) process.exit(status)
  process.stdout.once('drain', () => process.exit(status))
}

// The steps a build runs end with the step `next` names after them, in its words: the builder reads one answer where
// it ran `next` beside each. A step's own verdict stands as it was; this only follows it. Nothing when the next step
// cannot be told (a failure here never changes the step's own exit).
const FOLLOWED = new Set(['brief', 'red', 'gate', 'review', 'ready', 'send', 'push', 'ci', 'land', 'report'])
const nextAfter = async (step, story) => {
  if (!FOLLOWED.has(step)) return ''
  try {
    const root = top()
    const cfg = config()
    const { nextOf } = await import('./brief.mjs')
    return `${nextOf(root, cfg, story || currentStory(root, cfg, null)).text}\n`
  } catch {
    return ''
  }
}

const main = async () => {
  const argv = process.argv.slice(2)
  const asJson = argv.includes('--json')
  const args = argv.filter((a) => a !== '--json')
  const [step, ...rest] = args
  if (!step || !STEPS[step]) {
    console.error(`usage: loop.mjs <${Object.keys(STEPS).join('|')}> [args] [--json]`)
    process.exit(2)
  }
  // A run that says it is origin/main's copy is that copy, where reexec put it, or it is refused.
  if (process.env.LOOP_RUNNING && process.env.LOOP_SOURCE !== 'branch') {
    const want = path.join(top(), config().records, 'loop', String(process.env.LOOP_COMMIT || ''))
    if (path.resolve(HERE) !== path.resolve(want)) refuse(`this loop at ${HERE} is not ${config().base}'s copy at ${want}`)
  }
  if (!process.env.LOOP_RUNNING) {
    if (process.env.PINAX_LOOP === 'branch') {
      process.env.LOOP_RUNNING = '1'
      process.env.LOOP_SOURCE = 'branch'
      process.env.LOOP_COMMIT = git(['rev-parse', 'HEAD'], { cwd: top() })
    } else {
      // A copy that cannot be taken or loaded is the step's refusal or the loop's fault, said as any step says one.
      try {
        return await reexec()
      } catch (e) {
        if (e instanceof Stop) process.stderr.write(`loop ${step}: ${e.message}\n`)
        else process.stderr.write(`loop ${step}: the loop failed: ${e && e.stack ? e.stack : e}\n`)
        process.exit(e instanceof Stop ? e.status : 3)
      }
    }
  }
  const at = now()
  const record = (status, story, fields = {}) => {
    if (!EVENTS.has(step)) return
    try {
      const root = top()
      const cfg = config()
      const which = story || currentStory(root, cfg, null)
      event(root, cfg, which, step === 'review' ? `review ${rest[0] || ''}`.trim() : step, {
        at,
        end: now(),
        exit: status,
        ...fields,
      })
    } catch {
      // No story to record against (a refused brief): nothing to record.
    }
  }
  try {
    const fn = await STEPS[step]().catch((e) => {
      const failed = unparsed(HERE)
      if (!failed.length) throw e
      fault(`the loop at ${HERE} failed to load: ${failed.map((f) => path.relative(HERE, f)).join(', ')}: ${e && e.stack ? e.stack : e}`)
    })
    const { status = 0, data, text, story, fields } = await fn(rest)
    record(status, story, fields)
    const out = text ? `${text.replace(/\n?$/, '\n')}${await nextAfter(step, story)}` : ''
    if (out) (asJson ? process.stderr : process.stdout).write(out)
    if (asJson && data !== undefined) process.stdout.write(`${JSON.stringify(data, null, 2)}\n`)
    exitAfter(status)
  } catch (e) {
    if (e instanceof Stop) {
      if (e.status === 3) record(3, null, { why: e.message })
      else if (step !== 'brief') record(e.status, null, { why: e.message })
      process.stderr.write(`loop ${step}: ${e.message}\n`)
      if (asJson && e.data) process.stdout.write(`${JSON.stringify(e.data, null, 2)}\n`)
      exitAfter(e.status)
    }
    record(3, null, { why: String(e && e.message) })
    process.stderr.write(`loop ${step}: the loop failed: ${e && e.stack ? e.stack : e}\n`)
    process.exit(3)
  }
}

main()
