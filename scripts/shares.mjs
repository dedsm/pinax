#!/usr/bin/env node
// scripts/shares.mjs <i>/<n> [times.json]: the workspace's tests of the i-th of n check shares, from the tests nextest
// lists on stdin (`cargo nextest list --message-format oneline`: a test a line, `<binary id> <name>`), printed a test a
// line as read.
//
// The shares are balanced by the tests' measured time (scripts/test-times.json, kept by scripts/test-times): this
// platform's CI wall for a test its runners timed, else the full check's local CPU, scaled by the ratio of
// the two over the tests both timed; formatting, clippy and the conformance checks, which run in share 1, count in its
// load (`first`). The measured tests go heaviest first to the least loaded share (the lower share on a tie), and the
// tests with no measure are dealt in list order, a share each in turn, so each share takes as many. Every test listed
// is in exactly one share.
import fs from 'node:fs'

const [share, file] = process.argv.slice(2)
const m = /^([1-9][0-9]*)\/([1-9][0-9]*)$/.exec(share || '')
if (!m || Number(m[1]) > Number(m[2])) {
  console.error(`scripts/shares.mjs: takes <i>/<n>, 1 <= i <= n, not '${share || ''}'`)
  process.exit(2)
}
const [i, n] = [Number(m[1]), Number(m[2])]

let times = {}
try {
  times = file ? JSON.parse(fs.readFileSync(file, 'utf8')) : {}
} catch (e) {
  if (e.code !== 'ENOENT') {
    console.error(`scripts/shares.mjs: ${file} is no JSON of the tests' times: ${e.message}`)
    process.exit(2)
  }
}
const platform = times[process.platform === 'darwin' ? 'macos' : 'linux'] || {}
const ci = platform.tests || {}
const local = times.local?.tests || {}
const both = Object.keys(ci).filter((t) => t in local)
const sum = (o, keys) => keys.reduce((a, k) => a + o[k], 0)
const scale = both.length && sum(local, both) > 0 ? sum(ci, both) / sum(local, both) : 1
const weight = (t) => (t in ci ? ci[t] : t in local ? local[t] * scale : null)

const tests = fs.readFileSync(0, 'utf8').split('\n').map((l) => l.trim()).filter(Boolean)
const loads = Array.from({ length: n }, (_, k) => (k === 0 ? platform.first || 0 : 0))
const placed = new Map()
const measured = tests.filter((t) => weight(t) !== null)
measured.sort((a, b) => weight(b) - weight(a) || (a < b ? -1 : a > b ? 1 : 0))
for (const t of measured) {
  const least = loads.indexOf(Math.min(...loads))
  loads[least] += weight(t)
  placed.set(t, least + 1)
}
let k = 0
for (const t of tests) {
  if (placed.has(t)) continue
  placed.set(t, (k % n) + 1)
  k += 1
}
for (const t of tests) if (placed.get(t) === i) console.log(t)
