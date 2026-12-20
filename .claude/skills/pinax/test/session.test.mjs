// The build loop's offline tests of how a build session starts (EP16's ST73): `loop.mjs start`, which prints the
// session's command line at the model and the effort the brief sets, and no read guard (D-024). `scripts/dev test .claude/skills/pinax/test/session.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, world, epicJson, declaring } from './harness.mjs'

const HIGH = 'high: it changes the commit gate'
const M = 'M: two behaviours in two crates'
const started = (w, ...args) => {
  const json = w.loop('start', ...args, '--json')
  const text = w.loop('start', ...args)
  return { json, text, said: json.status === 0 ? JSON.parse(json.out) : null }
}

test("start prints the session's command line at the effort the declared risk sets, with /pinax:feat as its first message", () => {
  const w = world('start-risk', { story: declaring('medium: it changes the loop', M) })
  const { json, text, said } = started(w, 'EP1', 'ST01')
  assert.equal(json.status, 0, json.err)
  assert.equal(text.status, 0, text.err)
  assert.deepEqual(said.argv, ['claude', '--model', 'opus', '--effort', 'high', '/pinax:feat EP1 ST01'])
  assert.equal(said.trial, false)
  // The user's brain hook is silent in a build session (D-030).
  assert.deepEqual(said.env, { SKIP_BRAIN_HOOK: '1' })
  assert.equal(text.out, "SKIP_BRAIN_HOOK=1 claude --model opus --effort high '/pinax:feat EP1 ST01'\n", 'the command line alone, quoted for the shell')
  assert.ok(!fs.existsSync(path.join(w.records, 'brief.json')), 'start writes no brief: the session briefs the story itself')
})

test("start puts an XS or S story at the effort trial's effort while the trial runs, and at its risk's once it has counted its builds", () => {
  const w = world('start-trial', { story: declaring(HIGH) })
  const { json, said } = started(w, 'EP1', 'ST01')
  assert.equal(json.status, 0, json.err)
  assert.deepEqual(said.argv, ['claude', '--model', 'opus', '--effort', 'medium', '/pinax:feat EP1 ST01'], 'an S story in the trial, whatever its risk')
  assert.equal(said.trial, true)

  const done = world('start-trial-done', { story: declaring(HIGH), config: (c) => (c.models.builder.trial.builds = 0) })
  const after = started(done, 'EP1', 'ST01')
  assert.equal(after.json.status, 0, after.json.err)
  assert.deepEqual(after.said.argv, ['claude', '--model', 'opus', '--effort', 'high', '/pinax:feat EP1 ST01'], 'the trial has its builds: the risk sets it')
  assert.equal(after.said.trial, false)
  assert.equal(after.text.out, "SKIP_BRAIN_HOOK=1 claude --model opus --effort high '/pinax:feat EP1 ST01'\n")
})

test('start refuses a story that is not ready, as the brief does, and prints no command line', () => {
  const w = world('start-not-ready')
  w.answers({ 'epic.json': epicJson('done'), 'epic.exit': '1' })
  const { json, text } = started(w, 'EP1', 'ST01')
  assert.equal(text.status, 1)
  assert.match(text.out, /not ready:\n  - ST01: status is done, not open/)
  assert.doesNotMatch(text.out + json.out, /claude --model/)
})

// The frontmatter of a skill or an agent.
const frontmatter = (rel) => {
  const text = fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const m = text.match(/^---\n([\s\S]*?)\n---\n/)
  assert.ok(m, `${rel} has frontmatter`)
  return m[1]
}

test('no session of the loop carries a read guard, and nothing stands in its place: Claude Code\'s own limits do (D-024)', () => {
  assert.ok(!fs.existsSync(path.join(CHECKOUT, '.claude/skills/pinax/loop/guard.mjs')), 'the guard is gone')
  for (const rel of ['.claude/skills/pinax/skills/feat/SKILL.md', '.claude/skills/pinax/skills/review/SKILL.md', '.claude/agents/pinax-reader.md']) {
    assert.doesNotMatch(frontmatter(rel), /^hooks:/m, `${rel} declares no hook`)
    assert.doesNotMatch(fs.readFileSync(path.join(CHECKOUT, rel), 'utf8'), /read guard|guard\.mjs/, `${rel} names no guard`)
  }
  for (const rel of ['.claude/settings.json', '.mcp.json']) {
    const file = path.join(CHECKOUT, rel)
    if (fs.existsSync(file)) assert.doesNotMatch(fs.readFileSync(file, 'utf8'), /guard\.mjs|PreToolUse/, `${rel} adds no hook in its place`)
  }
  for (const rel of ['.claude/skills/pinax/README.md', 'AGENTS.md']) {
    assert.doesNotMatch(fs.readFileSync(path.join(CHECKOUT, rel), 'utf8'), /read guard|guard\.mjs/, `${rel} names no read guard`)
  }
})

test('AGENTS.md and the README say how a build session starts and why; the retro skill gives the proposer the brief alone', () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8').replace(/\s+/g, ' ')
  for (const rel of ['AGENTS.md', '.claude/skills/pinax/README.md']) {
    const text = read(rel)
    assert.match(text, /loop\.mjs start <epic> <story>/, `${rel} names the start command`)
    assert.match(text, /nothing inside a session (?:can )?changes? its effort/i, `${rel} says why`)
  }
  const retro = read('.claude/skills/pinax/skills/retro/SKILL.md')
  assert.match(retro, /never a prompt of your own/i, 'the proposer gets the brief retro brief writes')
})

test('a story a declared model trial names starts on its model, its reviewers on theirs, and the brief records the trial (D-030)', () => {
  const trials = [
    { name: 'fable-builder', role: 'builder', model: 'fable', effort: 'xhigh', stories: ['ST01'] },
    { name: 'fable-general', role: 'reviewer:general', model: 'fable', stories: ['ST01'] },
  ]
  const w = world('start-model-trial', { story: declaring('medium: it changes the loop', M), config: (c) => (c.models.trials = trials) })
  const { json, said } = started(w, 'EP1', 'ST01')
  assert.equal(json.status, 0, json.err)
  assert.deepEqual(said.argv, ['claude', '--model', 'fable', '--effort', 'xhigh', '/pinax:feat EP1 ST01'])
  const brief = w.loop('brief', 'EP1', 'ST01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const record = JSON.parse(brief.out)
  assert.equal(record.models.builder.model_trial, 'fable-builder')
  assert.deepEqual(record.models.trials, ['fable-builder', 'fable-general'])
  assert.equal(record.models.reviewers.find((r) => r.kind === 'general').model, 'fable')
  assert.equal(record.models.reviewers.find((r) => r.kind === 'docs').model, JSON.parse(fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/loop/config.json'), 'utf8')).models.reviewers.docs)
  // A story no trial names starts as the config sets it.
  const other = world('start-no-trial', { story: declaring('medium: it changes the loop', M), config: (c) => (c.models.trials = trials.map((t) => ({ ...t, stories: ['ST99'] }))) })
  assert.deepEqual(started(other, 'EP1', 'ST01').said.argv, ['claude', '--model', 'opus', '--effort', 'high', '/pinax:feat EP1 ST01'])
})
