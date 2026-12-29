// The build loop's offline tests of the loop starting its own reviewers and the retro's proposer (ST105): through
// Claude Code's non-interactive mode (the harness's stand-in for `claude -p`, harness-claude.mjs), as the pinax-reader
// agent at the role's model and high effort, read-only tools given, its answer held to a schema generated from what
// the loop checks before it records it; one command a review, its reviewers side by side.
// `scripts/dev test .claude/skills/pinax/test/runner.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { answering, claudeCalls } from './harness-claude.mjs'
import { ANSWERS, CHECKOUT, RERATING, assessed, buildLines, nextOf, proposalsOf, world } from './harness.mjs'
import { nextIn, stepNext } from './harness-next.mjs'

const opt = (argv, name) => {
  const i = argv.indexOf(name)
  return i < 0 ? null : argv[i + 1]
}
const READ_ONLY = ['Bash', 'Glob', 'Grep', 'Read']
const toolsOf = (argv, name) => String(opt(argv, name) || '').split(/[ ,]+/).filter(Boolean).sort()
// What --allowedTools allows without asking: each argument after it, up to the next flag.
const allowedOf = (argv) => {
  const i = argv.indexOf('--allowedTools')
  const out = []
  for (let k = i + 1; i >= 0 && k < argv.length && !argv[k].startsWith('--'); k++) out.push(...argv[k].split(',').map((t) => t.trim()).filter(Boolean))
  return out
}
// The shell allowed only in commands that read: never Bash whole, and none of these, which write or reach outside.
const WRITERS = /^(git (grep|push|commit|reset|checkout|switch|stash|rebase|merge|tag|branch|update-ref|config|clean|rm|mv|add|worktree|fetch|pull|clone|gc|prune)|rm|mv|cp|tee|dd|uniq|curl|wget|ssh|gpg|chmod|chown|ln|touch|mkdir|sh|bash|zsh|env|sudo|python|perl|claude|gh|find|xargs|sed -i|node -e)(\s|$)/
const readOnlyAllowed = (argv) => {
  const allowed = allowedOf(argv)
  for (const t of ['Read', 'Grep', 'Glob']) assert.ok(allowed.includes(t), `${t} allowed: ${allowed}`)
  assert.ok(!allowed.includes('Bash'), `the shell is never allowed whole: ${allowed}`)
  const shell = allowed.filter((t) => t.startsWith('Bash'))
  assert.ok(shell.length > 0, 'some reading commands allowed')
  for (const t of shell) {
    const m = /^Bash\((.+?)(:\*)?\)$/.exec(t)
    assert.ok(m, `a scoped shell rule: ${t}`)
    assert.doesNotMatch(m[1], WRITERS, `${t} allows a command that writes or reaches outside`)
  }
  for (const t of allowed) assert.ok(['Read', 'Grep', 'Glob'].includes(t) || t.startsWith('Bash('), `only reading tools allowed: ${t}`)
}

test('ac105f: review run starts each reviewer as the pinax-reader agent, at its model and high effort, read-only tools given, its answer held to a schema', () => {
  const w = world('ac105f-start', { at: 'gated' })
  const general = [{ severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'it reads oddly' }]
  answering(w.fake, 'general', [{ output: { findings: general, ...RERATING } }])
  const done = w.loop('review', 'run')
  assert.equal(done.status, 0, done.out + done.err)
  const calls = claudeCalls(w.fake)
  assert.deepEqual(
    calls.map((c) => c.kind),
    ['general'],
    'the reviewer next names, started once',
  )
  const { argv, env, cwd } = calls[0]
  assert.equal(cwd, w.work, 'in the checkout')
  assert.match(opt(argv, '-p'), /^Read \S*review-brief-general-[0-9a-f]{12}\.md and do what it says\.$/)
  assert.equal(opt(argv, '--agent'), 'pinax-reader')
  assert.equal(opt(argv, '--model'), 'opus')
  assert.equal(opt(argv, '--effort'), 'high')
  assert.equal(opt(argv, '--output-format'), 'json')
  assert.deepEqual(toolsOf(argv, '--tools'), READ_ONLY, 'its tools given explicitly, read-only')
  readOnlyAllowed(argv)
  assert.equal(opt(argv, '--permission-mode'), 'dontAsk', 'what is not allowed is refused, never asked')
  assert.match(opt(argv, '--session-id'), /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/)
  assert.equal(env.SKIP_PINAX_HOOK, '1', "the installed session hook silenced (AC119d)")
  assert.equal(env.SKIP_BRAIN_HOOK, null, 'no other variable set')
  assert.equal(env.CLAUDECODE, null, 'not told it runs inside the build session')
  // The schema is what the loop checks before it records: the four severities, and the general reviewer's re-rating required.
  const schema = JSON.parse(opt(argv, '--json-schema'))
  const finding = schema.properties.findings.items
  assert.deepEqual(finding.properties.severity.enum, ['critical', 'high', 'medium', 'low'])
  assert.ok(finding.required.includes('title') && finding.required.includes('severity'))
  for (const k of ['findings', 'size', 'size_reason', 'risk', 'risk_reason']) assert.ok(schema.required.includes(k), `the general schema requires ${k}`)
  assert.deepEqual(schema.properties.risk.enum, ['low', 'medium', 'high'])
  // Recorded from its output: the finding, the reviewer's run (its session, its transcript, its cost) under its role.
  assert.match(done.out, /R1 \(low\) a nit/)
  const record = fs
    .readdirSync(w.records)
    .filter((n) => /^review-[0-9a-f]+\.json$/.test(n))
    .map((n) => JSON.parse(fs.readFileSync(path.join(w.records, n), 'utf8')))
    .flatMap((r) => r.reviews)
    .find((v) => v.kind === 'general')
  assert.equal(record.agent, opt(argv, '--session-id'))
  assert.equal(record.findings[0].title, 'a nit')
  assert.ok(fs.existsSync(record.transcript), `its transcript, from its own run: ${record.transcript}`)
  assert.equal(record.cost.dollars, 0.25)
  assert.deepEqual(
    [record.cost.usage.input_tokens, record.cost.usage.output_tokens, record.cost.usage.cache_read_input_tokens],
    [100, 20, 1000],
    "its tokens, as its own run gave them",
  )
  assert.equal(nextOf(w).step, 'fix', 'its finding waits for its answer')
})

