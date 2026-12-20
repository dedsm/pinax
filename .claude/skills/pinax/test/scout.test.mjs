// The build loop's offline tests of the scout (ST86, P51's trial): `scripts/dev test
// .claude/skills/pinax/test/scout.test.mjs`, and every file of the folder in scripts/check.d/loop. The world each test
// builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, LOOP, world, request, toolResult, usage, nextOf, build, tallied, lineOf } from './harness.mjs'

// A retro held at `at`, as the retro step records one in the clone's shared git directory.
const retroHeld = (w, at, landed = 1) => {
  const shared = path.join(w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir']), 'pinax-loop')
  fs.mkdirSync(shared, { recursive: true })
  fs.appendFileSync(path.join(shared, 'retros.jsonl'), `${JSON.stringify({ at, landed, crossed: [], proposals: [] })}\n`)
}
// The scout of a build (ST86), as Claude Code records one: an agent of session-1 of the scout's type, told only to read
// the brief given, its requests on Haiku from `at` on, a second apart, its last message the digest given.
// Given `handback`, its last message hands the digest back by the hand-back tool, with no text.
const scoutAgent = (w, id, briefFile, digest, { at = new Date().toISOString(), requests = 2, use = usage(100000, 1000, 10000), type = 'pinax-scout', description = 'scout', handback = false } = {}) => {
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
  fs.mkdirSync(folder, { recursive: true })
  const t0 = Date.parse(at)
  const lines = [
    { type: 'user', timestamp: at, message: { role: 'user', content: `Read ${briefFile} and do what it says.` } },
    ...Array.from({ length: requests }, (_, i) => ({
      type: 'assistant',
      timestamp: new Date(t0 + (i + 1) * 1000).toISOString(),
      message: { id: `${id}-${i + 1}`, model: 'claude-haiku-5-5', content: i === requests - 1 && handback ? [{ type: 'tool_use', id: `${id}-h`, name: 'SubagentHandback', input: { message: digest } }] : [{ type: 'text', text: i === requests - 1 ? digest : 'Reading.' }], usage: use },
    })),
  ]
  fs.writeFileSync(path.join(folder, `agent-${id}.jsonl`), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
  fs.writeFileSync(path.join(folder, `agent-${id}.meta.json`), JSON.stringify({ agentType: type, description }))
}
// An M story: the scout's trial covers M builds alone.
const M = { size: 'M', size_reason: 'one concern: a command and its refusal' }
// A digest as a scout ends with one: each entry a path with its line range and its first line, as a command printed it.
const DIGEST = [
  '# Where things are',
  '',
  '- `crates/pinax-kernel/src/lib.rs:1-1`: the kernel; `pub fn kernel() {}`',
  '- tests/src/lib.rs:1 — the harness: `//! harness`',
  '- `crates/nowhere/src/lib.rs`: not there, never counted',
].join('\n')
const configOf = () => JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))

test("the scout is an agent of its own on Haiku, with the read tools and the loop's read guard, and the config declares its trial", () => {
  const file = path.join(CHECKOUT, '.claude/agents/pinax-scout.md')
  assert.ok(fs.existsSync(file), `the scout's agent file: ${file}`)
  const agent = fs.readFileSync(file, 'utf8')
  const front = agent.match(/^---\n([\s\S]*?)\n---\n/)?.[1]
  assert.ok(front, `the agent file has its frontmatter: ${agent.slice(0, 400)}`)
  assert.match(front, /^name: pinax-scout$/m)
  assert.match(front, /^model: haiku$/m)
  assert.match(front, /^tools: Bash, Read, Grep, Glob$/m, 'the read tools alone')
  assert.match(front, /PreToolUse[\s\S]*matcher: 'Read\|Bash'[\s\S]*loop\/guard\.mjs/, "the loop's read guard")
  const scout = configOf().models?.scout
  assert.ok(scout, 'the config declares the scout under models')
  assert.equal(scout.model, 'haiku')
  assert.deepEqual(scout.sizes, ['M'], 'M builds alone')
  assert.equal(scout.builds, 3, 'three builds')
})

