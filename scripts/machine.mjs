// node scripts/machine.mjs: the machine a check runs on, as JSON on stdout, which `scripts/dev check --junit` writes
// beside its reports (machine.json) before any phase starts: an identity of the system (its host name), the OS and
// architecture, the processor model and core count, the kind of machine (what CI's runners of one label share), its
// power state (the CPU governor and the platform's power profile, each null where the system does not say) and its
// clock, and the speed factor of this run: the CPU a small fixed workload took, divided by a reference, so a test's CPU
// divided by it reads the same under another power profile, boost or throttling of the same machine. Seconds are
// comparable on the machine that measured them alone; the loop sets them against no other.
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'

const read = (file) => {
  try {
    return fs.readFileSync(file, 'utf8').trim() || null
  } catch {
    return null
  }
}
// The workload: hashing a fixed buffer a fixed number of times, single-threaded, timed by its own CPU. Its fastest of
// three runs, so a moment of contention inflates nothing.
const REFERENCE = 0.1
const workload = () => {
  const data = Buffer.alloc(4096, 7)
  let best = Infinity
  for (let run = 0; run < 3; run++) {
    const begin = process.cpuUsage()
    let h = data
    for (let i = 0; i < 10000; i++) h = createHash('sha256').update(h).update(data).digest()
    const used = process.cpuUsage(begin)
    best = Math.min(best, (used.user + used.system) / 1e6)
  }
  return best
}

const cpus = os.cpus()
const cores = typeof os.availableParallelism === 'function' ? os.availableParallelism() : cpus.length
const speeds = cpus.map((c) => c.speed).filter((s) => Number.isFinite(s) && s > 0)
const at = Date.now() / 1000
const seconds = Math.round(workload() * 1000) / 1000
const machine = {
  id: os.hostname(),
  os: process.platform,
  arch: process.arch,
  cpu: (cpus[0]?.model || 'unknown').trim(),
  cores,
  kind: `${process.platform} ${process.arch}, ${cores} cores`,
  power: {
    governor: read('/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor'),
    profile: read('/sys/firmware/acpi/platform_profile'),
  },
  // The load when the check began, before its own work: a run begun past the cores is noisy (another program's load).
  load: Math.round(os.loadavg()[0] * 100) / 100,
  clock_mhz: speeds.length ? Math.round(speeds.reduce((a, b) => a + b, 0) / speeds.length) : null,
  speed: { at: Math.round(at * 1000) / 1000, seconds, reference: REFERENCE, factor: Math.round((seconds / REFERENCE) * 1000) / 1000 },
}
process.stdout.write(`${JSON.stringify(machine, null, 2)}\n`)