test('ac105f: a reviewer that fails or ends without valid output is started again once, then reported, never recorded empty', () => {
  const w = world('ac105f-again', { at: 'gated' })
  answering(w.fake, 'general', [{ fail: 'the API is down' }, { output: { findings: [], ...RERATING } }])
  const twice = w.loop('review', 'run')
  assert.equal(twice.status, 0, twice.out + twice.err)
  assert.deepEqual(claudeCalls(w.fake).map((c) => c.kind), ['general', 'general'], 'started again once')
  assert.match(nextIn(twice.out).why, /one closing reviewer/, 'the second run recorded: the closing read is next')

  const v = world('ac105f-fails', { at: 'gated' })
  answering(v.fake, 'general', [{ none: true }, { fail: 'the API is down' }, { output: { findings: [], ...RERATING } }])
  const failed = v.loop('review', 'run')
  assert.equal(failed.status, 1, failed.out + failed.err)
  assert.equal(claudeCalls(v.fake).length, 2, 'started twice, never a third time')
  assert.match(failed.out, /general/)
  assert.match(failed.out, /no structured output|ended without/)
  assert.match(failed.out, /the API is down/)
  assert.doesNotMatch(failed.out + failed.err, /SendMessage|ask it once more/, 'no reviewer is asked once more')
  const reviewed = fs
    .readdirSync(v.records)
    .filter((n) => /^review-[0-9a-f]+\.json$/.test(n))
    .flatMap((n) => JSON.parse(fs.readFileSync(path.join(v.records, n), 'utf8')).reviews.map((r) => r.kind))
  assert.deepEqual(reviewed, ['tests'], 'nothing of the general reviewer recorded, the tests review before it alone')
  const next = nextOf(v)
  assert.equal(next.step, 'review', 'the review is still due')
  assert.match(next.run, /loop\.mjs send$/)
})

test('ac105f: the retro run starts the proposer itself on its brief, its answer held to the proposals schema, and records it', () => {
  const w = world('ac105f-retro')
  const proposal = assessed('a cheaper gate', ['.claude/skills/pinax/loop/gate.mjs'])
  answering(w.fake, 'retro', [{ output: { proposals: [proposal], test_speed: { proposal: 'a cheaper gate' }, ...ANSWERS } }])
  const done = w.loop('retro', 'run')
  assert.equal(done.status, 0, done.out + done.err)
  const [call] = claudeCalls(w.fake)
  assert.match(opt(call.argv, '-p'), /^Read \S*brief\.md and do what it says\.$/)
  assert.equal(opt(call.argv, '--agent'), 'pinax-reader')
  assert.equal(opt(call.argv, '--model'), 'opus', "the retro proposer's model")
  assert.equal(opt(call.argv, '--effort'), 'high')
  assert.deepEqual(toolsOf(call.argv, '--tools'), READ_ONLY)
  readOnlyAllowed(call.argv)
  const schema = JSON.parse(opt(call.argv, '--json-schema'))
  const p = schema.properties.proposals.items
  for (const k of ['files', 'expectations', 'advice']) assert.ok(p.required.includes(k), `a proposal requires ${k}`)
  assert.deepEqual(p.properties.expectations.items.properties.measure.enum, ['dollars', 'minutes'])
  assert.deepEqual(p.properties.advice.properties.route.enum, ['obvious', 'design'])
  for (const answer of ['test_speed', ...Object.keys(ANSWERS)]) assert.ok(schema.required.includes(answer), `the block requires ${answer}`)
  assert.deepEqual(proposalsOf(w).map((x) => x.title), ['a cheaper gate'])
})