test('for an M build the trial covers, next names the scout between the brief and the tests, and its brief asks for a digest of where things are', () => {
  const w = world('scout-m', { story: M })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.models.scout, { model: 'haiku', trial: true }, 'the brief records the scout')
  assert.match(brief.err, /^scout: haiku\b/m, 'and says so')
  const next = nextOf(w)
  assert.equal(next.step, 'scout', `the scout before the tests: ${JSON.stringify(next)}`)
  assert.match(next.run, /pinax-scout/, 'started as its own agent')
  assert.match(next.run, /scout-brief\.md and do what it says/)

  const file = path.join(w.records, 'scout-brief.md')
  assert.ok(fs.existsSync(file), 'its brief is written beside the facts file')
  const text = fs.readFileSync(file, 'utf8')
  assert.ok(text.includes(path.join(w.work, said.facts)), `it gives the facts file by its absolute path: ${text}`)
  for (const thing of [/harness/, /closest command of the same kind/, /ports/, /published parts/, /refusal code/, /config key/, /tool or crate/]) {
    assert.match(text, thing, `it asks where each thing the code will call, extend or follow is: ${thing}`)
  }
  assert.match(text, /line range/)
  assert.match(text, /signature or first line/)
  assert.match(text, /as a command printed it, never paraphrased/)
  assert.match(text, /brain's behaviour and the glossary's text/, 'what the facts file prints is not restated')
  assert.match(text, /20,000 tokens/, 'its bound')

  // Its digest recorded from its own transcript: the tests are next.
  scoutAgent(w, 's1', file, DIGEST)
  const recorded = w.loop('scout', 'record', 's1')
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
  assert.equal(fs.readFileSync(path.join(w.records, 'digest.md'), 'utf8').trim(), DIGEST, 'the digest kept as the scout wrote it')
  const record = JSON.parse(fs.readFileSync(path.join(w.records, 'scout.json'), 'utf8'))
  assert.deepEqual(record.paths, ['crates/pinax-kernel/src/lib.rs', 'tests/src/lib.rs'], 'the files it names that the checkout holds')
  assert.equal(record.agent, 's1')
  assert.equal(nextOf(w).step, 'tests')
})

test("the scout's digest handed back by the hand-back tool is the digest, never a message before it", () => {
  const w = world('scout-handback', { story: M })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  scoutAgent(w, 'h1', path.join(w.records, 'scout-brief.md'), DIGEST, { handback: true })
  const recorded = w.loop('scout', 'record', 'h1')
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
  assert.equal(fs.readFileSync(path.join(w.records, 'digest.md'), 'utf8').trim(), DIGEST, 'the hand-back, not "Reading."')
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(w.records, 'scout.json'), 'utf8')).paths, ['crates/pinax-kernel/src/lib.rs', 'tests/src/lib.rs'])
})

test("the scout's record refuses an agent not of the scout's type, or not told only to read its brief", () => {
  const w = world('scout-refused', { story: M })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  const file = path.join(w.records, 'scout-brief.md')
  scoutAgent(w, 'r1', file, DIGEST, { type: 'pinax-reader' })
  const typed = w.loop('scout', 'record', 'r1')
  assert.equal(typed.status, 2, typed.out + typed.err)
  assert.match(typed.err, /pinax-scout/)
  scoutAgent(w, 'r2', path.join(w.records, 'facts.md'), DIGEST)
  const told = w.loop('scout', 'record', 'r2')
  assert.equal(told.status, 2, told.out + told.err)
  assert.match(told.err, /scout-brief\.md/)
  assert.equal(nextOf(w).step, 'scout', 'no digest recorded: the scout is still next')
})

