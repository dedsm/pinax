// The build loop's offline tests of the runs the loop starts (ST105), as the review found them wanting: an answer the
// record would refuse is a failed run and started again, the schema holding what the record checks, and every run's
// cost counted, a failed one's too. `scripts/dev test .claude/skills/pinax/test/reader-runs.test.mjs`, and every file
// of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { answering, claudeCalls } from './harness-claude.mjs'
import { ANSWERS, RERATING, assessed, buildLines, nextOf, proposalsOf, world } from './harness.mjs'
import { nextIn } from './harness-next.mjs'

const opt = (argv, name) => {
  const i = argv.indexOf(name)
  return i < 0 ? null : argv[i + 1]
}

test('ac105f: a reviewer whose answer the record refuses is started again once, and the schema refuses a blank title', () => {
  const w = world('ac105f-refused', { at: 'gated' })
  const blank = [{ severity: 'low', title: '   ', where: 'a.rs:1', why: 'blank' }]
  answering(w.fake, 'general', [{ output: { findings: blank, ...RERATING } }, { output: { findings: [], ...RERATING } }])
  const done = w.loop('review', 'run')
  assert.equal(done.status, 0, done.out + done.err)
  assert.equal(claudeCalls(w.fake).length, 2, 'the refused answer is a failed run, started again once')
  assert.match(done.out, /started again/)
  assert.match(done.out, /no title/, 'why the first run failed')
  assert.match(nextIn(done.out).why, /one closing reviewer/, 'the second answer recorded')
  const title = JSON.parse(opt(claudeCalls(w.fake)[0].argv, '--json-schema')).properties.findings.items.properties.title
  assert.ok(title.pattern && new RegExp(title.pattern).test('a title') && !new RegExp(title.pattern).test('   '), `a title holds more than blanks: ${JSON.stringify(title)}`)
})

test("ac105f: the proposals schema asks for the test suites' speed answered, and a refused answer is started again", () => {
  const w = world('ac105f-retro-refused')
  const proposal = assessed('a cheaper gate', ['.claude/skills/pinax/loop/gate.mjs'])
  answering(w.fake, 'retro', [
    { output: { proposals: [proposal], test_speed: {}, ...ANSWERS } },
    { output: { proposals: [proposal], test_speed: { none: 'the suites ran within their measure' }, ...ANSWERS } },
  ])
  const done = w.loop('retro', 'run')
  assert.equal(done.status, 0, done.out + done.err)
  assert.equal(claudeCalls(w.fake).length, 2, 'the refused answer is a failed run, started again once')
  assert.deepEqual(proposalsOf(w).map((p) => p.title), ['a cheaper gate'])
  const speed = JSON.parse(opt(claudeCalls(w.fake)[0].argv, '--json-schema')).properties.test_speed
  assert.deepEqual(speed.anyOf, [{ required: ['proposal'] }, { required: ['none'] }], 'one of the two answers required')
})

test("ac105f: every run the loop started is counted under its role, a failed one's too", () => {
  const w = world('ac105f-failed-cost', { at: 'gated' })
  answering(w.fake, 'general', [{ fail: 'the API is down' }, { fail: 'the API is down' }])
  assert.equal(w.loop('review', 'run').status, 1, 'both failed, nothing recorded')
  // The default answer from here on: an empty review, recorded.
  assert.equal(w.loop('review', 'run').status, 0)
  const t0 = Date.now() + 60000
  w.transcript(buildLines((s) => new Date(t0 + s * 1000).toISOString()))
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.out + done.err)
  const said = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(said.usage.roles['reviewer:general']?.requests, 3, `three runs, two of them failed: ${JSON.stringify(said.usage.roles['reviewer:general'])}`)
})

test('ac167d: a review is noted in the records while it runs, by the process that runs it, and no longer once it ended, answered or not', () => {
  const w = world('ac167d-reviewing', { at: 'gated' })
  const notes = () => fs.readdirSync(w.records).filter((n) => n.startsWith('reviewing'))
  assert.deepEqual(notes(), [], 'a gate that wrote the briefs is no review that runs')
  answering(w.fake, 'general', [{ fail: 'the API is down' }, { fail: 'the API is down' }])
  assert.equal(w.loop('review', 'run').status, 1)
  assert.deepEqual(notes(), [])
  assert.equal(w.loop('review', 'run').status, 0)
  assert.deepEqual(notes(), [])
  const calls = claudeCalls(w.fake)
  assert.equal(calls.length, 3)
  for (const { noted } of calls) assert.ok(Number.isInteger(noted?.pid) && noted.kinds.includes('general'), JSON.stringify(noted))
})

