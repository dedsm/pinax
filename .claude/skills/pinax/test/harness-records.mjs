// The harness's helpers of the loop's shared records (not a test file itself), beside harness.mjs: another clone of a
// world's origin as another machine holds one, the person and the machine a clone records as, the records its branch
// holds, and a run's records planted as a build left them.
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'

// The branch the records are kept on, as the loop's config names it.
export const BRANCH = 'loop-records'
export const HOST = os.hostname()
// Another clone of the world's origin, in a folder of the world's own: its checkout has the world's checkout's name
// (`work`), its home and Claude Code's records are its own unless `home` gives the machine's, and its session `session`.
export const cloneOf = (w, name, { home, session = `session-${name}` } = {}) => {
  const dir = path.join(path.dirname(w.work), name)
  const work = path.join(dir, 'work')
  const env = {
    ...w.env,
    HOME: home || path.join(dir, 'home'),
    XDG_STATE_HOME: path.join(home || path.join(dir, 'home'), '.local', 'state'),
    CLAUDE_CONFIG_DIR: path.join(dir, 'claude'),
    CLAUDE_CODE_SESSION_ID: session,
  }
  fs.mkdirSync(env.HOME, { recursive: true })
  w.sh(['git', 'clone', '-q', w.remote, work], path.dirname(w.work))
  const sh = (argv, cwd = work) => {
    const done = spawnSync(argv[0], argv.slice(1), { cwd, env, encoding: 'utf8' })
    if (done.status !== 0) throw new Error(`${argv.join(' ')} failed: ${done.stderr}`)
    return done.stdout.trim()
  }
  const loop = (...args) => {
    if (process.env.LOOP_TEST_STEPS && args[0]) fs.appendFileSync(process.env.LOOP_TEST_STEPS, `${args[0]}\n`)
    const done = spawnSync(process.execPath, [path.join(work, '.claude/skills/pinax/loop/loop.mjs'), ...args], { cwd: work, env, encoding: 'utf8' })
    return { status: done.status, out: done.stdout, err: done.stderr }
  }
  const report = (story, data) => {
    fs.mkdirSync(path.join(work, 'tmp', 'loop', story), { recursive: true })
    fs.writeFileSync(path.join(work, 'tmp', 'loop', story, 'report.json'), JSON.stringify(data))
  }
  return { work, remote: w.remote, env, sh, loop, report }
}
// The person a clone records as: the git identity's name, by the environment or, with `config`, by the clone's git config
// alone as on a person's own machine, and the machine account's.
export const person = (w, name, account, { config = false } = {}) => {
  Object.assign(w.env, { GIT_AUTHOR_NAME: name, GIT_COMMITTER_NAME: name })
  w.answers({ account: `${account}\n` })
  if (!config) return
  w.sh(['git', 'config', 'user.name', name])
  w.sh(['git', 'config', 'user.email', w.env.GIT_AUTHOR_EMAIL])
  for (const k of ['GIT_AUTHOR_NAME', 'GIT_COMMITTER_NAME', 'GIT_AUTHOR_EMAIL', 'GIT_COMMITTER_EMAIL']) delete w.env[k]
}
// The clone as it is on another machine, or back on one it was on: a home of that machine's, the same checkout at the same path.
export const onMachine = (w, name) => {
  const home = path.join(path.dirname(w.work), `home-${name}`)
  fs.mkdirSync(home, { recursive: true })
  Object.assign(w.env, { HOME: home, XDG_STATE_HOME: path.join(home, '.local', 'state') })
}
// What the records' branch of the origin holds: its tip and each file by its path, a JSON file parsed; and as one text
// all that it publishes, its files' paths and texts and its commits' messages, authors and committers. No tip and no file
// while there is none.
export const onBranch = (w) => {
  const git = (...args) => spawnSync('git', ['-C', w.remote, ...args], { env: w.env, encoding: 'utf8' })
  const tip = git('rev-parse', '--verify', '-q', `refs/heads/${BRANCH}`)
  if (tip.status !== 0) return { tip: null, files: {}, text: '' }
  const names = git('ls-tree', '-r', '--name-only', BRANCH).stdout.split('\n').filter(Boolean)
  const texts = names.map((n) => [n, git('show', `${BRANCH}:${n}`).stdout])
  return {
    tip: tip.stdout.trim(),
    files: Object.fromEntries(texts.map(([n, t]) => [n, n.endsWith('.json') ? JSON.parse(t) : t])),
    text: [...texts.flat(), git('log', '--format=%B%n%an <%ae>%n%cn <%ce>', BRANCH).stdout].join('\n'),
  }
}
// The records a list of files' texts holds, one to a file or one to a line; and the branch's reports and retros' entries,
// however its files hold them.
export const recordsIn = (texts) =>
  texts.flatMap((t) => {
    if (typeof t !== 'string') return [t]
    try {
      return [JSON.parse(t)]
    } catch {}
    return t.split('\n').flatMap((l) => {
      try {
        return [JSON.parse(l)]
      } catch {
        return []
      }
    })
  })
