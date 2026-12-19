// The build loop's offline tests of how a build session starts and reads (EP16's ST73): `loop.mjs start`, which prints
// the session's command line at the model and the effort the brief sets, and the read guard the loop's sessions alone
// carry. `scripts/dev test .claude/skills/pinax/test/session.test.mjs`, and every file of the folder in
// scripts/check.d/loop. The world each test builds is harness.mjs's.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { CHECKOUT, world, epicJson, declaring } from './harness.mjs'

const HIGH = '**Risk**: high: it changes the commit gate'
const M = '**Size**: M: two behaviours in two crates'
const started = (w, ...args) => {
  const json = w.loop('start', ...args, '--json')
  const text = w.loop('start', ...args)
  return { json, text, said: json.status === 0 ? JSON.parse(json.out) : null }
}

test("start prints the session's command line at the effort the declared risk sets, with /pinax:feat as its first message", () => {
  const w = world('start-risk', { epic: declaring('**Risk**: medium: it changes the loop', M) })
  w.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, size: 'M' } } })
  const { json, text, said } = started(w, 'EP1', 'ST01')
  assert.equal(json.status, 0, json.err)
  assert.equal(text.status, 0, text.err)
  assert.deepEqual(said.argv, ['claude', '--model', 'opus', '--effort', 'high', '/pinax:feat EP1 ST01'])
  assert.equal(said.trial, false)
  assert.equal(text.out, "claude --model opus --effort high '/pinax:feat EP1 ST01'\n", 'the command line alone, quoted for the shell')
  assert.ok(!fs.existsSync(path.join(w.records, 'brief.json')), 'start writes no brief: the session briefs the story itself')
})

test("start puts an XS or S story at the effort trial's effort while the trial runs, and at its risk's once it has counted its builds", () => {
  const w = world('start-trial', { epic: declaring(HIGH) })
  const { json, said } = started(w, 'EP1', 'ST01')
  assert.equal(json.status, 0, json.err)
  assert.deepEqual(said.argv, ['claude', '--model', 'opus', '--effort', 'medium', '/pinax:feat EP1 ST01'], 'an S story in the trial, whatever its risk')
  assert.equal(said.trial, true)

  const done = world('start-trial-done', { epic: declaring(HIGH), config: (c) => (c.models.builder.trial.builds = 0) })
  const after = started(done, 'EP1', 'ST01')
  assert.equal(after.json.status, 0, after.json.err)
  assert.deepEqual(after.said.argv, ['claude', '--model', 'opus', '--effort', 'high', '/pinax:feat EP1 ST01'], 'the trial has its builds: the risk sets it')
  assert.equal(after.said.trial, false)
  assert.equal(after.text.out, "claude --model opus --effort high '/pinax:feat EP1 ST01'\n")
})

test('start refuses a story that is not ready, as the brief does, and prints no command line', () => {
  const w = world('start-not-ready')
  w.answers({ 'epic.json': epicJson('done'), 'epic.exit': '1' })
  const { json, text } = started(w, 'EP1', 'ST01')
  assert.equal(text.status, 1)
  assert.match(text.out, /not ready:\n  - ST01: status is done, not open/)
  assert.doesNotMatch(text.out + json.out, /claude --model/)
})

// The guard as Claude Code runs a PreToolUse hook: the call's JSON on its standard input, refused with exit 2 and its
// reason on standard error.
const guard = (w, tool, input, { command } = {}) => {
  const stdin = JSON.stringify({ session_id: 'session-1', cwd: w.work, hook_event_name: 'PreToolUse', tool_name: tool, tool_input: input })
  const argv = command ? ['bash', '-c', command] : [process.execPath, path.join(w.work, '.claude/skills/pinax/loop/guard.mjs')]
  const done = spawnSync(argv[0], argv.slice(1), { cwd: w.work, input: stdin, encoding: 'utf8', env: { ...process.env, CLAUDE_PROJECT_DIR: w.work } })
  return { status: done.status, err: done.stderr }
}
const BIG = `${'let x = 1; // a line of a long file, as the loop\'s own scripts are\n'.repeat(600)}`
const planted = (name) => {
  const w = world(name)
  w.write('crates/big.rs', BIG)
  w.write('crates/small.rs', 'pub fn small() {}\n')
  w.write('tmp/loop/ST01/facts.md', BIG)
  w.write('tmp/loop/ST01/review-brief-general-0123456789ab.md', BIG)
  w.write('tmp/loop/loop/0123456789abcdef0123456789abcdef01234567/tally.mjs', BIG)
  return w
}

test('the read guard refuses a whole Read of a file past 32 KB with its remedy, and lets a ranged read through', () => {
  const w = planted('guard-read')
  assert.ok(BIG.length > 32768)
  const whole = guard(w, 'Read', { file_path: path.join(w.work, 'crates/big.rs') })
  assert.equal(whole.status, 2, 'refused')
  assert.match(whole.err, /crates\/big\.rs/)
  assert.match(whole.err, /search it/)
  assert.match(whole.err, /offset and limit/)
  assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'crates/big.rs'), offset: 100, limit: 50 }).status, 0, 'a ranged read, as Edit needs before it')
  assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'crates/big.rs'), limit: 80 }).status, 0, 'a read of its first lines')
  assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'crates/small.rs') }).status, 0, 'a small file whole')
  assert.equal(guard(w, 'Read', { file_path: 'crates/big.rs' }).status, 2, "a relative path, from the session's directory")
  assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'crates/missing.rs') }).status, 0, 'a file not there is the tool\'s to say')
  assert.equal(guard(w, 'Edit', { file_path: path.join(w.work, 'crates/big.rs'), old_string: 'a', new_string: 'b' }).status, 0, 'no other tool')
})

