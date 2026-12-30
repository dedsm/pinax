// rehearsed.mjs: which commit of `main` a release was last rehearsed at, how that ended and what changed since (D-077), which the
// nightly workflow asks to know whether another is due and drive/pulse tells. As a program, `node rehearsed.mjs due`, run in a
// checkout with main's history, writes due=true or due=false to GitHub's step outputs (GITHUB_OUTPUT) and says why.
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'
import { neverRan } from './ci.mjs'
import { config, fault, git, matches, run, top } from './lib.mjs'
import { isAncestor } from './pull-request.mjs'

// What a release holds, is built from or is made by.
const ofRelease = ({ release }) => [...release.holds, ...release.built, ...release.made]

const asked = (root, args) => {
  const done = run(['gh', ...args], { cwd: root, timeout: 60000 })
  if (done.status !== 0) fault((done.stderr || done.error || 'gh gives no reason').trim().split('\n')[0])
  return JSON.parse(done.stdout || 'null')
}

// The rehearsals that ended, newest first, of the commits the base holds: a pull request's is one of them once it landed.
const rehearsals = (root, cfg) =>
  (asked(root, ['run', 'list', '--workflow', cfg.release.rehearsal, '--status', 'completed', '--limit', '100', '--json', 'databaseId,conclusion,headSha,createdAt,url']) || []).filter((r) => isAncestor(root, r.headSha, cfg.base))

// The files of it that changed between a rehearsed commit and the base.
const changedSince = (root, cfg, sha) => git(['diff', '--no-renames', '--name-only', '-z', sha, cfg.base], { cwd: root }).split('\0').filter((f) => f && matches(ofRelease(cfg), f))

// How one ended: it passed, a job of it failed, or no machine was found for those that did not pass.
const endOf = (root, cfg, r) => {
  if (r.conclusion === 'success') return { how: 'passed' }
  const { jobs = [] } = asked(root, ['run', 'view', String(r.databaseId), '--json', 'jobs']) || {}
  const bad = jobs.filter((j) => !['success', 'skipped', 'neutral'].includes(j.conclusion))
  const never = bad.filter((j) => neverRan(cfg, j))
  const names = (list) => list.map((j) => j.name).join(', ')
  if (bad.length && never.length === bad.length) return { how: 'no machine was found', jobs: names(never) }
  return { how: 'failed', jobs: names(bad.filter((j) => !never.includes(j))) }
}

const SHOWN = 5
const filesText = (files) => `${files.slice(0, SHOWN).join(', ')}${files.length > SHOWN ? ` and ${files.length - SHOWN} more` : ''}`
const NOTHING = 'nothing a release holds or is made by has changed since'

// The last rehearsal as drive/pulse tells it, `ago` a time in its words.
export const rehearsalText = (root, cfg, ago) => {
  const [last] = rehearsals(root, cfg)
  if (!last) return `none that ended of a commit ${cfg.base} holds`
  const files = changedSince(root, cfg, last.headSha)
  const { how, jobs } = endOf(root, cfg, last)
  return `${how} at ${last.headSha.slice(0, 12)}, begun ${ago(last.createdAt)}: ${last.url}${jobs ? ` (${jobs})` : ''}; ${files.length ? `changed since: ${filesText(files)}` : NOTHING}`
}

const due = (root, cfg) => {
  const passed = rehearsals(root, cfg).find((r) => r.conclusion === 'success')
  if (!passed) return { due: true, why: 'no release was rehearsed yet and passed' }
  const files = changedSince(root, cfg, passed.headSha)
  const at = `the last rehearsal that passed, at ${passed.headSha.slice(0, 12)} (${passed.url})`
  return files.length ? { due: true, why: `changed since ${at}: ${filesText(files)}` } : { due: false, why: `${NOTHING}: ${at}` }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  if (process.argv.slice(2).join(' ') !== 'due') {
    console.error('usage: node rehearsed.mjs due')
    process.exit(2)
  }
  const it = due(top(), config())
  fs.appendFileSync(process.env.GITHUB_OUTPUT, `due=${it.due}\n`)
  console.log(`${it.due ? 'a release is rehearsed' : 'a release is not rehearsed'}: ${it.why}`)
}
