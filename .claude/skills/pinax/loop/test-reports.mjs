// test-reports.mjs: the tests a run's JUnit reports hold, by path, and whether the gate ran those a CI job saw fail: what the
// gate, its done check, CI and send each decide by; and what those that failed at a gate said, kept in the build's records.
import fs from 'node:fs'
import path from 'node:path'
import { junitCases, recordAt } from './lib.mjs'

// The folder of the workspace's package of a name, the folder being named for it.
const crateOf = (root, name) => [`crates/${name}`, `tools/${name}`, name].find((p) => name && fs.existsSync(path.join(root, p, 'Cargo.toml'))) || null
// A test of a JUnit report as scripts/dev test takes it: a loop test's file, a black-box test in its file, a crate's test
// file, or the crate; null when the checkout holds none of it.
const testPath = (root, c) => {
  const there = (p) => fs.existsSync(path.join(root, p))
  const at = () => {
    if (c.file) return path.relative(root, path.resolve(root, c.file))
    const [pkg, target] = c.classname.split('::')
    const crate = crateOf(root, pkg)
    if (crate && crate !== 'tests') return target && there(`${crate}/tests/${target}.rs`) ? `${crate}/tests/${target}.rs` : crate
    const [file, ...rest] = c.name.replace(/^r#/, '').split('::')
    return rest.length ? `tests/tests/${file}.rs::${rest.join('::')}` : target ? `tests/tests/${target}.rs::${file}` : null
  }
  const p = at()
  return p && there(p.split('::')[0]) ? p : null
}
// The tests a run's reports hold, those that failed unless `all`, each by its path.
export const failedTests = (root, dir, since = 0, { all = false } = {}) => [...new Set(casesOf(root, dir, since).filter((c) => all || c.failed).map((c) => c.path))].sort()
// Each test a run's reports hold: its path, its own name, whether it failed, and what one that did said and printed.
export const casesOf = (root, dir, since = 0) =>
  reportsIn(dir, since).flatMap(junitCases).map((c) => ({ path: testPath(root, c), name: c.name, failed: Boolean(c.failed), said: c.said, printed: c.printed })).filter((c) => c.path)
// The JUnit reports a run wrote into a folder.
const reportsIn = (dir, since) => {
  try {
    return fs.readdirSync(dir).filter((n) => n.endsWith('.xml')).map((n) => path.join(dir, n)).filter((f) => fs.statSync(f).mtimeMs + 1000 >= since)
  } catch {
    return []
  }
}

// What the tests that failed at the story's gates said, each gate's after the one before it: a text to read, which stays on
// the machine with the build's other records (drive/remove keeps them) and which nothing shared is made from.
export const SAID = 'failed-tests.txt'
const MOST = 16000
const bounded = (text) => (text.length <= MOST ? text : `${text.slice(0, MOST / 2)}\n… ${text.length - MOST} characters left out …\n${text.slice(-MOST / 2)}`)
// The runs of a gate, each its tests (casesOf) and what it printed, which alone holds what a test of the loop's did. nextest
// gives what a test said again amid what it printed: it is kept once, by itself, so no length of the rest cuts it out.
export const keepSaid = (dir, gate, runs) => {
  const parts = runs.flatMap(({ cases, printed = '' }) => {
    const failed = cases.filter((c) => c.failed)
    const own = failed.map((c) => [`${c.path}: ${c.name}`, c.said, c.printed.replace(c.said, () => '')])
    return [...own, ...(failed.some((c) => c.path.endsWith('.mjs')) ? [["what the run of the loop's tests printed", printed]] : [])]
  })
  const texts = parts.map(([name, ...words]) => `==== ${gate}: ${name}\n${words.map((x) => x.trim()).filter(Boolean).map(bounded).join('\n---- printed\n')}\n\n`)
  if (texts.length) fs.appendFileSync(path.join(dir, SAID), texts.join(''))
  return texts.length > 0
}

// Whether the gate at a commit ran every test a CI job saw fail, by name or in its quick check: that failure is answered.
// One that names no test is not known to be.
export const ranAtGate = (root, dir, tip, job) => {
  const gated = recordAt(dir, 'gate', root, tip)
  if (!gated?.ok || !job.failed.length) return false
  const quick = Object.entries(gated.suite?.suites || {})
    .filter(([name]) => name !== 'loop')
    .flatMap(([, x]) => x.tests.map((t) => t.name.split(' ')))
    .map(([classname, ...name]) => testPath(root, { classname, name: name.join(' ') }))
  const ran = new Set([...(gated.tests || []), ...quick])
  return job.failed.every((p) => ran.has(p) || ran.has(p.split('::')[0]))
}
