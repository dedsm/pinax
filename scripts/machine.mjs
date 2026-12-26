// node scripts/machine.mjs: the machine a check runs on, as JSON on stdout, which `scripts/dev check --junit` writes
// beside its reports (machine.json) before any phase starts: an identity of the system (its host name), the OS and
// architecture, the processor model and core count, the kind of machine (what CI's runners of one label share), its
// power state (the CPU governor and the platform's power profile, each null where the system does not say) and its
// clock. Seconds are comparable on the machine that measured them, in the same power state, alone; the loop sets them
// against no other.
import fs from 'node:fs'
import os from 'node:os'

const read = (file) => {
  try {
    return fs.readFileSync(file, 'utf8').trim() || null
  } catch {
    return null
  }
}

const cpus = os.cpus()
const cores = typeof os.availableParallelism === 'function' ? os.availableParallelism() : cpus.length
const speeds = cpus.map((c) => c.speed).filter((s) => Number.isFinite(s) && s > 0)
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
}
process.stdout.write(`${JSON.stringify(machine, null, 2)}\n`)