test("the read guard lets through the loop's own records a step reads whole, but not the loop's copy of its scripts", () => {
  const w = planted('guard-records')
  assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'tmp/loop/ST01/facts.md') }).status, 0, 'the facts file')
  assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'tmp/loop/ST01/review-brief-general-0123456789ab.md') }).status, 0, "a reviewer's brief")
  assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'tmp/loop/loop/0123456789abcdef0123456789abcdef01234567/tally.mjs') }).status, 2, "the loop's scripts")
})

test('the read guard refuses a shell command that prints a file past 32 KB whole, and lets a search or a range through', () => {
  const w = planted('guard-shell')
  const bash = (command) => guard(w, 'Bash', { command }).status
  for (const whole of ['cat crates/big.rs', 'rtk read crates/big.rs', `cat ${path.join(w.work, 'crates/big.rs')}`, 'git status && cat crates/big.rs', 'cd crates && cat big.rs', 'cat "crates/big.rs"']) {
    assert.equal(bash(whole), 2, `refused: ${whole}`)
  }
  const said = guard(w, 'Bash', { command: 'cat crates/big.rs' }).err
  assert.match(said, /search it/)
  assert.match(said, /sed -n/)
  w.sh(['git', 'add', 'crates/big.rs', 'crates/small.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'chore: a big file', '-m', 'Why.'])
  for (const whole of ['git show HEAD:crates/big.rs', 'rtk read crates/big.rs --level none', 'rtk read -n crates/big.rs', 'cat -n crates/big.rs']) {
    assert.equal(bash(whole), 2, `refused: ${whole}`)
  }
  assert.match(guard(w, 'Bash', { command: 'git show HEAD:crates/big.rs' }).err, /HEAD:crates\/big\.rs/)
  for (const fine of [
    'git show HEAD:crates/small.rs',
    'git show HEAD:crates/big.rs | grep -n let',
    'git show --stat HEAD',
    'rtk read crates/big.rs --head-lines 80',
    'rtk read -m 40 crates/big.rs',
    'cat crates/small.rs',
    'cat crates/big.rs | grep -n let',
    "sed -n '1,80p' crates/big.rs",
    'grep -n let crates/big.rs',
    'head -50 crates/big.rs',
    'wc -c crates/big.rs',
    'cat crates/big.rs > tmp/copy.rs',
    'cat tmp/loop/ST01/facts.md',
    'scripts/dev test tests/tests/a.rs',
  ]) {
    assert.equal(bash(fine), 0, `let through: ${fine}`)
  }
})

// The frontmatter of a skill or an agent, and the PreToolUse hook commands it declares.
const frontmatter = (rel) => {
  const text = fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const m = text.match(/^---\n([\s\S]*?)\n---\n/)
  assert.ok(m, `${rel} has frontmatter`)
  return m[1]
}
const guardCommands = (front) => [...front.matchAll(/^\s*command:\s*(.+)$/gm)].map((m) => m[1].trim().replace(/^(['"])(.*)\1$/, '$2')).filter((c) => c.includes('guard.mjs'))

test("the loop's sessions alone carry the guard: the feat and review skills and the reviewers' agent declare it, and no project setting does", () => {
  for (const rel of ['.claude/skills/pinax/skills/feat/SKILL.md', '.claude/skills/pinax/skills/review/SKILL.md', '.claude/agents/pinax-reader.md']) {
    const front = frontmatter(rel)
    assert.match(front, /^hooks:\n\s+PreToolUse:\n/m, `${rel} declares a PreToolUse hook`)
    assert.match(front, /matcher:\s*['"]?Read\|Bash['"]?/, `${rel}'s hook matches Read and Bash`)
    const commands = guardCommands(front)
    assert.equal(commands.length, 1, `${rel} runs the guard once: ${front}`)
    // The declared command, run as Claude Code runs it, refuses a whole read and lets a range through.
    const w = planted(`guard-declared-${path.basename(path.dirname(rel))}`)
    assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'crates/big.rs') }, { command: commands[0] }).status, 2, `${rel}'s command refuses`)
    assert.equal(guard(w, 'Read', { file_path: path.join(w.work, 'crates/big.rs'), offset: 1, limit: 10 }, { command: commands[0] }).status, 0)
  }
  for (const rel of ['.claude/settings.json', '.mcp.json']) {
    const file = path.join(CHECKOUT, rel)
    if (fs.existsSync(file)) assert.doesNotMatch(fs.readFileSync(file, 'utf8'), /guard\.mjs/, `${rel} binds every session, David's too`)
  }
})

test('AGENTS.md and the README say how a build session starts and why; the feat skill and the reader agent ask for reads together; the retro skill gives the proposer the brief alone', () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8').replace(/\s+/g, ' ')
  for (const rel of ['AGENTS.md', '.claude/skills/pinax/README.md']) {
    const text = read(rel)
    assert.match(text, /loop\.mjs start <epic> <story>/, `${rel} names the start command`)
    assert.match(text, /nothing inside a session (?:can )?changes? its effort/i, `${rel} says why`)
  }
  for (const rel of ['.claude/skills/pinax/skills/feat/SKILL.md', '.claude/agents/pinax-reader.md']) {
    const text = read(rel)
    assert.match(text, /reads you already know you need/i, `${rel} asks for the reads together`)
    assert.match(text, /several tool calls in one message/i, rel)
    assert.match(text, /re-reads the whole context/i, `${rel} says why`)
  }
  const retro = read('.claude/skills/pinax/skills/retro/SKILL.md')
  assert.match(retro, /never a prompt of your own/i, 'the proposer gets the brief retro brief writes')
})
