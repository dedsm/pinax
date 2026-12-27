#!/usr/bin/env node
// Asks a release's run again for the jobs no machine took (release-again.yml, D-077), five times at most, until all of it passed.
//   node scripts/release-again.mjs <run id> [<seconds between two looks>]
// A job that ran and failed is never asked for again, nor one a person cancelled, which GitHub ends the same way but for what
// it says of it. It ends 1 when the release stays a draft for want of a machine, or of an answer from GitHub, saying how the
// run is started again.
import { spawnSync } from 'node:child_process'
import { setTimeout as sleep } from 'node:timers/promises'

const MOST = 5
const UNTAKEN = /not acquired by Runner/i
const [run, seconds = '60'] = process.argv.slice(2)

const wait = () => sleep(Number(seconds) * 1000)
const gh = (...args) => {
  const done = spawnSync('gh', args, { encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 })
  if (done.status !== 0) throw new Error(`gh ${args.slice(0, 2).join(' ')} failed: ${(done.stderr || done.error?.message || '').trim()}`)
  return done.stdout
}
// GitHub not answering is looked past, five times in a row at most.
const patiently = async (ask) => {
  for (let missed = 1; ; missed++) {
    try {
      return ask()
    } catch (e) {
      if (missed === 5) throw e
    }
    await wait()
  }
}
const look = () => JSON.parse(gh('run', 'view', run, '--json', 'attempt,status,conclusion,jobs'))
// The run once its attempt `attempt`, or a later one, has ended.
const ended = async (attempt) => {
  for (; ; await wait()) {
    const it = await patiently(look)
    if (it.attempt >= attempt && it.status === 'completed') return it
  }
}
const says = (job) => JSON.parse(gh('api', `repos/{owner}/{repo}/check-runs/${job.databaseId}/annotations`))
const untaken = async (job) => !job.steps?.length && (await patiently(() => says(job))).some((a) => UNTAKEN.test(a.message))
const names = (jobs) => jobs.map((j) => j.name).join(', ')
const draft = (why) => {
  console.log(`::error::${why}: the release stays a draft. Start it again with: gh run rerun ${run} --failed`)
  return 1
}

const again = async () => {
  let it = await ended(1)
  for (let asked = 0; it.conclusion !== 'success'; asked++) {
    const missing = []
    const failed = []
    for (const j of it.jobs) if (!['success', 'skipped', 'neutral'].includes(j.conclusion)) ((await untaken(j)) ? missing : failed).push(j)
    if (failed.length) console.log(`not asked for again, since a machine took it or it was cancelled: ${names(failed)}`)
    if (!missing.length) return 0
    if (asked === MOST) return draft(`No machine took ${names(missing)}, asked for again ${MOST} times`)
    console.log(`no machine took ${names(missing)}: asked for again, ${asked + 1} of ${MOST}`)
    // All that failed at once where none of it ran; beside one that did, the first alone, since GitHub takes one job at a time.
    const which = failed.length ? ['--job', String(missing[0].databaseId)] : ['--failed']
    // One that GitHub took though it gave no answer is not asked twice.
    await patiently(() => look().attempt > it.attempt || gh('run', 'rerun', run, ...which))
    it = await ended(it.attempt + 1)
  }
  console.log('all of the release passed: it is published')
  return 0
}
process.exitCode = await again().catch((e) => draft(e.message.replaceAll('\n', ' ')))
