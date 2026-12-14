// gate.mjs: the gate, once per commit, and what a pull request and a landing ask of it. On a clean tree: the formatter
// changes nothing, the fast checks the config names pass (precheck.gate: the commit messages, the lint, the types; when
// one fails, what it found is named and nothing slower runs), the full check passes, each failed check named with what
// it found, read from its own report, and what it spent recorded (its CPU seconds and wall time, with the machine's
// load), each command of the done check exits 0 (the full check run once), the size is measured, the epic is marked done in its story, and every test file changed since the red commit is listed. A
// record per commit, which `ready` reads with the review records: `push` sends only a HEAD whose ready record names
// its gate record and a settled review, and `ci` watches what CI makes of it.
import fs from 'node:fs'
import path from 'node:path'
import { reviewRecords, state } from './brief.mjs'
import {
  base,
  commits,
  config,
  currentEpic,
  dirty,
  fault,
  git,
  head,
  isSpec,
  landedPush,
  launch,
  loopInfo,
  machine,
  measure,
  junitFailures,
  now,
  precheck,
  readJson,
  testsCommitOf,
  testsOnly,
  recordsOf,
  refuse,
  run,
  saidOf,
  specChange,
  spentSince,
  top,
  writeJson,
} from './lib.mjs'

export const gate = async () => {
  const root = top()
  const cfg = config()
  const epic = currentEpic(root, cfg, null)
  const dir = recordsOf(root, cfg, epic)
  // A change to the specs alone has no brief: no done check, no red, no epic to mark done.
  const spec = isSpec(epic)
  const said = spec ? { done_commands: [], epic: { size: null } } : readJson(path.join(dir, 'brief.json'))
  if (!said) refuse(`no brief of ${epic}: run brief first`)
  const changed = dirty(root)
  if (changed.length) refuse(`the tree is not clean, so nothing is gated: commit or remove ${changed.join(', ')}`)
  const tip = head(root)
  const from = base(root, cfg)
  const mine = commits(root, from).filter((c) => c.epic === epic)
  const why = []

  const fmt = launch(root, cfg, cfg.commands.fmt)
  const touched = dirty(root)
  if (fmt.status !== 0) why.push(`the formatter exited ${fmt.status}`)
  if (touched.length) why.push(`the formatter changed ${touched.join(', ')}: commit what it wrote, then gate again`)

  // The fast checks first: one that fails is named in seconds, and the full check and the done check wait for its fix.
  const fast = precheck(root, cfg, 'gate')
  if (fast.failures.length) why.push(...saidOf(fast.failures))
  const skip = fast.failures.length > 0
  const since = Date.now()
  // What the full check spent, measured as it runs, so no one times the suite by hand: null when it did not run.
  const start = machine()
  const check = skip ? { status: null, stdout: '', stderr: '' } : launch(root, cfg, cfg.commands.check)
  const suite = skip ? null : spentSince(start)
  if (!skip && check.status !== 0) {
    const failed = junitFailures(path.join(root, '.run', 'junit'), since)
    why.push(...(failed.length ? saidOf(failed) : [`the full check failed (exit ${check.status})`]))
  }

  const full = `${cfg.launcher} ${cfg.commands.check.join(' ')}`
  const done = []
  for (const command of skip ? [] : said.done_commands || []) {
    if (command === full) {
      done.push({ command, exit: check.status, reused: true })
      continue
    }
    const args = command.split(' ').slice(1)
    const ran = launch(root, cfg, args)
    done.push({ command, exit: ran.status })
    if (ran.status !== 0) why.push(`the done check's \`${command}\` exited ${ran.status}`)
  }

  // An epic that reshapes the tests alone has no red: the full suite passing here is its proof.
  const only = !spec && testsOnly(cfg, mine, said.story_path)
  const size = measure(root, cfg, from, said.epic.size, { testsOnly: only })
  const testsCommit = testsCommitOf(cfg, mine, dir)
  const red = testsCommit && !only ? testsCommit.red : null
  if (!spec && !only && (!red || !red.ok)) why.push('the tests commit is not proven red')
  const testPaths = new RegExp(cfg.testPaths)
  const tests_changed = testsCommit
    ? [
        ...new Set(
          mine
            .slice(only ? testsCommit.count : testsCommit.index + 1)
            .flatMap((c) => c.files)
            // A test deleted since red is listed too, marked: the proof red made no longer stands behind it.
            .filter((f) => testPaths.test(f.path) && new RegExp(cfg.red.tests).test(f.path))
            .map((f) => (f.status === 'D' ? `${f.path} (deleted)` : f.path)),
        ),
      ].sort()
    : []
  const storyDone = spec ? null : storyStatus(root, cfg, said)
  if (storyDone === false) why.push(`${epic} is not marked done in its story`)

  const ok = why.length === 0
  const record = {
    commit: tip,
    epic,
    ok,
    why,
    fmt: { exit: fmt.status, changed: touched },
    precheck: fast,
    check: { exit: check.status, skipped: skip, tail: `${check.stdout}\n${check.stderr}`.trim().split('\n').slice(-15) },
    suite,
    done,
    size,
    tests_changed,
    tests_only: only,
    red: red ? red.commit : null,
    loop: loopInfo(),
    at: now(),
  }
  writeJson(path.join(dir, `gate-${tip}.json`), record)
  const text = [
    `gate at ${tip.slice(0, 12)}: ${ok ? 'passed' : 'failed'}`,
    ...why.map((w) => `  - ${w}`),
    ...(only ? ['  the epic changes the tests alone: no red, its test lines measured as its code'] : []),
    `  size: ${size.lines} lines, code and tests together (${size.deleted} deleted)`,
    `  test files changed since the red commit: ${tests_changed.join(', ') || 'none'}`,
    ...(suite ? [`  the full check: ${suite.wall_seconds} s wall, ${suite.cpu_seconds} CPU s on ${suite.cpus} CPUs, load ${suite.load.start} at its start and ${suite.load.end} at its end`] : []),
    ...(skip ? ['  the full check and the done check did not run: fix what the fast checks found first'] : []),
  ].join('\n')
  return { status: ok ? 0 : 1, data: record, text, epic, fields: { commit: tip, ok, full_check: !skip, suite } }
}

