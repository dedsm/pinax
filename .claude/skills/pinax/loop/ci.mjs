// ci.mjs: CI on the head a story's pull request holds, followed from GitHub's own records.
import fs from 'node:fs'
import path from 'node:path'
import { phasesOf } from './gate.mjs'
import {
  base,
  changeOf,
  config,
  currentStory,
  fault,
  fetchBase,
  git,
  head,
  isSpec,
  junitCases,
  landedAs,
  landing,
  matches,
  now,
  readJson,
  recordsOf,
  refuse,
  run,
  specChange,
  storyCommits,
  storyOf,
  top,
  treeOf,
  writeJson,
} from './lib.mjs'
import { keepFailures } from './now-and-then.mjs'
import { fetchBranch, foreignHead, githubRebase, pullOf, roundBegins } from './pull-request.mjs'
import { CI_FIRST } from './review-brief.mjs'
import { failedJobs, jobText } from './review-state.mjs'
import { casesOf, failedTests } from './test-reports.mjs'

// CI on the pushed HEAD, from GitHub's own records through gh: every run made for the commit, followed for the
// config's ci.timeout seconds at most, and passed only
// when each concluded success. A run still going then is reported as still running, and `next` names ci again. Each
// run's jobs are read and shown, queued, running or done (P12); a job that ended before a step of ours ran, with no runner, given
// up on or cancelled, is GitHub's failure and never the change's, so its run is rerun once (`gh run rerun --failed`) and the
// verdict stays open, never "CI failed"; the second time it waits for a person (`stuck`), whose own rerun is followed again. A red run stops the next story until a commit of its own fixes it.
// The head followed is HEAD as `push` sent it, or the change's commit in the base once it landed, pushed by the loop
// or by hand (lib.mjs landing). What CI spent is recorded too (AC72): each run's wall, from its start to its last job's
// end, each job's start, end and wall, and whether its compile cache was cold, by its own cache alone (AC99, the
// config's ci.cache): a check job's when its toolchain changed or the lockfile changed a package it held, a package
// job's when its Nix inputs changed, since the base the change left; a run is cold when any of its jobs was.
//
// `since`, given by send, is when it began to follow the head: one look is taken, nothing is waited for, and no run yet is
// no answer until ci.appear seconds have passed since. A failed job's tests are read as soon as it ends, from the reports
// it uploaded, while its run goes on. CI's first run of the change, once it ended, is kept past every later one
// (CI_FIRST): the time the change adds is read from it.
//
// A pull request that changes how a release is made (the config's release.made) has a rehearsal of one beside CI (D-077): its
// run on the head followed is judged with CI's, one of another head never, and the change passes only with it. Its time is
// none of CI's: nothing of it is measured, and its programs are not downloaded.
//
// `older`, given by send before it pushes over the head the pull request holds, looks at that head's runs, whatever HEAD
// is: nothing is rerun there, and what its first run measured so far is kept, since the push ends it (D-069).
export const ci = async (_args = [], { since = null, older = false } = {}) => {
  const root = top()
  const cfg = config()
  if (!cfg.ci) refuse('the config names no CI')
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const pushed = readJson(path.join(dir, 'push.json'))
  const at = older ? pushed.head : head(root)
  const tip = (() => {
    if (pushed?.head === at && !pushed.pending) return at
    const from = base(root, cfg)
    const here = isSpec(story) ? specChange(root, cfg)?.id === story : changeOf(root, cfg, from).some((c) => c.story === story)
    // The change is still on the branch: in the base only if pushed by hand, as it is or as the same patches.
    if (here) {
      fetchBase(root, cfg)
      return landedAs(root, cfg, at)
    }
    // None of it left since the base: the story landed, its CI followed at the head that landed.
    return landing(root, cfg, story)?.head || null
  })()
  if (!tip) refuse(`HEAD ${at.slice(0, 12)} is not pushed: run push`)
  // A head pushed as a pull request: its checks are the runs of the head the pull request holds now (the squashed
  // commit, or the one GitHub rebased it to), read from GitHub, and the push record follows that head.
  const viaPr = pushed?.pr && pushed.head === tip ? pushed.pr : null
  let checked = tip
  if (viaPr) {
    const pr = pullOf(root, viaPr.number)
    if (!/^[0-9a-f]{40}$/.test(String(pr?.headRefOid))) fault(`gh names no head of pull request #${viaPr.number}`)
    checked = pr.headRefOid
    if (checked !== pushed.pr_head) {
      // A head the loop did not record is followed only as a rebase of the head it pushed (GitHub's update of the
      // branch): one commit, its patch the same, on a commit the base holds. Anything else pushed to the story's branch
      // was neither gated nor reviewed, and is never followed to a merge.
      fetchBase(root, cfg)
      fetchBranch(root, pushed)
      const parent = githubRebase(root, cfg, pushed, checked)
      if (!parent) refuse(foreignHead(pushed, checked))
      writeJson(path.join(dir, 'push.json'), { ...pushed, pr_head: checked, base: parent })
      roundBegins(root, cfg, story, dir, checked, parent, { rebase: true })
    }
  }
  const before = readJson(path.join(dir, 'ci.json'))
  // The runs rerun for a job that never ran, each with the attempt it was at: a later attempt shows the rerun.
  const reran = before?.head === tip ? (before.reran || []).map((x) => (typeof x === 'object' ? x : { id: x, attempt: null })) : []
  const started = Date.now()
  const bound = cfg.ci.timeout || 3000
  const deadline = started + bound * 1000
  const poll = cfg.ci.poll || 15
  // The most one gh call may take: the waits leave room for the last look and the jobs, so the step returns within
  // its bound, gh included.
  const call = 30
  const gh = (args, timeout) => {
    const done = run(['gh', ...args], { cwd: root, timeout })
    if (done.status === null || done.status === 126 || done.status === 127) fault(`gh ${args[0]} ${args[1]} could not run: ${(done.error || done.stderr).trim()}`)
    return done
  }
  // CI's runs alone (ci.workflow), asked of GitHub so: a commit of the base also carries the Mac package's, which
  // nothing waits for and none reruns, more of them each hour it stays the tip.
  const list = (commit = checked, workflow = cfg.ci.workflow) => {
    const done = gh(['run', 'list', '--commit', commit, '--workflow', workflow, '--json', 'databaseId,name,status,conclusion,url,attempt,createdAt,startedAt,updatedAt', '--limit', '50'], call * 1000)
    if (done.status !== 0) fault(`gh run list failed: ${done.stderr.trim()}`)
    return JSON.parse(done.stdout || '[]')
  }
  // A run's jobs, each with its steps; null when gh cannot give them (the run is then judged by its own conclusion).
  const jobsOf = (id) => {
    const done = gh(['run', 'view', String(id), '--json', 'jobs'], call * 1000)
    if (done.status !== 0) return null
    try {
      return JSON.parse(done.stdout || '{}').jobs || []
    } catch {
      return null
    }
  }
  // A completed run's artifacts, downloaded once for each attempt into the story's records (each a folder named as its job uploaded it),
  // or null when it has none or gh cannot give them: each check and loop job uploads its JUnit reports and machine.
  const artifactsOf = (id, attempt, ended) => {
    const into = path.join(dir, 'ci-artifacts', `${id}-${attempt || 1}${ended ? '' : '-so-far'}`)
    // What a run still going has uploaded grows, so it is asked again.
    if (!ended) fs.rmSync(into, { recursive: true, force: true })
    if (!fs.existsSync(into)) {
      const got = gh(['run', 'download', String(id), '--dir', `${into}.part`], call * 1000)
      if (got.status !== 0) {
        fs.rmSync(`${into}.part`, { recursive: true, force: true })
        return null
      }
      fs.renameSync(`${into}.part`, into)
    }
    return into
  }
  // The reports of one job that failed while its run goes on, downloaded once.
  const artifactOf = (id, attempt, job) => {
    const into = path.join(dir, 'ci-artifacts', `${id}-${attempt || 1}-jobs`)
    const one = path.join(into, artifactName(job))
    if (!fs.existsSync(one) && gh(['run', 'download', String(id), '--name', artifactName(job), '--dir', one], call * 1000).status !== 0) fs.rmSync(one, { recursive: true, force: true })
    return into
  }
  // Waits a poll's length, never so long that the looks after it could pass the bound: whether there is time to look
  // again.
  const wait = (until) => {
    if (since !== null) return false
    const left = (Math.min(until, deadline - 2 * call * 1000) - Date.now()) / 1000
    if (left <= 0) return false
    run(['sleep', String(Math.min(poll, left))])
    return true
  }
  const appear = (since ?? started) + (cfg.ci.appear || 180) * 1000
  const rehearsed = Boolean(viaPr) && changesRelease(root, cfg, checked)
  const both = () => [...list(), ...(rehearsed ? list(checked, cfg.release.rehearsal).map((r) => ({ ...r, rehearsal: true })) : [])]
  let runs = both()
  // What has no run yet, by its name: CI, or the rehearsal the change is to have. An older head's is not waited for.
  const missing = () => (!runs.some((r) => !r.rehearsal) ? 'CI run' : rehearsed && !older && !runs.some((r) => r.rehearsal) ? 'rehearsal of a release' : null)
  while ((missing() || runs.filter((r) => !r.rehearsal).length < (cfg.ci.runs || 1)) && Date.now() < appear && wait(appear)) runs = both()
  if (missing() && since !== null && Date.now() < appear) return { status: 0, data: null, text: '', story }
  if (missing()) fault(`no ${missing()} appeared for ${checked.slice(0, 12)}${viaPr ? ` (pull request #${viaPr.number})` : ''} within ${Math.round((Date.now() - (since ?? started)) / 1000)} s`)
  while (runs.some((r) => r.status !== 'completed') && wait(deadline)) runs = both()
  for (const r of runs) {
    const jobs = jobsOf(r.databaseId)
    const badly = (jobs || []).filter((j) => j.status === 'completed' && !GREEN.has(j.conclusion))
    const never = badly.filter((j) => neverRan(cfg, j))
    // One that never ran is none of the change's, and nor is a job that only sums up others of its name (`check (linux, …)`)
    // beside one of them that never ran or that is asked about itself.
    const sums = (j) => (cfg.ci.sums || []).includes(j.name)
    const told = (j) => badly.some((o) => !sums(o) && o.name.split(',')[0] === j.name.split(',')[0] && (never.includes(o) || o.conclusion !== 'cancelled'))
    const spared = badly.filter((j) => never.includes(j) || (sums(j) && told(j)))
    const artifacts = r.rehearsal ? null : r.status === 'completed' || (older && jobs?.some((j) => j.status === 'completed')) ? artifactsOf(r.databaseId, r.attempt, r.status === 'completed') : null
    r.jobs = (jobs || []).map((j) => {
      const [started, ended] = [stamp(j.startedAt), j.status === 'completed' ? stamp(j.completedAt) : null]
      const cache = cacheOf(cfg, j)
      // A trial of a rehearsal's cut at its time limit ends cancelled, and failed.
      const bad = badly.includes(j) && (r.rehearsal || j.conclusion !== 'cancelled') && !spared.includes(j)
      const reports = artifacts || (bad && !r.rehearsal ? artifactOf(r.databaseId, r.attempt, j.name) : null)
      const { tests, machine, compiled } = jobTestsOf(reports, j.name)
      return {
        name: j.name,
        status: j.status,
        conclusion: j.conclusion || null,
        state: jobState(cfg, j),
        started,
        ended,
        wall_seconds: secondsBetween(started, ended),
        cache,
        cold: cache === null ? null : cache === 'cold',
        compiled,
        tests,
        ...(bad ? { failed: reports ? failedTests(root, path.join(reports, artifactName(j.name))) : [] } : {}),
        ...(bad && reports ? { cases: casesOf(root, path.join(reports, artifactName(j.name))).filter((c) => c.failed) } : {}),
        machine,
        runner: machine?.kind || null,
      }
    })
    const ends = r.jobs.map((j) => j.ended).filter(Boolean).sort()
    r.wall_seconds = r.status === 'completed' ? secondsBetween(stamp(r.startedAt) || stamp(r.createdAt), ends.pop() || stamp(r.updatedAt)) : null
    // A run that ended badly only because a job never ran: no verdict on the change.
    r.starved = r.status === 'completed' && r.conclusion !== 'success' && never.length > 0 && spared.length === badly.length
  }
  keepCiFailures(root, dir, checked, runs)
  const running = runs.filter((r) => r.status !== 'completed')
  const starved = runs.filter((r) => r.starved)
  const failed = runs.filter((r) => r.status === 'completed' && r.conclusion !== 'success' && !r.starved)
  // Each starved run rerun once, its failed jobs alone; a run that starves again on a later attempt waits for a
  // person, and one whose rerun has not shown yet (its attempt unchanged) is only waited for.
  const again = []
  const pending = []
  for (const r of older ? [] : starved) {
    const prior = reran.find((x) => x.id === r.databaseId)
    if (prior) {
      if (Number.isFinite(r.attempt) && Number.isFinite(prior.attempt) && r.attempt > prior.attempt) again.push(r)
      else pending.push(r)
      continue
    }
    const done = gh(['run', 'rerun', String(r.databaseId), '--failed'], call * 1000)
    if (done.status === 0) reran.push({ id: r.databaseId, attempt: Number.isFinite(r.attempt) ? r.attempt : null })
    else again.push(r)
  }
  // What failed, each job by its name with its failed tests, which the next gate runs.
  const broken = failedJobs({ runs })
  const why = failed.map((r) => {
    const jobs = r.jobs.filter((j) => j.failed).map(jobText)
    return `${r.name} ${r.conclusion} (${r.url})${jobs.length ? `: ${jobs.join('; ')}` : ''}`
  })
  const noRunners = starved.flatMap((r) => r.jobs.filter((j) => NEVER.includes(j.state)).map((j) => `${r.name} / ${j.name}${j.state === NO_RUNNER ? ' (no runner)' : ''}`))
  // A red run stacked on another story's pushed head whose same jobs failed there is that run's, not this one's
  // (AC94): the verdict waits for the base's CI to pass again at a commit that holds this head, and the record follows
  // this head all the while.
  const left = failed.length ? (pushed?.head === tip ? pushed.base : leftOf(root, story, tip)) : null
  const inherited = left ? inheritedRed(root, story, left, failed, list, jobsOf) : null
  let passedAt = null
  if (inherited) {
    fetchBase(root, cfg)
    const top = git(['rev-parse', '--verify', '-q', `${cfg.base}^{commit}`], { cwd: root, allow: true })
    // A pull request's head never reaches the base (D-026): the base passing past the head it was stacked on is the
    // verdict, and `land` finds the branch behind and has GitHub rebase it, its checks then followed again.
    const under = viaPr ? left : tip
    const holds = top && top !== under && run(['git', 'merge-base', '--is-ancestor', under, top], { cwd: root }).status === 0
    const there = holds ? list(top) : []
    if (there.length && there.every((r) => r.status === 'completed' && r.conclusion === 'success')) passedAt = top
  }
  // A red run is a verdict as soon as it ends, whatever else still runs; a run still going, or one rerun for a job
  // that never ran, leaves the verdict open.
  // A pull request's red that was another's, the base passed past it since, is no pass: its own head never ran on the
  // fixed base, so `land` has GitHub rebase it there and ci follows the new head (`update`).
  const update = Boolean(viaPr && inherited && passedAt)
  const ok = failed.length ? (inherited ? (passedAt && !update ? true : null) : false) : running.length || starved.length ? null : true
  const open = ok !== null
    ? null
    : update
      ? `failed as at ${inherited.head.slice(0, 12)}, ${inherited.by}'s head (${inherited.jobs.join(', ')} failed there too), and ${cfg.base}'s CI has passed since at ${passedAt.slice(0, 12)}: run land, which has GitHub rebase pull request #${viaPr.number} onto it, then ci follows its new head`
    : inherited
      ? `failed as at ${inherited.head.slice(0, 12)}, ${inherited.by}'s pushed head (${inherited.jobs.join(', ')} failed there too): ${inherited.by}'s run to answer, not this one's; waiting for the base's CI to pass again at a commit that holds ${tip.slice(0, 12)}: run ci again`
      : starved.length
      ? again.length
        ? `${noRunners.join(', ')} never ran, again after a rerun, which is GitHub's failure and none of the change's: wait, or ask for it by hand (${again.map((r) => `gh run rerun ${r.databaseId} --failed`).join('; ')}), then run ci again`
        : pending.length
          ? `${noRunners.join(', ')} never ran; its run was rerun once, its new attempt not shown yet: run ci again`
          : `${noRunners.join(', ')} never ran, so its run was rerun once: run ci again`
      : `still running after ${Math.round((Date.now() - started) / 1000)} s: run ci again`
  // The run's compile cache: cold when any job's was, warm when every job that read one found it, unknown when none did.
  const known = runs.flatMap((r) => r.jobs).filter((j) => j.cold !== null)
  const cache = { cold: known.length ? known.some((j) => j.cold) : null }
  // Each head of the story CI ran red on is kept past the fix that follows it (AC93): the report names them.
  const red = [...new Set([...(before?.red || []), ...(before && before.head !== tip && before.ok === false ? [before.head] : [])])]
  const record = {
    head: tip,
    ...(viaPr ? { checked, pr: viaPr.number } : {}),
    ok,
    running: running.length > 0 || starved.length > 0,
    open,
    starved: noRunners,
    ...(ok === null && again.length && !running.length && !pending.length ? { stuck: open.replace('run ci again', 'send again') } : {}),
    reran,
    why,
    failed: [...new Set(broken.flatMap((j) => j.failed))].sort(),
    red,
    ...(inherited ? { inherited, passed_at: passedAt } : {}),
    ...(update ? { update } : {}),
    cache,
    runs,
    at: now(),
  }
  for (const j of runs.flatMap((r) => r.jobs)) delete j.cases
  writeJson(path.join(dir, 'ci.json'), record)
  const first = readJson(path.join(dir, CI_FIRST))
  const own = runs.filter((r) => !r.rehearsal)
  const measured = (rs) => rs.some((r) => r.jobs.some((j) => j.tests?.length))
  const better = !first || (older && first.head === checked) || (first.ended !== false && !measured(first.runs) && measured(own))
  const ended = own.every((r) => r.status === 'completed' && !r.starved)
  if ((ended || older) && better) writeJson(path.join(dir, CI_FIRST), { head: checked, ended, runs: own, at: now() })
  const verdict =
    ok === true ? `passed${passedAt ? ` at ${passedAt.slice(0, 12)}, the base's head, past ${inherited.by}'s red at ${inherited.head.slice(0, 12)}` : ''}` : ok === false ? 'failed' : open
  const text = [
    `CI at ${tip.slice(0, 12)}${viaPr ? ` (pull request #${viaPr.number} at ${checked.slice(0, 12)})` : ''}: ${verdict}`,
    ...runs.flatMap((r) => [
      `  ${r.name}: ${r.conclusion || r.status} ${r.url}${r.wall_seconds !== null ? `, ${r.wall_seconds} s` : ''}${runCacheText(r)}`,
      ...r.jobs.map((j) => `    ${j.name}: ${j.state}${j.wall_seconds !== null ? `, ${j.wall_seconds} s` : ''}${j.cache ? `, cache ${j.cache}` : ''}${j.compiled === null ? '' : `, ${j.compiled} dependencies compiled`}`),
    ]),
  ].join('\n')
  return { status: ok === false ? 1 : 0, data: record, text, story, fields: { commit: tip, ok, running: record.running } }
}

// Whether the change a pull request's head holds, one commit on its base, changes how a release is made.
const changesRelease = (root, cfg, sha) => {
  const files = git(['diff', '--no-renames', '--name-only', '-z', `${sha}^1`, sha], { cwd: root })
  return files.split('\0').some((f) => f && matches(cfg.release?.made || [], f))
}

// The tests that failed in CI, kept against the same job's later pass at the same head, asked for again by hand (or, for one
// that never ran beside it, by this step).
const keepCiFailures = (root, dir, checked, runs) => {
  for (const r of runs) {
    const run = `run ${r.databaseId} ${r.attempt || 1}`
    const green = r.jobs.filter((j) => j.conclusion === 'success').map((j) => j.name)
    const failed = r.jobs.flatMap((j) => (j.cases || []).map((c) => ({ ...c, job: j.name })))
    keepFailures(root, dir, { tree: treeOf(root, checked), where: 'CI', run, failed, passed: (x) => Boolean(x.job) && green.includes(x.job) })
  }
}

// A CI job's tests as its artifact holds them: `junit-<its name>`, every run of characters but letters and
// digits a `-`, as ci.yml names it. Each workspace test's wall from cargo.xml (its binary and name), each loop test
// file's from loop.xml (the sum of its tests', which run one after another), the machine it ran on, and the dependencies
// its phases compiled (phases.tsv), none when its compile cache held all it needs. CI gives no
// per-test CPU worth comparing; its walls are set only against runs of the same runner kind. Nulls when the job
// uploaded none.
const artifactName = (job) => `junit-${String(job).replace(/[^A-Za-z0-9]+/g, '-').replace(/^-|-$/g, '')}`
const jobTestsOf = (artifacts, job) => {
  const at = artifacts && path.join(artifacts, artifactName(job))
  if (!at || !fs.existsSync(at)) return { tests: null, machine: null, compiled: null }
  const tests = junitCases(path.join(at, 'cargo.xml')).map((c) => ({ suite: 'cargo', name: `${c.classname} ${c.name}`, seconds: c.seconds }))
  const files = new Map()
  for (const c of junitCases(path.join(at, 'loop.xml'))) {
    const file = path.basename(c.file || 'unknown')
    files.set(file, Math.round(((files.get(file) || 0) + (c.seconds || 0)) * 1000) / 1000)
  }
  tests.push(...[...files].map(([name, seconds]) => ({ suite: 'loop', name, seconds })))
  const counts = phasesOf(at, 0)?.compiled
  return { tests, machine: readJson(path.join(at, 'machine.json')) || null, compiled: counts ? Object.values(counts).reduce((a, b) => a + b, 0) : null }
}

// A time GitHub gives, or null: an unset one (a job not ended reads 0001-01-01) is none.
const stamp = (s) => {
  const t = Date.parse(s || '')
  return Number.isFinite(t) && t > Date.parse('2000-01-01T00:00:00Z') ? new Date(t).toISOString() : null
}
const secondsBetween = (a, b) => (a && b ? Math.max(0, Math.round((Date.parse(b) - Date.parse(a)) / 100) / 10) : null)

// The base a change left, `tip` holding it: the parent of the story's first commit `tip` holds. Null when none is.
const leftOf = (root, story, tip) => {
  const shas = storyCommits(root, story, tip)
  return shas.length ? git(['rev-parse', '--verify', '-q', `${shas[shas.length - 1]}^`], { cwd: root, allow: true }) : null
}

// Whether the failed runs at `tip` failed as the head it was stacked on did (AC94): `left`, another story's commit (its
// Story: trailer names another), whose own runs failed every job that failed here. The jobs, the head and its story;
// null when any job failed here alone, or when the head is this story's own or no story's.
const GREEN = new Set(['success', 'skipped', 'neutral'])
const failingJobs = (r, jobs) => {
  const bad = (jobs || []).filter((j) => j.status === 'completed' && !GREEN.has(j.conclusion)).map((j) => j.name)
  return bad.length ? bad : [r.name]
}
const inheritedRed = (root, story, left, failed, list, jobsOf) => {
  const by = storyOf(root, left)
  if (!by || by === story) return null
  const ours = [...new Set(failed.flatMap((r) => failingJobs(r, r.jobs.filter((j) => !NEVER.includes(j.state)))))]
  const theirs = new Set(
    list(left)
      .filter((r) => r.status === 'completed' && r.conclusion !== 'success')
      .flatMap((r) => failingJobs(r, jobsOf(r.databaseId))),
  )
  return ours.length && ours.every((n) => theirs.has(n)) ? { head: left, by, jobs: ours } : null
}

// A run's cache as the ci step shows it: cold in the jobs named, else partial in those, else warm, or nothing when no
// job's is known.
const runCacheText = (r) => {
  const known = r.jobs.filter((j) => j.cache)
  if (!known.length) return ''
  const named = (kind) => known.filter((j) => j.cache === kind).map((j) => j.name)
  if (named('cold').length) return `, cache cold in ${named('cold').join(', ')}`
  return named('partial').length ? `, cache partial in ${named('partial').join(', ')}` : ', cache warm'
}

// What a job's compile cache restored, read from the job's own steps, never predicted (ST80): CI's check jobs run, after
// rust-cache's restore, one of three steps the config's ci.cacheStep names (`compile cache: warm|partial|cold`), the
// others skipped: warm on an exact hit (its cache-hit output), partial when a previous cache came back under a new key
// (the target directory restored without it), cold when nothing did. Null for a job with no such step: the package
// jobs read Cachix, which says nothing of the kind, and the loop's jobs compile nothing.
const cacheOf = (cfg, j) => {
  const re = new RegExp(cfg.ci?.cacheStep || '^compile cache: (warm|partial|cold)$')
  const ran = (j.steps || []).map((s) => String(s.name || '').match(re)).find((m, i) => m && j.steps[i].conclusion === 'success')
  return ran ? ran[1] : null
}

// A job's state as the ci step shows it: queued (waiting for a runner), running, done with its conclusion, or not run,
// for want of a runner or as GitHub set it up. One that never ran ended before a step of ours began: GitHub's own steps (the
// config's ci.setUp) are none of ours.
const NO_RUNNER = 'not run: no runner'
const NEVER = [NO_RUNNER, 'not run: ended before its first step']
export const neverRan = (cfg, j) =>
  j.status === 'completed' && !GREEN.has(j.conclusion) && !(j.steps || []).some((s) => !new RegExp(cfg.ci.setUp).test(s.name) && ['in_progress', 'completed'].includes(s.status) && s.conclusion !== 'skipped')
const jobState = (cfg, j) =>
  neverRan(cfg, j) ? NEVER[(j.steps || []).length ? 1 : 0] : j.status === 'completed' ? `done ${j.conclusion || ''}`.trim() : j.status === 'in_progress' ? 'running' : 'queued'
