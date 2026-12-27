// now-and-then.mjs: the tests that fail now and then. Each test of the browser a sent story adds or changes is run many
// times beside its reviewers, before it lands; and one that failed and then passed on the same code, in a gate or in CI,
// is kept by name with the words it had, for the report, the tally and the retro. Nothing here runs a failed test again.
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { alive, base, blobAt, config, currentStory, dirty, forget, git, head, isSpec, junitCases, launch, now, readJson, recordsOf, refuse, top, treeOf, writeJson } from './lib.mjs'

const digest = (text) => createHash('sha256').update(text).digest('hex').slice(0, 16)

// The test functions of a Rust file by the path its module gives each, and each its words: from its first attribute to the
// brace that ends it, as rustfmt lays a function out: the first at its own indent that an item, a comment or an end follows,
// so a brace in a text it holds is none. With no such brace they go on to the next test, so no change is missed. Why no parser of Rust reads it: D-069.
const ITEM = /^(?:#!?\[|\/\/|(?:pub(?:\([^)]*\))? )?(?:(?:async|const|unsafe|extern) )*(?:fn|mod|struct|enum|union|trait|impl|type|use|static|const|macro_rules!)\b)/
const endOf = (lines, from, to, indent) => {
  for (let i = from; i < to; i++) {
    if (lines[i] !== `${indent}}` && !(i === from && lines[i].endsWith('}'))) continue
    const next = lines.slice(i + 1, to).find((l) => l.trim())
    if (next === undefined || (next.startsWith(indent) && ITEM.test(next.slice(indent.length))) || (indent && next === indent.slice(4) + '}')) return i + 1
  }
  return to
}
const testsIn = (text) => {
  const lines = String(text || '').split('\n')
  const found = []
  const mods = []
  let from = -1
  lines.forEach((line, i) => {
    const [, indent, rest] = /^(\s*)(.*)$/.exec(line)
    const mod = /^(?:pub(?:\([^)]*\))? )?mod (\w+) \{$/.exec(rest)
    const fn = /^(?:pub(?:\([^)]*\))? )?(?:async )?fn (?:r#)?(\w+)/.exec(rest)
    if (mod) mods.push({ indent, name: mod[1] })
    if (rest === '}' && mods.at(-1)?.indent === indent) mods.pop()
    if (rest.startsWith('#[') && from < 0) from = i
    if (fn && from >= 0 && lines.slice(from, i).some((l) => /^\s*#\[(?:\w+::)*test\b/.test(l))) found.push({ name: [...mods.map((m) => m.name), fn[1]].join('::'), from, at: i, indent })
    if (fn || !rest || rest === '}') from = -1
  })
  return new Map(found.map((t, i) => [t.name, lines.slice(t.from, endOf(lines, t.at, found[i + 1]?.from ?? lines.length, t.indent)).join('\n').trimEnd()]))
}
// The words of a test of the loop's, by its title: from its first line to the one that ends it.
const loopTest = (text, title) => {
  const lines = String(text || '').split('\n')
  const at = lines.findIndex((l) => /^test\(/.test(l) && ["'", '"', '`'].some((q) => l.startsWith(`test(${q}${title.replaceAll(q, `\\${q}`)}${q}`)))
  if (at < 0) return null
  const end = lines.findIndex((l, i) => i >= at && /^\}/.test(l))
  return lines.slice(at, end < 0 ? undefined : end + 1).join('\n')
}
// What a test says at a commit or a tree: a digest of its own words, or, for one whose words are not found by its name (a
// crate's own test), the file or folder it is in; null when that is gone.
const wordsAt = (root, rev, { path: at, name }) => {
  const [file, ...fn] = at.split('::')
  const text = /\.\w+$/.test(file) ? blobAt(root, rev, file)?.toString('utf8') : null
  const own = text && (fn.length ? testsIn(text).get(fn.join('::')) : loopTest(text, name))
  return own ? digest(own) : git(['rev-parse', '--verify', '-q', `${rev}:${file}`], { cwd: root, allow: true }) || null
}

// The tests of the browser (by their file, the config's browserFiles) that HEAD holds and the base does not say word for word, in
// whichever file of them it says it.
const changedTests = (root, cfg, tip) => {
  const from = base(root, cfg)
  const files = new RegExp(`^tests/tests/(${cfg.browserFiles})\\.rs$`)
  const touched = (git(['diff', '--name-only', '--no-renames', `${from}..${tip}`], { cwd: root, allow: true }) || '').split('\n').filter((f) => files.test(f))
  const inFiles = (rev) => touched.flatMap((f) => [...testsIn(blobAt(root, rev, f)?.toString('utf8'))].map(([name, words]) => ({ test: `${f}::${name}`, words: digest(words) })))
  const before = new Set(inFiles(from).map((t) => t.words))
  return inFiles(tip).filter((t) => !before.has(t.words))
}

const REPEATS = 'repeats.json'
const NOTE = 'running-repeat.json'
export const REPEAT = 'repeat'
export const repeatRuns = (dir) => {
  const { pid } = readJson(path.join(dir, NOTE), {}) || {}
  return Boolean(pid) && alive(pid)
}
const runsOf = (dir) => readJson(path.join(dir, REPEATS), [])
const short = (tests) => tests.map((t) => t.test)

// The story's changed tests of the browser at a commit: those that wait for their runs, and those that failed at that very
// tree, each with how often. One that passed all its runs in the same words is not run again; one that failed is, at
// another tree, whether its own words changed or the code it checks; one a run said nothing of is still to run.
export const repeatsAt = (root, cfg, dir, story, tip) => {
  if (!cfg.repeat || isSpec(story)) return { owed: [], failed: [] }
  const tree = treeOf(root, tip)
  const runs = runsOf(dir)
  const failed = runs.filter((r) => r.tree === tree).flatMap((r) => r.tests.filter((t) => t.failed).map((t) => ({ test: t.test, said: repeatText(r, t) })))
  const passed = new Set(runs.flatMap((r) => r.tests.filter((t) => t.runs >= r.times && !t.failed).map((t) => `${t.test} ${t.words}`)))
  const left = changedTests(root, cfg, tip).filter((t) => !passed.has(`${t.test} ${t.words}`))
  return { owed: left.filter((t) => !failed.some((x) => x.test === t.test)), failed: failed.map((x) => x.said) }
}
const repeatText = (run, t) =>
  t.failed ? `${t.test} failed ${t.failed} of ${t.runs}` : `${t.test} ran ${t.runs} times of ${run.times}: ${run.tail.at(-1) || `exit ${run.exit}`}`
export const repeatSaid = (root, dir, tip) => {
  const run = runsOf(dir).findLast((r) => r.tree === treeOf(root, tip))
  if (!run) return null
  const bad = run.tests.filter((t) => t.failed || t.runs < run.times)
  return `${run.tests.length} tests of the browser run ${run.times} times each at ${run.commit.slice(0, 12)}, in ${run.seconds} s: ${bad.length ? bad.map((t) => repeatText(run, t)).join('; ') : 'each passed'}`
}

// Those owed, run in one command in the checkout, on the head that was sent; kept by its tree, and only when the checkout
// was that tree to the run's end.
export const repeat = async () => {
  const root = top()
  const cfg = config()
  const story = currentStory(root, cfg, null)
  const dir = recordsOf(root, cfg, story)
  const tip = head(root)
  const { owed } = repeatsAt(root, cfg, dir, story, tip)
  if (!owed.length) return { status: 0, text: `${REPEAT} at ${tip.slice(0, 12)}: no test of the browser left to run`, story }
  if (repeatRuns(dir)) refuse(`${REPEAT} already runs`)
  const note = path.join(dir, NOTE)
  // Asked of git each time: the tests' run is no write of the loop's, so what git said before it is still kept.
  const holds = () => {
    forget()
    return head(root) === tip && !dirty(root).length
  }
  const lost = { status: 1, text: `${REPEAT} at ${tip.slice(0, 12)}: nothing recorded: the checkout changed while it ran`, story, fields: { commit: tip } }
  if (!holds()) return lost
  writeJson(note, { pid: process.pid })
  try {
    const { times } = cfg.repeat
    const report = path.join(root, path.dirname(cfg.checkReports.dir), 'repeat', 'tests.xml')
    fs.rmSync(path.dirname(report), { recursive: true, force: true })
    const began = Date.now()
    const ran = launch(root, cfg, [...cfg.commands.test, ...cfg.red.junit.map((a) => a.replaceAll('{file}', path.relative(root, report))), '--repeat', String(times), ...short(owed)])
    const seconds = Math.round((Date.now() - began) / 100) / 10
    if (!holds()) return lost
    const cases = junitCases(report)
    const tests = owed.map((t) => {
      const mine = cases.filter((c) => `tests/tests/${c.name.replace(/^r#/, '').replace('::', '.rs::')}` === t.test)
      return { ...t, runs: mine.length, failed: mine.filter((c) => c.failed).length }
    })
    const tail = `${ran.stdout}\n${ran.stderr}`.trim().split('\n').slice(-15)
    const run = { commit: tip, tree: treeOf(root, tip), story, times, seconds, exit: ran.status, tests, tail, at: now() }
    writeJson(path.join(dir, REPEATS), [...runsOf(dir), run])
    const ok = tests.every((t) => t.runs >= times && !t.failed)
    return { status: ok ? 0 : 1, text: repeatSaid(root, dir, tip), story, fields: { commit: tip, ok } }
  } finally {
    fs.rmSync(note, { force: true })
  }
}

// What the report keeps of it: the tests run, each once, those that failed with how often, and the time it all took.
export const repeatedOf = (cfg, dir) => {
  if (!cfg.repeat) return null
  const runs = runsOf(dir)
  return {
    times: cfg.repeat.times,
    tests: [...new Set(runs.flatMap((r) => short(r.tests)))].sort(),
    failed: runs.flatMap((r) => r.tests.filter((t) => t.failed).map((t) => ({ test: t.test, failed: t.failed, of: t.runs }))),
    seconds: Math.round(runs.reduce((n, r) => n + r.seconds, 0) * 10) / 10,
  }
}
export const repeatedText = (x) =>
  !x ? null : x.tests.length ? `${x.tests.length} ${x.tests.length === 1 ? 'test' : 'tests'} of the browser run ${x.times} times each, in ${x.seconds} s${x.failed.length ? `; ${x.failed.map((t) => `${t.test} failed ${t.failed} of ${t.of}`).join(', ')}` : ''}` : 'no test of the browser added or changed, so none run again and again'

// The story's failures on code nothing has passed on since, and the tests it then did (`kept`). A run is a gate's (`where`)
// or a job of CI's at an attempt, and `tree` the code it ran on.
const LEDGER = 'now-and-then.json'
const ledgerOf = (dir) => readJson(path.join(dir, LEDGER), { failed: [], kept: [] })
const nameOf = (t) => (t.path.includes('::') ? t.path : `${t.path}: ${t.name}`)
// `failed` are the tests that failed in a run, each its path and name; `passed` says whether one that had failed on that
// tree passed in this run. A test is kept once for each place it failed in, with the words it failed with last.
export const keepFailures = (root, dir, { tree, where, run, failed, passed }) => {
  const was = ledgerOf(dir)
  const next = { failed: [...was.failed], kept: [...was.kept] }
  for (const f of was.failed.filter((x) => x.tree === tree && x.run !== run && !failed.some((t) => nameOf(t) === x.test) && passed(x))) {
    next.failed = next.failed.filter((x) => !(x.test === f.test && x.tree === tree))
    next.kept = next.kept.filter((x) => !(x.test === f.test && x.where === f.where))
    next.kept.push({ test: f.test, where: f.where, path: f.path, name: f.name, words: wordsAt(root, tree, f) })
  }
  for (const t of failed) {
    const one = { test: nameOf(t), path: t.path, name: t.name, tree, where, run, ...(t.job ? { job: t.job } : {}) }
    if (!next.failed.some((x) => x.test === one.test && x.tree === tree && x.run === run)) next.failed.push(one)
  }
  if (JSON.stringify(next) !== JSON.stringify(was)) writeJson(path.join(dir, LEDGER), next)
}
export const nowAndThenOf = (dir) => ledgerOf(dir).kept
export const nowAndThenLines = (kept) => kept.map((x) => `fails now and then: ${x.test}, which failed in ${x.where} and then passed on the same code`)

// Over the builds' reports, oldest first: each such test, once, with the builds it failed in, the words it had in the last of
// them and how many builds that kept such tests landed since.
export const nowAndThenOver = (reports) => {
  const tests = new Map()
  for (const r of reports) {
    if (Array.isArray(r.now_and_then)) for (const t of tests.values()) t.since += 1
    for (const x of r.now_and_then || []) {
      const t = tests.get(x.test) || { test: x.test, builds: [], since: 0 }
      if (!t.builds.includes(r.story)) t.builds.push(r.story)
      tests.set(x.test, Object.assign(t, { path: x.path, name: x.name, words: x.words, since: 0 }))
    }
  }
  return [...tests.values()].sort((a, b) => b.builds.length - a.builds.length || a.test.localeCompare(b.test))
}
// Those the base still says as they were when they last failed: one whose words changed since, or that is gone, was put
// right. One mended in the harness or in the code it checks is told by the builds it did not fail in since.
export const notPutRight = (root, cfg, tests) => tests.filter((t) => t.words && wordsAt(root, cfg.base, t) === t.words)