test('no scout for an S build, nor once the trial has counted its builds', () => {
  const s = world('scout-s')
  const brief = s.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.equal(JSON.parse(brief.out).models.scout, undefined, 'an S build has none')
  assert.doesNotMatch(brief.err, /^scout:/m)
  assert.equal(nextOf(s).step, 'tests')
  assert.ok(!fs.existsSync(path.join(s.records, 'scout-brief.md')), 'and no brief')

  // Three landed M builds the trial covered, each with its scout's role: the trial has counted its builds.
  const w = world('scout-counted', { story: M })
  for (const [i, story] of ['ST90', 'ST91', 'ST92'].entries()) build(w, story, `2026-12-0${i + 1}T10:00:00Z`, null, { scout: { dollars: 0.4 } })
  const after = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(after.status, 0, after.err)
  assert.equal(JSON.parse(after.out).models.scout, undefined, 'the trial is over')
  assert.equal(nextOf(w).step, 'tests')
  assert.ok(!fs.existsSync(path.join(w.records, 'scout-brief.md')))

  // Two counted: the trial goes on.
  const two = world('scout-two', { story: M })
  for (const [i, story] of ['ST90', 'ST91'].entries()) build(two, story, `2026-12-0${i + 1}T10:00:00Z`, null, { scout: { dollars: 0.4 } })
  assert.equal(two.loop('brief', 'EP1', 'ST01').status, 0)
  assert.equal(nextOf(two).step, 'scout')
})

test("the report counts the scout as a role of its own, and the bytes the builder read before its first write of files its digest named", () => {
  const w = world('scout-report', { story: M })
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  scoutAgent(w, 's1', path.join(w.records, 'scout-brief.md'), DIGEST, { at: at(5) })
  assert.equal(w.loop('scout', 'record', 's1').status, 0)
  const read = (id, file) => ({ type: 'tool_use', id, name: 'Read', input: { file_path: path.join(w.work, file) } })
  const shell = (id, command) => ({ type: 'tool_use', id, name: 'Bash', input: { command } })
  w.transcript([
    request('m1', at(10), usage(20000, 10, 5000), [read('r1', 'crates/pinax-kernel/src/lib.rs')]),
    toolResult('r1', at(11), 'k'.repeat(500)),
    // A file the digest named, read through the shell, and one it did not name, which counts not.
    request('m2', at(20), usage(26000, 10, 1000), [shell('r2', 'sed -n 1,5p tests/src/lib.rs'), read('r3', 'Cargo.toml')]),
    toolResult('r2', at(21), 'h'.repeat(100)),
    toolResult('r3', at(21), 'c'.repeat(700)),
    request('m3', at(30), usage(30000, 10, 1000), [{ type: 'tool_use', id: 'w1', name: 'Write', input: { file_path: path.join(w.work, 'tests/tests/a.rs'), content: 'x' } }]),
    toolResult('w1', at(31), 'ok'),
    // After the first write, nothing counts.
    request('m4', at(40), usage(31000, 10, 1000), [read('r4', 'crates/pinax-kernel/src/lib.rs')]),
    toolResult('r4', at(41), 'k'.repeat(900)),
  ])
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  const scout = r.usage.roles.scout
  assert.ok(scout, `a role of its own: ${JSON.stringify(Object.keys(r.usage.roles))}`)
  assert.equal(scout.model, 'claude-haiku-5-5')
  assert.equal(scout.requests, 2)
  // Two requests at Haiku's prices: 100,000 cache reads, 1,000 out, 10,000 cache writes at the 1-hour rate, 10 in, each.
  assert.deepEqual(scout.by_kind, { input: 0, output: 0.01, cache_read: 0.02, cache_write: 0.04 }, 'its dollars by kind of token')
  assert.equal(scout.dollars, 0.07)
  assert.deepEqual(r.models.scout, { model: 'haiku', trial: true }, 'the report says the trial covered it')
  assert.equal(r.reading.requests, 2, 'the reading before the first write, as every feat report keeps it')
  assert.equal(r.reading.context, 6000)
  assert.equal(r.reading.digest_bytes, 600, "the bytes it read of the files the digest named, by any tool")
})

