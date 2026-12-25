// The harness's snapshots and copies of a world (not a test file itself); beside harness.mjs, whose worlds are each a
// copy of a template (a start) or of a snapshot (a stage a story reached), so a test replays none of the steps before.
import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'

// A folder's files that name `at` (its path, or its path as Claude Code names a project after it), found once: a copy
// of it rewrites each to name its own folder.
export const mangle = (p) => p.replace(/[^A-Za-z0-9]/g, '-')
export const namingOf = (at) =>
  fs
    .readdirSync(at, { recursive: true, withFileTypes: true })
    .filter((e) => e.isFile() && !/[\\/]objects$|[\\/]objects[\\/]/.test(e.parentPath))
    .map((e) => path.join(e.parentPath, e.name))
    .filter((f) => {
      const text = fs.readFileSync(f)
      return text.includes(at + path.sep) || text.includes(`${mangle(at)}-`)
    })
    .map((f) => path.relative(at, f))
// A copy of a template or a snapshot at `dir`: its files' times kept (a brief is found by its time), each file that named
// the source renamed to name the copy, and Claude Code's project folder, named after the clone's path, renamed with it.
export const copyOf = ({ at, naming }, dir) => {
  fs.rmSync(dir, { recursive: true, force: true })
  fs.cpSync(at, dir, { recursive: true, preserveTimestamps: true })
  for (const f of naming.map((rel) => path.join(dir, rel))) {
    const { atime, mtime } = fs.statSync(f)
    fs.writeFileSync(f, fs.readFileSync(f, 'utf8').replaceAll(at + path.sep, dir + path.sep).replaceAll(`${mangle(at)}-`, `${mangle(dir)}-`))
    fs.utimesSync(f, atime, mtime)
  }
  // The stand-in for Claude Code starts fresh in each copy: its log and its answers are the test's own.
  for (const f of ['claude-calls.jsonl', 'answers']) fs.rmSync(path.join(dir, 'fake', f), { recursive: true, force: true })
  const projects = path.join(dir, 'claude', 'projects')
  const from = path.join(projects, mangle(path.join(at, 'work')))
  if (fs.existsSync(from)) fs.renameSync(from, path.join(projects, mangle(path.join(dir, 'work'))))
}
// What a snapshot is built by, one digest, so a snapshot built by other code is never taken: every file under the loop's
// folder (its vendored parser's included), the harness's modules, and each file a world copies from the checkout.
let code = null
const codeOf = ({ loop, harness, files }) => {
  if (code) return code
  const hash = crypto.createHash('sha256')
  const all = [
    ...fs.readdirSync(loop, { recursive: true }).map((n) => path.join(loop, n)),
    ...fs.readdirSync(harness).filter((n) => /^harness.*\.mjs$/.test(n)).map((n) => path.join(harness, n)),
    ...files,
  ]
  for (const file of all.sort()) {
    if (fs.existsSync(file) && fs.statSync(file).isFile()) hash.update(`${file}\0`).update(fs.readFileSync(file))
  }
  code = hash.digest('hex')
  return code
}
// A snapshot shared by every test file's process of a run (and the runs after it while the code is the same), under
// tmp/loop-test/.snapshots/<digest>: the first process to want it builds it, holding a lock folder, and writes its
// list of files that name its folder last, which the others wait for (60 s at most, then build their own).
// The loop steps its building ran are kept with it, and each process that starts a test at it notes them where
// LOOP_TEST_STEPS names as one line, `snapshot <name> <steps>`, which scripts/check.d/loop counts once a suite whoever
// built it and when: a suite's count is the same whether its snapshots are cold or warm. A snapshot built from another
// keeps the other's line beside its own steps, and notes both.
const sleep = (ms) => Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms)
const stepsIn = (file, build) => {
  const was = process.env.LOOP_TEST_STEPS
  fs.rmSync(file, { force: true })
  process.env.LOOP_TEST_STEPS = file
  try {
    build()
  } finally {
    if (was === undefined) delete process.env.LOOP_TEST_STEPS
    else process.env.LOOP_TEST_STEPS = was
  }
  const lines = fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter(Boolean) : []
  fs.rmSync(file, { force: true })
  const from = lines.filter((l) => l.startsWith('snapshot '))
  return { steps: lines.length - from.length, from }
}
export const sharedSnapshot = (base, by, staged, build) => {
  const name = crypto.createHash('sha256').update(`${codeOf(by)}\0${staged}`).digest('hex').slice(0, 16)
  const at = path.join(base, '..', '.snapshots', name)
  const done = `${at}.json`
  const ready = () => (fs.existsSync(done) ? { at, ...JSON.parse(fs.readFileSync(done, 'utf8')) } : null)
  const noted = (snapshot) => {
    if (process.env.LOOP_TEST_STEPS) fs.appendFileSync(process.env.LOOP_TEST_STEPS, [...snapshot.from, `snapshot ${name} ${snapshot.steps}`].map((l) => `${l}\n`).join(''))
    return snapshot
  }
  if (ready()) return noted(ready())
  fs.mkdirSync(path.dirname(at), { recursive: true })
  // A lock older than ten minutes is a build that died: taken over.
  try {
    if (Date.now() - fs.statSync(`${at}.lock`).mtimeMs > 600000) fs.rmSync(`${at}.lock`, { recursive: true, force: true })
  } catch {}
  let mine = true
  try {
    fs.mkdirSync(`${at}.lock`)
  } catch {
    mine = false
  }
  if (mine) fs.rmSync(at, { recursive: true, force: true })
  if (!mine) {
    for (let waited = 0; waited < 60000 && !ready() && fs.existsSync(`${at}.lock`); waited += 50) sleep(50)
    if (ready()) return noted(ready())
  }
  const own = mine ? at : `${at}-${process.pid}`
  let built
  try {
    built = stepsIn(`${own}.steps`, () => build(path.relative(base, own)))
  } catch (e) {
    // Its lock let go: the tests that wait for it build their own at once, each failing with its own reason.
    if (mine) fs.rmSync(`${at}.lock`, { recursive: true, force: true })
    throw e
  }
  const { steps, from } = built
  const naming = namingOf(own)
  if (mine) fs.writeFileSync(done, JSON.stringify({ naming, steps, from }))
  return noted({ at: own, naming, steps, from })
}
