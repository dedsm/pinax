// The build loop's offline tests of what asks a release's run again for a job no machine took, run against a stand-in for
// gh: `scripts/dev test .claude/skills/pinax/test/release-again.test.mjs`, and every file of the folder in
// scripts/check.d/loop. When GitHub starts it is in tests/tests/install.rs.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'

const SCRIPT = path.join(CHECKOUT, 'scripts/release-again.mjs')
const MAC = 'custom-release-trial / installed and taken off (macOS, aarch64-apple-darwin)'
const job = (databaseId, name, conclusion, steps = [{ name: 'Set up job', conclusion }]) => ({ databaseId, name, conclusion, status: 'completed', steps })
// As GitHub ended both of 0.3.0's: cancelled, no step, and what it says of it.
const untaken = (id, name = MAC) => job(id, name, 'cancelled', [])
const SAYS = [{ message: 'The job was not acquired by Runner of type hosted even after multiple attempts' }]
const built = job(1, 'build-local-artifacts', 'success')
const host = job(9, 'host', 'skipped', [])
const ended = (conclusion, ...jobs) => ({ status: 'completed', conclusion, jobs: [built, ...jobs] })
const passed = ended('success', job(9, 'host', 'success'))

// The run's attempts in turn, each asked for by a rerun: the first look shows the old one still, the second the new one
// still going, no job of it ended, the third its end; the annotations by the job's
// id; and with `lost`, how many of the first asks of each kind GitHub does not answer.
const again = (name, attempts, { says = {}, lost = {} } = {}) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(dir, 'bin'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'said.json'), JSON.stringify({ attempts, says, lost }))
  fs.writeFileSync(
    path.join(dir, 'bin/gh'),
    `#!/usr/bin/env node
const fs = require('node:fs')
const args = process.argv.slice(2)
const { attempts, says, lost } = JSON.parse(fs.readFileSync('${dir}/said.json', 'utf8'))
const calls = fs.existsSync('${dir}/calls') ? fs.readFileSync('${dir}/calls', 'utf8').split('\\n').filter(Boolean) : []
const kind = args[0] === 'api' ? 'api' : args[1]
const { asked = {} } = fs.existsSync('${dir}/asked') ? JSON.parse(fs.readFileSync('${dir}/asked', 'utf8')) : {}
asked[kind] = (asked[kind] || 0) + 1
fs.writeFileSync('${dir}/asked', JSON.stringify({ asked }))
if (asked[kind] <= (lost[kind] || 0)) { console.error('HTTP 502'); process.exit(1) }
fs.appendFileSync('${dir}/calls', args.join(' ') + '\\n')
if (args[0] === 'run' && args[1] === 'view') {
  const reruns = calls.filter((c) => c.startsWith('run rerun')).length
  const looks = reruns ? calls.slice(calls.findLastIndex((c) => c.startsWith('run rerun')) + 1).length : 2
  const at = looks ? reruns : reruns - 1
  const it = attempts[Math.min(at, attempts.length - 1)]
  const going = { status: 'in_progress', conclusion: '', jobs: it.jobs.map((j) => ({ ...j, status: 'queued', conclusion: '', steps: [] })) }
  console.log(JSON.stringify({ attempt: at + 1, ...(looks === 1 ? going : it) }))
} else if (args[0] === 'api') {
  const [, id] = /check-runs\\/(\\d+)\\/annotations/.exec(args[1])
  console.log(JSON.stringify(says[id] || []))
}
`,
    { mode: 0o755 },
  )
  assert.ok(fs.existsSync(SCRIPT), 'a script asks again')
  const done = spawnSync('node', [SCRIPT, '77', '0.01'], { cwd: CHECKOUT, env: { ...process.env, PATH: `${path.join(dir, 'bin')}:${process.env.PATH}` }, encoding: 'utf8', timeout: 30000 })
  const file = path.join(dir, 'calls')
  const calls = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n') : []
  return { status: done.status, said: done.stdout + done.stderr, reruns: calls.filter((c) => c.startsWith('run rerun')) }
}

test('ac205d: a job no machine took is asked for again until all of the release passed', () => {
  const done = again('ac205d-passes', [ended('cancelled', untaken(5), host), ended('cancelled', untaken(6), host), passed], { says: { 5: SAYS, 6: SAYS } })
  assert.equal(done.status, 0, done.said)
  assert.deepEqual(done.reruns, ['run rerun 77 --failed', 'run rerun 77 --failed'])
  assert.ok(done.said.includes(MAC), done.said)
})

test('ac205d: it is asked for five times at most, and the run then says how it is started again', () => {
  const done = again('ac205d-five', [ended('cancelled', untaken(5), host)], { says: { 5: SAYS } })
  assert.equal(done.status, 1, done.said)
  assert.equal(done.reruns.length, 5)
  assert.match(done.said, /^::error::.*draft.*gh run rerun 77 --failed$/m)
})

test('ac205d: one that passes when asked for the fifth time is published', () => {
  const none = ended('cancelled', untaken(5), host)
  const done = again('ac205d-fifth', [none, none, none, none, none, passed], { says: { 5: SAYS } })
  assert.equal(done.status, 0, done.said)
  assert.equal(done.reruns.length, 5)
  assert.doesNotMatch(done.said, /::error::/)
})

test('ac205d: a job that ran and failed is not asked for again, nor one a person cancelled', () => {
  const failed = job(7, 'installed (Fedora)', 'failure')
  for (const [name, one] of [['failed', failed], ['cancelled', untaken(8)]]) {
    const done = again(`ac205d-${name}`, [ended('failure', one, host)])
    assert.equal(done.status, 0, done.said)
    assert.deepEqual(done.reruns, [], name)
    assert.ok(done.said.includes(one.name), done.said)
  }
  const beside = again('ac205d-beside', [ended('failure', failed, untaken(5), host), ended('failure', failed, job(6, MAC, 'success'), host)], { says: { 5: SAYS } })
  assert.equal(beside.status, 0, beside.said)
  assert.deepEqual(beside.reruns, ['run rerun 77 --job 5'], 'the one no machine took, alone')
})

test('ac205d: GitHub not answering now and then, whatever it is asked, ends nothing', () => {
  const done = again('ac205d-lost', [ended('cancelled', untaken(5), host), passed], { says: { 5: SAYS }, lost: { view: 3, api: 2, rerun: 2 } })
  assert.equal(done.status, 0, done.said)
  assert.equal(done.reruns.length, 1)
})

test('ac205d: GitHub answering no more ends it with how the release is started again', () => {
  for (const kind of ['view', 'api', 'rerun']) {
    const done = again(`ac205d-gone-${kind}`, [ended('cancelled', untaken(5), host)], { says: { 5: SAYS }, lost: { [kind]: 99 } })
    assert.equal(done.status, 1, done.said)
    assert.match(done.said, /^::error::.*HTTP 502.*gh run rerun 77 --failed$/m, kind)
  }
})