test("the scout's measure is declared with the decision it serves and retires at the retro after the trial has counted its builds", () => {
  const declared = configOf().measures.list.find((m) => m.key === 'scout')
  assert.ok(declared, 'the config declares the scout measure')
  assert.match(declared.decision, /Haiku/)
  assert.match(declared.decision, /Sonnet/)
  assert.match(declared.decision, /drop/)
  assert.equal(declared.retires?.rule, 'scout')

  const w = world('scout-tally', { story: M })
  // Four M builds before the trial, then two it covered.
  const before = { requests: 30, context: 100000, facts_bytes: 20000, reread_bytes: 5000 }
  for (const [i, story] of ['ST80', 'ST81', 'ST82', 'ST83'].entries()) {
    build(w, story, `2026-12-0${i + 1}T10:00:00Z`, null, { dollars: 12, severities: { medium: 2 }, reading: before })
  }
  // An S build is none of either side.
  build(w, 'ST84', '2026-12-05T10:00:00Z', null, { size: 'S', dollars: 30, severities: { high: 5 }, reading: { ...before, requests: 90 } })
  const trial = { requests: 10, context: 40000, facts_bytes: 20000, reread_bytes: 1000, digest_bytes: 6000 }
  for (const [i, story] of ['ST86', 'ST87'].entries()) {
    build(w, story, `2026-12-0${i + 6}T10:00:00Z`, null, { dollars: 9, severities: { medium: 1 }, reading: trial, scout: { dollars: 0.4 } })
  }
  let { out, text } = tallied(w)
  const s = out.scout
  assert.ok(s, `the tally sets the trial apart: ${Object.keys(out)}`)
  assert.equal(s.of, 3)
  assert.deepEqual(
    { builds: s.trial.builds, dollars: s.trial.dollars, requests: s.trial.requests, context: s.trial.context, findings: s.trial.findings, digest_bytes: s.trial.digest_bytes, scout_dollars: s.trial.scout_dollars },
    { builds: 2, dollars: 9, requests: 10, context: 40000, findings: 1, digest_bytes: 6000, scout_dollars: 0.4 },
  )
  assert.deepEqual(
    { builds: s.before.builds, dollars: s.before.dollars, requests: s.before.requests, context: s.before.context, findings: s.before.findings },
    { builds: 4, dollars: 12, requests: 30, context: 100000, findings: 2 },
    'against the M builds before it',
  )
  lineOf(text, 'scout', '2 of 3', '$9.00', '$12.00')
  assert.equal(out.measures.find((m) => m.key === 'scout').due, false, 'the trial is still counting')

  // The third build counted, then a retro after it: the measure is past its retirement.
  build(w, 'ST88', '2026-12-08T10:00:00Z', null, { dollars: 9, severities: { medium: 1 }, reading: trial, scout: { dollars: 0.4 } })
  ;({ out } = tallied(w))
  assert.equal(out.measures.find((m) => m.key === 'scout').due, false, 'counted, but no retro after it yet')
  retroHeld(w, '2026-12-09T10:00:00Z')
  ;({ out, text } = tallied(w))
  assert.equal(out.measures.find((m) => m.key === 'scout').due, true)
  lineOf(text, 'due for deletion', declared.measure)
})

test("the feat skill starts the scout when next names it and writes the tests from its digest; the README and AGENTS.md name it", () => {
  const skill = fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/skills/feat/SKILL.md'), 'utf8')
  const first = skill.match(/^1\. \*\*Brief\*\*[\s\S]*?(?=^2\. )/m)?.[0]
  assert.ok(first, 'the first step')
  assert.match(first, /scout/)
  assert.match(first, /pinax-scout/)
  assert.match(first, /digest/)
  assert.match(first, /only the ranges? (?:you|it) will edit/)
  const readme = fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/README.md'), 'utf8')
  assert.match(readme, /scout/)
  assert.match(readme, /`models\.scout`/, 'its trial')
  assert.match(readme, /\(`scout`\)/, 'its measure in the table of measures')
  const agents = fs.readFileSync(path.join(CHECKOUT, 'AGENTS.md'), 'utf8')
  assert.match(agents, /^\| `\.claude\/agents\/pinax-scout\.md` \|/m, "AGENTS.md's table names the agent's file")
})
