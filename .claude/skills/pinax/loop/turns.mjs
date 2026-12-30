// turns.mjs: the turns full checks take on a machine, so that no more run at once than it has cores for. The turns are
// the machine's, not a clone's: files named 1, 2 and so on in $XDG_STATE_HOME/check-turns/ (by default
// ~/.local/state/check-turns/), one for every `turns.cores` cores and at least one, each held by whoever locks it with
// flock, another project's program as well. The gate locks one through a file it keeps open, which the system closes when
// the gate ends, however it ends; what the gate starts does not inherit it, so nothing that outlives a check holds its turn.
// Beside them each gate that has a turn or waits for one keeps a note of who it is (<pid>.json), for drive/pulse to name,
// locked the same way: one that nobody holds is of a gate that was killed, and says nothing. D-096.
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fault, now, readJson, writeJson } from './lib.mjs'

const folder = () => path.join(process.env.XDG_STATE_HOME || path.join(os.homedir(), '.local', 'state'), 'check-turns')
const numbersOf = (cfg) => Array.from({ length: Math.max(1, Math.floor(os.availableParallelism() / cfg.turns.cores)) }, (_, i) => i + 1)
// A file of the folder locked, as it is open, or null while another holds it.
const lock = (name) => {
  const file = path.join(folder(), String(name))
  const fd = fs.openSync(file, 'a')
  const done = spawnSync('flock', ['-n', '3'], { stdio: ['ignore', 'ignore', 'pipe', fd], encoding: 'utf8' })
  if (done.status === 0) return fd
  fs.closeSync(fd)
  if (done.status !== 1) fault(`flock could not lock ${file}: ${(done.error?.message || done.stderr || `exit ${done.status}`).trim()}`)
  return null
}
const notes = () =>
  fs
    .readdirSync(folder())
    .filter((n) => /^\d+\.json$/.test(n))
    .filter((n) => {
      const fd = lock(n)
      if (fd !== null) fs.closeSync(fd)
      return fd === null
    })
    .flatMap((n) => readJson(path.join(folder(), n)) || [])
const sinceText = (at) => `for ${Math.floor((Date.now() - Date.parse(at)) / 60000)} min`

// Who has each turn and who waits for one, a line each.
export const turnLines = (cfg) => {
  fs.mkdirSync(folder(), { recursive: true })
  const known = notes()
  const holderOf = (n) => {
    const fd = lock(n)
    if (fd !== null) {
      fs.closeSync(fd)
      return 'free'
    }
    const note = known.find((x) => x.turn === n)
    return note ? `${note.who}, ${sinceText(note.at)}` : 'a program of another project'
  }
  return [...numbersOf(cfg).map((n) => `turn ${n}: ${holderOf(n)}`), ...known.filter((x) => !x.turn).map((x) => `waits for a turn: ${x.who}, ${sinceText(x.at)}`)]
}

// A turn for `who`: the first that is free, waited for as long as the config's `turns.wait` seconds. `waited` is when it
// waited, null when one was free at once; `release` gives the turn back, and is null when none was free in that time.
export const takeTurn = async (cfg, who) => {
  fs.mkdirSync(folder(), { recursive: true })
  const name = `${process.pid}.json`
  const file = path.join(folder(), name)
  let noted = null
  const note = (turn) => {
    noted ??= lock(name)
    writeJson(file, { who, turn, at: now() })
  }
  const forget = () => {
    fs.rmSync(file, { force: true })
    if (noted !== null) fs.closeSync(noted)
  }
  const from = Date.now()
  const waitedOf = () => ({ at: new Date(from).toISOString(), end: now(), seconds: Math.round((Date.now() - from) / 1000) })
  for (let waits = false; ; waits = true) {
    for (const n of numbersOf(cfg)) {
      const fd = lock(n)
      if (fd === null) continue
      note(n)
      const release = () => {
        forget()
        fs.closeSync(fd)
      }
      return { waited: waits ? waitedOf() : null, release }
    }
    if (!waits) {
      process.stderr.write(`the check waits for a turn, ${Math.round(cfg.turns.wait / 60)} minutes at most: ${turnLines(cfg).join('; ')}\n`)
      note(null)
    }
    if (Date.now() - from >= cfg.turns.wait * 1000) {
      forget()
      return { waited: waitedOf(), release: null }
    }
    await new Promise((done) => setTimeout(done, 1000))
  }
}