export const reportsOn = (w) => recordsIn(Object.values(onBranch(w).files)).filter((r) => r?.story)
export const retrosOn = (w) => recordsIn(Object.values(onBranch(w).files)).filter((r) => r && !r.story && Array.isArray(r.proposals))
// Records put on the origin's branch as another machine published them, each at its path, in one commit on its tip.
export const publish = (w, files) => {
  const at = fs.mkdtempSync(path.join(path.dirname(w.work), 'published-'))
  const has = onBranch(w).tip
  w.sh(['git', 'init', '-q', '-b', BRANCH, at])
  if (has) w.sh(['git', 'pull', '-q', w.remote, BRANCH], at)
  for (const [rel, record] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(at, rel)), { recursive: true })
    fs.writeFileSync(path.join(at, rel), `${JSON.stringify(record, null, 2)}\n`)
  }
  w.sh(['git', 'add', '.'], at)
  const name = ['AUTHOR', 'COMMITTER'].map((who) => `GIT_${who}_NAME=pinax loop`)
  w.sh(['env', ...name, 'git', 'commit', '-q', '-m', 'records: planted'], at)
  w.sh(['git', 'push', '-q', w.remote, `HEAD:refs/heads/${BRANCH}`], at)
  return onBranch(w).tip
}
// The clone's shared folder of records, and a record the loop kept there, read or edited in place.
export const sharedOf = (w) => path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop')
export const keptIn = (w, name) => {
  const file = path.join(sharedOf(w), 'reports', `${name}.json`)
  return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : null
}
export const editKept = (w, name, change) => {
  const file = path.join(sharedOf(w), 'reports', `${name}.json`)
  const r = JSON.parse(fs.readFileSync(file, 'utf8'))
  change(r)
  fs.writeFileSync(file, `${JSON.stringify(r, null, 2)}\n`)
}
// An invented machine as a check records it, hardware and all: never a real one's, which this file would publish; and what of its hardware a text of the loop's could quote: its
// processor's model, whole or in part, its power state and its clock.
export const HARDWARE = { cpu: 'AMD Ryzen AI 9 HX 999 w/ Radeon 999M', power: { governor: 'schedutil', profile: 'cool' }, clock_mhz: 3210 }
// `speed` as the records from before the factor went still hold it.
export const machineOf = (id, more = {}) => ({ id, os: 'linux', arch: 'x64', cores: 12, kind: 'linux x64, 12 cores', load: 3.5, speed: { at: 1, seconds: 0.09, reference: 0.1, factor: 0.9 }, ...HARDWARE, ...more })
// A number of a model's stands by itself: among the letters and digits of a random name it is none.
export const HARDWARE_WORDS = /ryzen|radeon|xeon|epyc|zarquon|HX 999|(?<![a-z\d])(?:6975P|7763|999M|7950x)(?![a-z\d])|\bM3 Pro|\bapple m\d|i7-12700H|neoverse|cortex|powersave|low-power|schedutil|ondemand|conservative|balanced|governor performance|low power|power saver|\d ?[kmg]hz|hz\W+\d/i
export const HARDWARE_FIELDS = /"(?:cpu": ?["n]|power"|clock_mhz"|governor"|profile")/
// A story's events as a build's steps left them: a gate that measured its full check in this checkout on this machine,
// and one step the loop failed in for each reason of `whys`.
export const eventsOf = (w, story, { whys = [], suite = {} } = {}) => {
  const at = (s) => new Date(Date.now() + s * 1000).toISOString()
  const session = w.env.CLAUDE_CODE_SESSION_ID
  const machine = { id: HOST, os: 'linux', arch: 'x64', cpu: 'A CPU', cores: 8, kind: 'linux x64, 8 cores', load: 1, power: HARDWARE.power }
  const events = [
    { step: 'brief', at: at(-60), end: at(-59), exit: 0, session },
    ...whys.map((why, i) => ({ step: 'gate', at: at(-50 + i), end: at(-50 + i), exit: 3, why, session })),
    { step: 'gate', at: at(-20), end: at(-10), exit: 0, commit: 'a'.repeat(40), ok: true, full_check: true, session, suite: { wall_seconds: 10, checkout: w.work, warm: true, rust: true, phases: [{ name: 'tests', seconds: 10, cpu: 10 }], machine, noisy: false, ...suite } },
  ]
  const dir = path.join(w.work, 'tmp', 'loop', story)
  fs.mkdirSync(dir, { recursive: true })
  fs.writeFileSync(path.join(dir, 'events.jsonl'), `${events.map((e) => JSON.stringify(e)).join('\n')}\n`)
}
// The names a text holds as words of their own, in any case: letters and digits beside them make another word.
export const holdsName = (text, ...names) => names.filter((n) => new RegExp(`(?<![\\p{L}\\p{N}])${n}(?![\\p{L}\\p{N}])`, 'iu').test(text))
