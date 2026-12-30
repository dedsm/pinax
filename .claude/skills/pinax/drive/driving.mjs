// What the driver's scripts share: the builds of this machine as their worktrees and herdr say them, the list of what is
// built as the specs on origin/main hold it, and the specs checkout's epics, written a line at a time.
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { config, epicsAt, readJson } from '../loop/lib.mjs'

export const work = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../../..')
export const main = path.join(work, 'main')
const specs = path.join(work, 'specs')

export const ran = (argv, cwd = main) => {
  const done = spawnSync(argv[0], argv.slice(1), { cwd, encoding: 'utf8', timeout: 60000, maxBuffer: 1 << 28 })
  return { ok: done.status === 0, status: done.status, out: (done.stdout || '').trim(), err: (done.stderr || done.error?.message || '').trim() }
}
export const git = (dir, ...args) => ran(['git', ...args], dir).out
export const textOf = (file) => (fs.existsSync(file) ? fs.readFileSync(file, 'utf8').trim() : '')

// Every worktree drive/start made: its story, its records and what herdr says of its session (hc exits 3 for one it does
// not know; any other failure says nothing of it).
export const builds = () =>
  git(main, 'worktree', 'list', '--porcelain')
    .split('\n')
    .filter((l) => l.startsWith('worktree '))
    .map((l) => l.slice('worktree '.length))
    .filter((dir) => fs.existsSync(path.join(dir, '.git')))
    .flatMap((dir) => {
      const gitdir = git(dir, 'rev-parse', '--path-format=absolute', '--git-dir')
      const story = textOf(path.join(gitdir, 'pinax-build'))
      if (!story) return []
      const asked = ran(['hc', 'get', path.basename(dir), '--json'])
      const session = asked.ok ? JSON.parse(asked.out) : null
      return [{ dir, story, gitdir, records: path.join(dir, 'tmp/loop', story), session, unknown: !asked.ok && asked.status !== 3 }]
    })
export const isBuilding = (b) => b.unknown || b.session?.state === 'live'
export const stateOf = (b) => (b.unknown ? 'herdr does not say how its session is' : String(b.session.status?.state ?? b.session.status ?? 'state not known'))
export const pausedAt = (b) => [path.join(b.records, 'paused.md')].find((file) => fs.existsSync(file))
export const reportOf = (b) => {
  const report = readJson(path.join(b.records, 'report.json'))
  return report ? `its report says ${report.status}` : 'no report'
}

// What is built, of the stories origin/main holds and the worktrees here: each story in one part alone, and the criteria
// a person checks that landed stories still owe. Fails, saying why, where the specs cannot be read.
export const listOf = (all) => {
  const fetched = ran(['git', 'fetch', '-q', 'origin'])
  const stories = epicsAt(main, config(), 'origin/main').flatMap((e) => e.stories.map((s) => ({ ...s, epic: e.epic })))
  const building = all.filter(isBuilding)
  const kept = new Map(all.filter((b) => !isBuilding(b)).map((b) => [b.story, b]))
  // A worktree that is there is what its story waits for: drive/start makes no second one.
  const heldBy = ({ id, epic }) => {
    const b = kept.get(id)
    if (!b) return []
    return [pausedAt(b) ? `paused: drive/start ${epic} ${id} takes it up again` : `its worktree stayed (${b.dir}): ${reportOf(b)}`]
  }
  const open = stories.filter((s) => s.status !== 'done' && !building.some((b) => b.story === s.id)).map((s) => ({ ...s, waits: [...heldBy(s), ...s.waits] }))
  const said = open.filter((s) => s.build || kept.has(s.id))
  return {
    behind: fetched.ok ? null : `origin could not be fetched, so this is what it held before: ${fetched.err.split('\n')[0]}`,
    building: building.map((b) => ({ ...b, title: stories.find((s) => s.id === b.story)?.title || '' })),
    ready: said.filter((s) => !s.waits.length).sort((a, b) => a.build.localeCompare(b.build)),
    waiting: said.filter((s) => s.waits.length),
    unsaid: open.filter((s) => !said.includes(s)),
    owed: stories.flatMap((s) => s.owed.map((c) => ({ ...c, story: s.id }))),
  }
}
export const loadLine = () => `load: ${os.loadavg()[0].toFixed(1)} over the last minute, ${os.availableParallelism()} cores`

export const refuse = (why, status = 1) => {
  console.error(why)
  process.exit(status)
}
// The arguments of a command that writes into the specs: the day said by --on, or today, and the rest.
export const dated = (args, usage) => {
  const at = args.indexOf('--on')
  // Sweden's way of writing a day is ISO's.
  if (at < 0) return { day: new Date().toLocaleDateString('sv'), rest: args }
  const day = args[at + 1] || ''
  const read = new Date(`${day}T00:00:00Z`)
  if (!/^\d{4}-\d\d-\d\d$/.test(day) || Number.isNaN(read.getTime()) || read.toISOString().slice(0, 10) !== day) refuse(`no day: ${day || 'none given'}\n${usage}`, 2)
  return { day, rest: args.toSpliced(at, 2) }
}
// The stories of the specs checkout by their ids, each with its epic's file; one asked for that is not there
// is refused.
export const heldInSpecs = (ids) => {
  let epics
  try {
    epics = epicsAt(specs, config())
  } catch (e) {
    refuse(`the epics of ${specs} cannot be read, and nothing is written: ${e.message}`)
  }
  const held = new Map(epics.flatMap((e) => e.stories.map((s) => [s.id, { ...s, path: e.path }])))
  const none = ids.filter((id) => !held.has(id))
  if (none.length) refuse(`no story ${none.join(', ')} in the epics of ${specs}: nothing is written`)
  return ids.map((id) => held.get(id))
}
// A line of each story, written at the end of its section, where no other change of the story is made.
export const writeLines = (lines) => {
  for (const file of new Set(lines.map(({ story }) => story.path))) {
    const text = fs.readFileSync(path.join(specs, file), 'utf8').split('\n')
    const here = lines.filter(({ story }) => story.path === file).sort((a, b) => b.story.section.end - a.story.section.end)
    for (const { story, line } of here) text.splice(story.section.end, 0, line)
    fs.writeFileSync(path.join(specs, file), text.join('\n'))
  }
  for (const { story, line } of lines) console.log(`${story.id}: ${line}`)
  console.log(`written in ${specs}: commit it there, then drive/spec-land`)
}