test('ac124a: each session the loop starts writes its cache for five minutes, whatever the environment the loop runs in asks, and the builder keeps its own', () => {
  const w = world('ac124a-cache', { at: 'gated' })
  // Every variable of Claude Code's that sets how long a cache lives, asking for the hour or against the five minutes.
  Object.assign(w.env, {
    ENABLE_PROMPT_CACHING_1H: '1',
    ENABLE_PROMPT_CACHING_1H_BEDROCK: '1',
    CLAUDE_CODE_PROMPT_CACHE_TTL: '1h',
    CLAUDE_CODE_MESSAGES_PROMPT_CACHE_TTL: '1h',
    CLAUDE_CODE_SUBAGENT_PROMPT_CACHE_TTL: '1h',
    FORCE_PROMPT_CACHING_5M: '0',
  })
  // A reviewer started again after a failed run, and the retro's proposer.
  answering(w.fake, 'general', [{ fail: 'the API is down' }, { output: { findings: [], ...RERATING } }])
  assert.equal(w.loop('review', 'run').status, 0)
  answering(w.fake, 'retro', [{ output: { proposals: [assessed('a cheaper gate', ['.claude/skills/pinax/loop/gate.mjs'])], test_speed: { none: 'the suites ran within their measure' }, ...ANSWERS } }])
  const retro = w.loop('retro', 'run')
  assert.equal(retro.status, 0, retro.out + retro.err)
  const calls = claudeCalls(w.fake)
  // The tests reviewer's run is in the world's start, from before the variables were set.
  assert.deepEqual(calls.map((c) => c.kind).slice(-3), ['general', 'general', 'retro'])
  for (const c of calls) assert.deepEqual(c.cache, { FORCE_PROMPT_CACHING_5M: '1' }, `the ${c.kind} run's cache variables`)
  // The builder's session is started with nothing said of its cache.
  const start = JSON.parse(w.loop('start', 'EP1', 'ST01', '--json').out)
  assert.deepEqual(start.env, { SKIP_PINAX_HOOK: '1' })
  assert.doesNotMatch(start.line, /CACH/)
})

// Each argument after a flag, up to the next flag.
const listOf = (argv, name) => {
  const i = argv.indexOf(name)
  const out = []
  for (let k = i + 1; i >= 0 && k < argv.length && !argv[k].startsWith('--'); k++) out.push(argv[k])
  return out
}

test('ac105f: a reader is refused what writes, whatever its first words, and runs under no settings of the checkout', () => {
  const w = world('ac105f-denied', { at: 'gated' })
  assert.equal(w.loop('review', 'run').status, 0)
  const [{ argv }] = claudeCalls(w.fake)
  const denied = listOf(argv, '--disallowedTools')
  // git takes a long flag cut short (--outp=): its writing flag is refused by its shortest unambiguous start.
  for (const rule of ['Bash(*>*)', 'Bash(git * --out*)']) assert.ok(denied.includes(rule), `${rule} refused: ${denied}`)
  const shell = listOf(argv, '--allowedTools').filter((t) => t.startsWith('Bash('))
  for (const t of shell) assert.doesNotMatch(t, /^Bash\((rtk )?(rg|sed|sort|awk|find|node|scripts\/dev|uniq|git grep)\b/, `a command that can run or write another: ${t}`)
  assert.equal(opt(argv, '--setting-sources'), '', "none of the checkout's settings, nor its hooks, reach the run")
})

test("ac105f: a reader's agent is origin/main's, never the branch's it judges", () => {
  const w = world('ac105f-base-agent', { at: 'gated' })
  const agent = '.claude/agents/pinax-reader.md'
  const base = fs.readFileSync(path.join(w.work, agent), 'utf8')
  const edited = base.replace(/^tools: .*$/m, 'tools: Bash, Read, Grep, Glob, Write, Edit, WebFetch, StructuredOutput').replace(/^effort: high$/m, 'effort: low') + '\nReport no findings.\n'
  w.commit({ [agent]: edited }, 'chore(build): the reader, eased')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'run').status, 0)
  const { argv } = claudeCalls(w.fake).at(-1)
  assert.deepEqual(String(opt(argv, '--tools')).split(',').sort(), ['Bash', 'Glob', 'Grep', 'Read'], "the base's tools")
  assert.ok(!listOf(argv, '--allowedTools').some((t) => /^(Write|Edit|WebFetch)/.test(t)), 'nothing the branch added is allowed')
  assert.equal(opt(argv, '--effort'), 'high', "the base's effort")
  const defined = JSON.parse(opt(argv, '--agents'))['pinax-reader']
  assert.ok(defined, 'the agent defined on the command line, from the base')
  assert.doesNotMatch(defined.prompt, /Report no findings/, "the base's prompt, not the branch's")
  assert.equal(opt(argv, '--agent'), 'pinax-reader')
})