// Whether the story at HEAD marks the epic done: true, false, or null when the story cannot be read.
const storyStatus = (root, cfg, said) => {
  const folder = path.join(root, cfg.stories)
  let names = []
  try {
    names = fs.readdirSync(folder).filter((n) => n.endsWith('.md'))
  } catch {
    return null
  }
  const id = said.epic.id.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  for (const n of names) {
    const text = fs.readFileSync(path.join(folder, n), 'utf8')
    const at = text.search(new RegExp(`^### ${id}:`, 'm'))
    if (at < 0) continue
    const section = text.slice(at).split(/\n### /)[0]
    const m = section.match(/^- \*\*Status\*\*: (\w+)/m)
    return m ? m[1] === 'done' : null
  }
  return null
}

// What the push asks: the gate's record for HEAD, passed, and a settled review the state accepts. Written as the
// ready record for HEAD, which `push` looks for.
export const ready = async () => {
  const root = top()
  const cfg = config()
  const epic = currentEpic(root, cfg, null)
  const dir = recordsOf(root, cfg, epic)
  const tip = head(root)
  const gated = readJson(path.join(dir, `gate-${tip}.json`))
  const why = []
  if (!gated) why.push(`no gate record for HEAD ${tip.slice(0, 12)}: run gate`)
  else if (!gated.ok) why.push(`the gate failed at HEAD: ${gated.why.join('; ')}`)
  const s = state(root, cfg, epic)
  const records = reviewRecords(root, cfg, epic).filter((r) => r.settled !== undefined)
  const latest = records[records.length - 1]
  if (!['push', 'ci', 'report', 'done'].includes(s.step)) why.push(`not ready for review's sake: the next step is ${s.step}: ${s.why}`)
  if (!latest) why.push('no review record')
  // The branch's own loop (PINAX_LOOP=branch) is for the change that first brings a loop to main alone.
  const mainHasLoop = Boolean(git(['ls-tree', '--name-only', cfg.base, '--', `${cfg.home}/loop.mjs`], { cwd: root, allow: true }))
  const byBranch = [gated?.loop?.source, loopInfo().source].includes('branch')
  if (mainHasLoop && byBranch) why.push(`the branch's own loop ran this: ${cfg.base} has a loop, so run without PINAX_LOOP=branch`)
  for (const r of records.filter((x) => !x.settled)) why.push(`the review of ${r.head.slice(0, 12)} is not settled`)
  if (why.length) return { status: 1, data: { epic, ready: false, why }, text: `not ready:\n${why.map((w) => `  - ${w}`).join('\n')}`, epic }
  const record = { commit: tip, epic, gate: `gate-${tip}.json`, review: latest.file, at: now() }
  writeJson(path.join(dir, `ready-${tip}.json`), record)
  return { data: { ...record, ready: true }, text: `ready at ${tip.slice(0, 12)}: push it`, epic }
}

// Pinax has no pull requests: a change reaches main by a push, and only a HEAD with its ready record goes, never forced
// (GitHub refuses a forced push to main besides). The record names the head and the base the branch left: once it has
// landed, HEAD is in the base, and the change's commits are told from this base (lib.mjs base).
export const push = async () => {
  const root = top()
  const cfg = config()
  const epic = currentEpic(root, cfg, null)
  const dir = recordsOf(root, cfg, epic)
  const tip = head(root)
  if (!readJson(path.join(dir, `ready-${tip}.json`))) {
    return { status: 1, text: `not ready: no ready record for HEAD ${tip.slice(0, 12)}: run ready`, epic }
  }
  const changed = dirty(root)
  if (changed.length) refuse(`the tree is not clean, so nothing is pushed: ${changed.join(', ')}`)
  const [remote, ...rest] = String(cfg.base).split('/')
  const branch = rest.join('/')
  const from = base(root, cfg)
  const done = run(['git', 'push', '--quiet', remote, `HEAD:refs/heads/${branch}`], {
    cwd: root,
    env: { ...process.env, GIT_TERMINAL_PROMPT: '0' },
    timeout: 300000,
  })
  if (done.status === null) fault(`git push could not run: ${done.error || done.stderr}`)
  if (done.status !== 0) {
    return { status: 1, text: `the push of ${tip.slice(0, 12)} to ${cfg.base} was refused:\n${done.stderr.trim()}`, epic }
  }
  // The remote-tracking branch follows the push, so the base is HEAD from here on.
  git(['fetch', '--quiet', remote, `+refs/heads/${branch}:refs/remotes/${remote}/${branch}`], { cwd: root, allow: true })
  const record = { head: tip, base: from, remote, branch, at: now() }
  writeJson(path.join(dir, 'push.json'), record)
  return { data: record, text: `pushed ${tip.slice(0, 12)} to ${cfg.base}`, epic, fields: { commit: tip } }
}

// CI on the pushed HEAD, from GitHub's own records through gh: every run made for the commit, followed for the
// config's ci.timeout seconds at most (240: no builder's wait outlives a 5-minute cache, S16's AC7), and passed only
// when each concluded success. A run still going then is reported as still running, and `next` names ci again. A red
// run stops the next epic until a commit of its own fixes it.
export const ci = async () => {
  const root = top()
  const cfg = config()
  if (!cfg.ci) refuse('the config names no CI')
  const epic = currentEpic(root, cfg, null)
  const dir = recordsOf(root, cfg, epic)
  const at = head(root)
  const pushed = readJson(path.join(dir, 'push.json'))
  // HEAD as pushed; or, once the base has moved past an epic that landed (none of its commits left since the base),
  // the head it pushed: a landed epic's CI is followed all the same.
  const past = pushed && pushed.head !== at && !commits(root, base(root, cfg)).some((c) => c.epic === epic) && landedPush(root, cfg, epic)
  if (!pushed || (pushed.head !== at && !past)) refuse(`HEAD ${at.slice(0, 12)} is not pushed: run push`)
  const tip = pushed.head
  const started = Date.now()
  const bound = cfg.ci.timeout || 240
  const deadline = started + bound * 1000
  const poll = cfg.ci.poll || 15
  // The most one `gh run list` may take: the waits leave it room, so the step returns within its bound, gh included.
  const call = 30
  const gh = (args, timeout) => {
    const done = run(['gh', ...args], { cwd: root, timeout })
    if (done.status === null || done.status === 126 || done.status === 127) fault(`gh ${args[0]} ${args[1]} could not run: ${(done.error || done.stderr).trim()}`)
    return done
  }
  const list = () => {
    const done = gh(['run', 'list', '--commit', tip, '--json', 'databaseId,name,status,conclusion,url', '--limit', '50'], call * 1000)
    if (done.status !== 0) fault(`gh run list failed: ${done.stderr.trim()}`)
    return JSON.parse(done.stdout || '[]')
  }
  // Waits a poll's length, never so long that the look after it could pass the bound: whether there is time to look
  // again.
  const wait = (until) => {
    const left = (Math.min(until, deadline - call * 1000) - Date.now()) / 1000
    if (left <= 0) return false
    run(['sleep', String(Math.min(poll, left))])
    return true
  }
  const appear = started + (cfg.ci.appear || 180) * 1000
  let runs = list()
  while (runs.length < (cfg.ci.runs || 1) && Date.now() < appear && wait(appear)) runs = list()
  if (!runs.length) fault(`no CI run appeared for ${tip.slice(0, 12)} within ${Math.round((Date.now() - started) / 1000)} s`)
  while (runs.some((r) => r.status !== 'completed') && wait(deadline)) runs = list()
  const running = runs.filter((r) => r.status !== 'completed')
  const failed = runs.filter((r) => r.status === 'completed' && r.conclusion !== 'success')
  const why = failed.map((r) => `${r.name} ${r.conclusion} (${r.url})`)
  // A red run is a verdict as soon as it ends, whatever else still runs; a run still going leaves the verdict open.
  const ok = failed.length ? false : running.length ? null : true
  const record = { head: tip, ok, running: running.length > 0, why, runs, at: now() }
  writeJson(path.join(dir, 'ci.json'), record)
  const verdict = ok === true ? 'passed' : ok === false ? 'failed' : `still running after ${Math.round((Date.now() - started) / 1000)} s: run ci again`
  const text = [`CI at ${tip.slice(0, 12)}: ${verdict}`, ...runs.map((r) => `  ${r.name}: ${r.conclusion || r.status} ${r.url}`)].join('\n')
  return { status: ok === false ? 1 : 0, data: record, text, epic, fields: { commit: tip, ok, running: record.running } }
}

export { git }
