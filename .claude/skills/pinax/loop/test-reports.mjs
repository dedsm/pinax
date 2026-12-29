// test-reports.mjs: the tests a run's JUnit reports hold, by path, and whether the gate ran those a CI job saw fail: what the
// gate, its done check, CI and send each decide by.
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
// Each test a run's reports hold: its path, its own name, and whether it failed.
export const casesOf = (root, dir, since = 0) => {
  let names = []
  try {
    names = fs.readdirSync(dir).filter((n) => n.endsWith('.xml') && fs.statSync(path.join(dir, n)).mtimeMs + 1000 >= since)
  } catch {
    return []
  }
  return names.flatMap((n) => junitCases(path.join(dir, n))).map((c) => ({ path: testPath(root, c), name: c.name, failed: Boolean(c.failed) })).filter((c) => c.path)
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