test('ac105f: the reviewer runs are counted under their roles in the report, from their own runs', () => {
  const w = world('ac105f-report', { at: 'landed' })
  const t0 = Date.now() + 60000
  w.transcript(buildLines((s) => new Date(t0 + s * 1000).toISOString()))
  const done = w.loop('report', '--status', 'landed')
  assert.equal(done.status, 0, done.err)
  const said = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  for (const role of ['reviewer:tests', 'reviewer:general', 'reviewer:closing']) {
    assert.ok(said.usage.roles[role], `${role} counted: ${Object.keys(said.usage.roles)}`)
    assert.equal(said.usage.roles[role].requests, 1, `${role}'s requests, from its transcript`)
    assert.deepEqual([said.usage.roles[role].tokens.input, said.usage.roles[role].tokens.output, said.usage.roles[role].tokens.cache_read], [100, 20, 1000], `${role}'s tokens`)
  }
})

test('ac105g: one command runs the reviewers a step needs side by side, and the builder relays nothing', () => {
  // A change that touches the docs: the general and docs reviewers are due at once.
  const w = world('ac105g-side', { at: 'gated' })
  w.commit({ 'docs/notes.md': 'A note.\n' }, 'docs(new): a note')
  const next = stepNext(w, 0, 'gate')
  assert.deepEqual(next.kinds, ['general', 'docs'])
  assert.match(next.run, /loop\.mjs send$/, 'one command')
  fs.writeFileSync(path.join(w.fake, 'barrier'), 'general\ndocs\n')
  const done = w.loop('review', 'run')
  assert.equal(done.status, 0, done.out + done.err)
  assert.deepEqual(claudeCalls(w.fake).map((c) => c.kind).sort(), ['docs', 'general'])
  assert.deepEqual(fs.readdirSync(w.fake).filter((n) => n.startsWith('alone-')), [], 'each started while the other ran')
  assert.match(nextIn(done.out).why, /one closing reviewer/, 'both recorded by the one command: the closing read is next')
  // Each at its role's model, as the brief names it: the general reviewer on opus, the docs reviewer on sonnet.
  const cfg = JSON.parse(fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/loop/config.json'), 'utf8'))
  for (const c of claudeCalls(w.fake)) assert.equal(opt(c.argv, '--model'), cfg.models.reviewers[c.kind], `the ${c.kind} reviewer's model`)
  assert.notEqual(cfg.models.reviewers.general, cfg.models.reviewers.docs, 'two roles on two models')
  // What the gate and the skill tell the builder: run the one command, never start or message a reviewer.
  const gated = fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/skills/feat/SKILL.md'), 'utf8')
  assert.doesNotMatch(gated, /SendMessage|subagent_type/, 'the feat skill starts no reviewer by hand')
  assert.match(gated, /review run/)
  // Run in the background when it may outlast the foreground's limit, the turn ending until it finishes: no polling.
  const step = gated.split('\n').filter((l) => /review run/.test(l)).join(' ')
  assert.match(step, /background/, `the skill runs review run in the background: ${step}`)
  assert.match(step, /end(s|ing)? the turn|turn end/, 'the turn ends until it finishes')
  assert.match(gated, /never `sleep`|without polling|no polling/)
})

test('ac105f: a decision record says why the loop, not the builder\'s Agent tool, starts the reviewers', () => {
  const dir = path.join(CHECKOUT, 'docs/design/decisions')
  const texts = fs.readdirSync(dir).filter((n) => /^d-\d{3}-.*\.md$/.test(n)).map((n) => fs.readFileSync(path.join(dir, n), 'utf8'))
  const found = texts.find((t) => /claude -p|non-interactive/i.test(t) && /Agent tool/.test(t) && /pinax-reader/.test(t))
  assert.ok(found, 'a record names the non-interactive run, the Agent tool it replaces and the pinax-reader agent')
  assert.match(found, /schema/i)
})

test('ac105g: the gate names the one command that runs the reviewers then due', () => {
  const w = world('ac105g-gate', { at: 'gated' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 { 1 }\n' }, 'feat(new): the thing, again')
  const gated = w.loop('gate')
  assert.equal(gated.status, 0, gated.err)
  assert.match(gated.out, /review run/)
  assert.doesNotMatch(gated.out, /Agent tool|subagent_type/)
})
