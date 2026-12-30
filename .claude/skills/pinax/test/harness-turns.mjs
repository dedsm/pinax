// The harness's helpers for the turns full checks take on a machine (not a test file itself), beside harness.mjs: who holds
// one, a world of so many of them, and a story there whose code is not gated yet. Each test has a home of its own, so no
// turn of the real machine's is ever taken.
import assert from 'node:assert/strict'
import { spawn, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { after } from 'node:test'
import { EPIC, world } from './harness.mjs'

// Where the turns of a machine are, as the driver's skill tells another project: a file for each, named by its number.
export const turnFile = (env, n) => path.join(env.XDG_STATE_HOME, 'check-turns', String(n))
const holders = []
// What a test that failed left holding a turn ends with its file.
after(() => holders.forEach((h) => h.end()))
// A program of another project that holds a turn with flock until it is ended, killed with what it started.
export const hold = async (env, n) => {
  fs.mkdirSync(path.dirname(turnFile(env, n)), { recursive: true })
  const child = spawn('flock', [turnFile(env, n), 'sh', '-c', 'echo held; cat'], { detached: true })
  const over = new Promise((done) => child.on('close', done))
  await new Promise((done, failed) => {
    child.stdout.once('data', done)
    child.once('close', () => failed(new Error('setting up the test: the turn is not held')))
  })
  const holder = {
    end: () => {
      try {
        process.kill(-child.pid, 'SIGKILL')
      } catch {}
      return over
    },
  }
  holders.push(holder)
  return holder
}
export const isFree = (env, n) => !fs.existsSync(turnFile(env, n)) || spawnSync('flock', ['-n', turnFile(env, n), 'true']).status === 0

// A machine of one turn, however many cores this one has.
export const ONE = { cores: 1e6, wait: 60 }
export const SHORT = { cores: 1e6, wait: 1 }
// One whose gate, finding no turn, says so without a wait.
export const NONE = { cores: 1e6, wait: 0 }
// One of two, or of as many as this machine's cores make of it.
const HALF = Math.max(1, Math.floor(os.availableParallelism() / 2))
export const TWO = { cores: HALF, wait: 60 }
export const TURNS = Math.floor(os.availableParallelism() / HALF)
export const set = (turns) => ({ config: (c) => Object.assign(c, { turns: { ...c.turns, ...turns } }) })
export const CODE = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }
// A story whose code is committed and not gated yet.
export const built = (name, turns, env = {}) => {
  const w = world(name, { ...set(turns), at: 'tested' })
  Object.assign(w.env, env)
  w.commit(CODE, 'feat(new): the thing')
  return w
}
export const linesOf = (file) => (fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter(Boolean) : [])
export const checks = (w) => linesOf(path.join(w.fake, 'calls')).filter((c) => /^check\b/.test(c)).length
export const passed = async (going) => {
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  return out
}
export const WAITS = /waits for a turn/
