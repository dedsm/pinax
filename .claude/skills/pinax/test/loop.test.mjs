// The build loop's offline tests (node --test; `scripts/dev test .claude/skills/pinax/test`, and scripts/check.d/loop
// in every check). Each builds a throwaway clone under the checkout's tmp/loop-test/, with a bare remote as its origin,
// the loop committed as origin/main has it (so every step runs as it would here), a story in Pinax's shape, a stand-in
// for scripts/dev and for gh whose answers are files in the test's own folder, and Claude Code's records in a folder of
// its own (CLAUDE_CONFIG_DIR). Nothing reaches the network, a real store, a real GnuPG agent or the user's git config.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { fileURLToPath } from 'node:url'

const HERE = path.dirname(fileURLToPath(import.meta.url))
const CHECKOUT = path.resolve(HERE, '../../../..')
const LOOP = path.join(CHECKOUT, '.claude/skills/pinax/loop')
const BASE = path.join(CHECKOUT, 'tmp', 'loop-test')

const FAKE_DEV = `#!/usr/bin/env bash
# A stand-in for scripts/dev: each command answers what the files in $FAKE_DIR say, and is logged in $FAKE_DIR/calls.
set -u
code() { cat "$FAKE_DIR/$1.exit" 2>/dev/null || echo 0; }
echo "$*" >> "$FAKE_DIR/calls"
case $1 in
  story) cat "$FAKE_DIR/story.json"; exit "$(code story)" ;;
  test)
    shift
    if [[ \${1-} == --junit ]]; then
      if [[ -f $FAKE_DIR/junit.xml ]]; then mkdir -p "$(dirname "$2")"; cp "$FAKE_DIR/junit.xml" "$2"; fi
      shift 2
    fi
    exit "$(code test)" ;;
  check) exit "$(code check)" ;;
  cargo) exit 0 ;;
  *) exit 2 ;;
esac
`
const FAKE_GH = `#!/usr/bin/env bash
# A stand-in for gh, each call logged in $FAKE_DIR/gh-calls: run list answers $FAKE_DIR/runs.json; run view <id> answers
# $FAKE_DIR/jobs-<id>.json (no jobs when there is none); run rerun and run watch end at once.
echo "$*" >> "$FAKE_DIR/gh-calls"
case "$1 $2" in
  "run list") cat "$FAKE_DIR/runs.json" ;;
  "run view") if [[ -f $FAKE_DIR/jobs-$3.json ]]; then cat "$FAKE_DIR/jobs-$3.json"; else echo '{"jobs":[]}'; fi ;;
  "run rerun") exit 0 ;;
  "run watch") exit 0 ;;
  *) exit 2 ;;
esac
`
const STORY = `# S1: A story

### E01: A thing

What the thing does.

- **Size**: S
- **Status**: open
- **Depends on**: none
- **Open decisions**: none
- **Done when**: \`scripts/dev test tests/tests/a.rs && scripts/dev check\`
- **Files**:
    - \`crates/pinax-new/src/lib.rs\`
    - \`crates/pinax-kernel/src/lib.rs\`
    - \`tests/tests/a.rs\`
`
const storyJson = (status = 'open') => ({
  path: 'docs/design/stories/s01-a.md',
  story: 'S1',
  title: 'A story',
  epic:
    status === 'open'
      ? {
          id: 'E01',
          title: 'A thing',
          size: 'S',
          status,
          depends_on: [],
          open_decisions: 'none',
          done_when: '`scripts/dev test tests/tests/a.rs && scripts/dev check`',
          files: ['crates/pinax-new/src/lib.rs', 'crates/pinax-kernel/src/lib.rs', 'tests/tests/a.rs'],
        }
      : undefined,
  criteria: [
    { label: 'AC1', tag: 'test', text: '(E01) the thing works' },
    { label: 'AC2', tag: 'test', text: '(E02, E03) another thing' },
  ],
  ...(status === 'open' ? {} : { not_ready: [`E01: status is ${status}, not open`] }),
})

const junit = (cases) =>
  `<?xml version="1.0" encoding="UTF-8"?>\n<testsuites name="nextest-run">\n<testsuite name="pinax-spec::a">\n${cases
    .map(([name, failure]) =>
      failure
        ? `<testcase name="${name}" classname="pinax-spec::a"><failure message="thread panicked" type="test failure with exit code 101">thread '${name}' (1) panicked at tests/tests/a.rs:3:5:\n${failure}</failure></testcase>`
        : `<testcase name="${name}" classname="pinax-spec::a"/>`,
    )
    .join('\n')}\n</testsuite>\n</testsuites>\n`

// A world: the clone, its remote, the fakes' folder and Claude Code's records, each test's own.
// A config tweak, given, edits the loop's config.json before it is committed as origin/main has it; a declaration,
// given, is the loop's table of the architecture declaration (declaration.json, which archcheck derives), committed
// with it in place of the checkout's.
const world = (name, { config: tweak, declaration } = {}) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  const remote = path.join(dir, 'remote.git')
  const work = path.join(dir, 'work')
  const fake = path.join(dir, 'fake')
  const claude = path.join(dir, 'claude')
  fs.mkdirSync(path.join(fake, 'bin'), { recursive: true })
  fs.writeFileSync(path.join(fake, 'bin', 'gh'), FAKE_GH, { mode: 0o755 })
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(LOOP_|PINAX_|GIT_|CLAUDE_)/.test(k)) delete env[k]
  Object.assign(env, {
    FAKE_DIR: fake,
    PATH: `${path.join(fake, 'bin')}:${process.env.PATH}`,
    CLAUDE_CONFIG_DIR: claude,
    CLAUDE_CODE_SESSION_ID: 'session-1',
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_AUTHOR_NAME: 'Test',
    GIT_AUTHOR_EMAIL: 'test@example.invalid',
    GIT_COMMITTER_NAME: 'Test',
    GIT_COMMITTER_EMAIL: 'test@example.invalid',
  })
  const sh = (argv, cwd = work) => {
    const done = spawnSync(argv[0], argv.slice(1), { cwd, env, encoding: 'utf8' })
    if (done.status !== 0) throw new Error(`${argv.join(' ')} failed: ${done.stderr}`)
    return done.stdout.trim()
  }
  sh(['git', 'init', '-q', '--bare', '-b', 'main', remote], dir)
  sh(['git', 'clone', '-q', remote, work], dir)
  const write = (rel, text, mode) => {
    fs.mkdirSync(path.dirname(path.join(work, rel)), { recursive: true })
    fs.writeFileSync(path.join(work, rel), text, mode ? { mode } : undefined)
  }
  fs.cpSync(LOOP, path.join(work, '.claude/skills/pinax/loop'), { recursive: true })
  if (tweak) {
    const file = path.join(work, '.claude/skills/pinax/loop/config.json')
    const cfg = JSON.parse(fs.readFileSync(file, 'utf8'))
    tweak(cfg)
    fs.writeFileSync(file, JSON.stringify(cfg, null, 2))
  }
  if (declaration) fs.writeFileSync(path.join(work, '.claude/skills/pinax/loop/declaration.json'), JSON.stringify(declaration, null, 2))
  write('scripts/dev', FAKE_DEV, 0o755)
  write('docs/design/stories/s01-a.md', STORY)
  write('crates/pinax-kernel/src/lib.rs', 'pub fn kernel() {}\n')
  write('crates/pinax-cli/src/main.rs', 'fn main() { pinax_kernel::kernel() }\n')
  write('tests/src/lib.rs', '//! harness\n')
  write('Cargo.toml', '[workspace]\n')
  write('.gitignore', 'tmp/\n')
  sh(['git', 'add', '.'])
  sh(['git', 'commit', '-q', '-m', 'chore: the start'])
  sh(['git', 'push', '-q', 'origin', 'main'])
  const answers = (files) => {
    for (const [file, text] of Object.entries(files)) fs.writeFileSync(path.join(fake, file), typeof text === 'string' ? text : JSON.stringify(text))
  }
  answers({ 'story.json': storyJson(), 'runs.json': [{ databaseId: 7, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/7' }] })
  const loop = (...args) => {
    const done = spawnSync(process.execPath, [path.join(work, '.claude/skills/pinax/loop/loop.mjs'), ...args], { cwd: work, env, encoding: 'utf8' })
    return { status: done.status, out: done.stdout, err: done.stderr }
  }
  const commit = (files, subject) => {
    for (const [rel, text] of Object.entries(files)) write(rel, text)
    sh(['git', 'add', ...Object.keys(files)])
    sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.', '-m', 'Epic: E01'])
    return sh(['git', 'rev-parse', 'HEAD'])
  }
  // A reviewer, as Claude Code records one: told only to read its brief, ending with its findings.
  const reviewer = (id, briefFile, findings) => {
    const folder = path.join(claude, 'projects', work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
    fs.mkdirSync(folder, { recursive: true })
    const at = new Date().toISOString()
    const lines = [
      { type: 'user', timestamp: at, message: { role: 'user', content: `Read ${briefFile} and do what it says.` } },
      {
        type: 'assistant',
        timestamp: at,
        message: { id: `m-${id}`, model: 'claude-opus-5-5', content: [{ type: 'text', text: `Checked.\n\`\`\`json\n${JSON.stringify({ findings })}\n\`\`\`` }], usage: { input_tokens: 100, output_tokens: 20 } },
      },
    ]
    fs.writeFileSync(path.join(folder, `agent-${id}.jsonl`), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
    fs.writeFileSync(path.join(folder, `agent-${id}.meta.json`), JSON.stringify({ agentType: 'pinax-reader' }))
  }
  // The session's own transcript, as Claude Code records it, and a run's report in the records, as `report` wrote one.
  const transcript = (lines) => {
    const folder = path.join(claude, 'projects', work.replace(/[^A-Za-z0-9]/g, '-'))
    fs.mkdirSync(folder, { recursive: true })
    fs.writeFileSync(path.join(folder, 'session-1.jsonl'), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
  }
  const report = (epic, data) => {
    fs.mkdirSync(path.join(work, 'tmp', 'loop', epic), { recursive: true })
    fs.writeFileSync(path.join(work, 'tmp', 'loop', epic, 'report.json'), JSON.stringify(data))
  }
  const records = path.join(work, 'tmp', 'loop', 'E01')
  // Another change lands on the remote's main, from a clone of its own: the base moves under the build.
  const land = (files, subject) => {
    const other = path.join(dir, `other-${Date.now()}`)
    sh(['git', 'clone', '-q', remote, other], dir)
    for (const [rel, text] of Object.entries(files)) {
      fs.mkdirSync(path.dirname(path.join(other, rel)), { recursive: true })
      fs.writeFileSync(path.join(other, rel), text)
    }
    sh(['git', 'add', ...Object.keys(files)], other)
    sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.'], other)
    sh(['git', 'push', '-q', 'origin', 'main'], other)
  }
  return { work, remote, fake, sh, loop, commit, answers, reviewer, records, write, transcript, report, land }
}

// A transcript's lines: a request of the builder's (its usage, its content blocks) and a tool's result.
const request = (id, at, usage, content = [{ type: 'text', text: 'ok' }]) => ({
  type: 'assistant',
  timestamp: at,
  message: { id, role: 'assistant', model: 'claude-opus-5-5', content, usage },
})
const toolResult = (id, at, text) => ({ type: 'user', timestamp: at, message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: id, content: text }] } })
// A request's usage, its cache writes all at the 1-hour rate, as the builder's are.
const usage = (cacheRead, output, cacheWrite) => ({
  input_tokens: 10,
  output_tokens: output,
  cache_read_input_tokens: cacheRead,
  cache_creation_input_tokens: cacheWrite,
  cache_creation: { ephemeral_1h_input_tokens: cacheWrite, ephemeral_5m_input_tokens: 0 },
})
// A build's three requests: one that only reads a file (2,000 characters back), one that runs the tests, one that ends
// the turn after a wait of 400 s; 1,600 tokens of cache writes, all at the 1-hour rate.
const buildLines = (at) => [
  request('m1', at(0), usage(200000, 400, 1000), [{ type: 'tool_use', id: 't1', name: 'Read', input: { file_path: 'crates/x.rs' } }]),
  toolResult('t1', at(1), 'x'.repeat(2000)),
  request('m2', at(60), usage(300000, 100, 500), [{ type: 'tool_use', id: 't2', name: 'Bash', input: { command: 'scripts/dev test tests/tests/a.rs' } }]),
  toolResult('t2', at(61), 'ok'),
  request('m3', at(460), usage(310000, 50, 100)),
]
// A run's report as `report` writes it: its builder's usage and its one agent, the session.
const reportOf = (epic, { status = 'landed', size = 'S', dollars = 10, start, end, at }) => ({
  epic,
  status,
  head: null,
  at,
  session: 'session-1',
  size: { declared: size, code: 10, tests: 10 },
  review: { findings: 0 },
  usage: {
    dollars,
    minutes: 8,
    agents: [{ id: 'session-1', label: 'session', role: 'builder', model: 'claude-opus-5-5', start, end }],
    roles: {
      builder: {
        model: 'claude-opus-5-5',
        effort: 'high',
        tokens: { input: 30, output: 550, cache_read: 810000, cache_write: 1600 },
        dollars,
        requests: 3,
        tools: { Read: 1, Bash: 1 },
        failures: 0,
      },
    },
  },
})

const RED = junit([['works', 'assertion `left == right` failed']])

test('an epic goes from its brief to main: tests, red, code, gate, review, ready, push, CI', () => {
  const w = world('whole')
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.criteria.map((c) => c.label), ['AC1'], 'the criteria are those whose text names the epic')
  assert.deepEqual(said.done_commands, ['scripts/dev test tests/tests/a.rs', 'scripts/dev check'], 'a code span joined by && gives each command')
  assert.ok(said.domains.some((d) => d.name === 'the pinax-new crate' && d.files === 0), 'a crate the epic creates is a domain already')
  assert.ok(said.domains.some((d) => d.name === 'the pinax-kernel crate' && d.dependents.includes('the pinax-cli crate')), 'a crate is depended on by the crates naming it')
  assert.equal(said.gaps.length, 0, `no gaps: ${said.gaps}`)
  assert.equal(said.next.step, 'tests')

  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
  assert.match(red.out, /red at [0-9a-f]{12}: red: 1 failed on an assertion/)

  w.answers({ 'test.exit': '0' })
  assert.match(w.loop('next').out, /build/)
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  const calls = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8')
  assert.match(calls, /^check$/m, 'the full check ran')
  assert.match(calls, /^test tests\/tests\/a\.rs$/m, "the done check's own command ran")
  assert.equal(calls.match(/^check$/gm).length, 1, 'the full check ran once, the done check reusing it')

  const next = w.loop('next', '--json')
  assert.equal(JSON.parse(next.out).step, 'review')
  const made = w.loop('review', 'brief', 'general', '--json')
  assert.equal(made.status, 0, made.err)
  const briefFile = path.join(w.work, JSON.parse(made.out).brief || '')
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  assert.ok(file, `a brief written: ${briefFile}`)
  w.reviewer('a1', path.join(w.records, file), [{ severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'because' }])
  const recorded = w.loop('review', 'record', 'general', 'a1')
  assert.equal(recorded.status, 0, recorded.err)
  assert.match(recorded.out, /R1 \(low\) a nit/)
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'fix', 'a low finding waits for its answer too')
  assert.equal(w.loop('review', 'answer', 'R1', '--reject', 'it reads well as it is').status, 0)

  assert.equal(w.loop('push').status, 1, 'no push before the ready record')
  assert.notEqual(w.sh(['git', 'rev-parse', 'origin/main']), w.sh(['git', 'rev-parse', 'HEAD']))
  const ready = w.loop('ready')
  assert.equal(ready.status, 0, ready.out + ready.err)
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.err)
  const tip = w.sh(['git', 'rev-parse', 'HEAD'])
  assert.equal(w.sh(['git', 'rev-parse', 'main'], w.remote), tip, 'the remote main is HEAD')
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'ci')
  w.answers({ 'runs.json': [{ databaseId: 7, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/7' }] })
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  const after = JSON.parse(w.loop('next', '--json').out)
  assert.equal(after.step, 'report', after.why)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /feat E01 landed/)
  assert.equal(JSON.parse(w.loop('next', '--epic', 'E01', '--json').out).step, 'done')
})

test('tests that do not build are not red, a verdict and never the loop fault', () => {
  const w = world('no-build')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { pinax_new::new() }\n' }, 'test(new): the thing works')
  w.answers({ 'test.exit': '101' })
  const red = w.loop('red')
  assert.equal(red.status, 1, red.out + red.err)
  assert.match(red.out, /not red: 1 errored: the build/)
})

test('a harness that cannot find its binary is not red', () => {
  const w = world('harness')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() {}\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': junit([['works', "expected tools/archcheck's binary at /x"]]), 'test.exit': '100' })
  const red = w.loop('red')
  assert.equal(red.status, 1)
  assert.match(red.out, /not red: 1 failed in its setup/)
  assert.match(red.out, /failed in its setup \(the binary\): \S*works/)
})

// node --test's JUnit report: a test case, no suite around it, its failure's cause written out.
const nodeJunit = (name, cause) =>
  `<?xml version="1.0" encoding="utf-8"?>\n<testsuites>\n<testcase name="${name}" classname="test" file="/x/.claude/skills/pinax/test/x.test.mjs" failure="m"><failure type="testCodeFailure" message="m">[Error [ERR_TEST_FAILURE]: m] {\n  code: 'ERR_TEST_FAILURE',\n  failureType: 'testCodeFailure',\n  cause: ${cause}: m\n}</failure></testcase>\n</testsuites>\n`

test("the loop's own node tests are red on a failed assertion", () => {
  const w = world('node-red')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ '.claude/skills/pinax/test/x.test.mjs': "import test from 'node:test'\n" }, 'test(build): the loop does the thing')
  w.answers({ 'junit.xml': nodeJunit('does the thing', 'AssertionError [ERR_ASSERTION]'), 'test.exit': '1' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
  assert.match(fs.readFileSync(path.join(w.fake, 'calls'), 'utf8'), /\.claude\/skills\/pinax\/test\/x\.test\.mjs/)
})

test("a loop test that throws a plain error is not red", () => {
  const w = world('node-error')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ '.claude/skills/pinax/test/x.test.mjs': "import test from 'node:test'\n" }, 'test(build): the loop does the thing')
  w.answers({ 'junit.xml': nodeJunit('does the thing', 'Error'), 'test.exit': '1' })
  const red = w.loop('red')
  assert.equal(red.status, 1)
  assert.match(red.out, /none failed on an assertion/)
})

test('a tests commit holding code is refused', () => {
  const w = world('strays')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() {}\n', 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'test(new): the thing')
  const red = w.loop('red')
  assert.equal(red.status, 2)
  assert.match(red.err, /holds paths that are not tests: crates\/pinax-new\/src\/lib\.rs/)
})

test('a red CI run stops the next epic', () => {
  const w = world('ci-red')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  w.reviewer('a1', path.join(w.records, file), [])
  assert.equal(w.loop('review', 'record', 'general', 'a1').status, 0)
  assert.equal(w.loop('ready').status, 0)
  assert.equal(w.loop('push').status, 0)
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/8' }] })
  const ci = w.loop('ci')
  assert.equal(ci.status, 1)
  const next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'stop')
  assert.match(next.why, /CI failed .*CI failure \(https:\/\/ci\/8\)/)
})

test('a gate on a failing check fails and names it', () => {
  const w = world('gate-red')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0', 'check.exit': '1' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'feat(new): the thing')
  const gate = w.loop('gate')
  assert.equal(gate.status, 1)
  assert.match(gate.out, /the full check failed \(exit 1\)/)
  assert.match(gate.out, /E01 is not marked done in its story/)
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'build')
})

test('an epic already done is not briefed', () => {
  const w = world('done')
  w.answers({ 'story.json': storyJson('done'), 'story.exit': '1' })
  const brief = w.loop('brief', 'S1', 'E01')
  assert.equal(brief.status, 1)
  assert.match(brief.out, /not ready:\n  - E01: status is done, not open/)
})

test('the steps run as origin/main has the loop, never as the branch edits it', () => {
  const w = world('main-copy')
  w.write('.claude/skills/pinax/loop/brief.mjs', 'throw new Error("the branch copy ran")\n')
  const brief = w.loop('brief', 'S1', 'E01')
  assert.equal(brief.status, 0, brief.err)
})

test('every file of this checkout is in a domain of the loop map', () => {
  const done = spawnSync(process.execPath, [path.join(LOOP, 'loop.mjs'), 'domains'], { cwd: CHECKOUT, encoding: 'utf8' })
  assert.equal(done.status, 0, done.stdout + done.stderr)
})

test('the tally prices a move by the requests it would remove, not by its share of the calls', () => {
  const w = world('tally-moves')
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  w.report('E01', reportOf('E01', { start: at(0), end: at(460), at: at(470) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const move = JSON.parse(tally.out).moves.find((m) => m.role === 'builder')
  assert.ok(move, `a move for the builder: ${tally.err}`)
  // The one request that only read: its 200,000 cache-read tokens at $0.5/M and 400 output tokens at $25/M, less the
  // 1-hour cache write of the 500 tokens of facts it read ($10/M): $0.1 + $0.01 - $0.005. Its share of the calls
  // (1 of 2) times the builder's $10 would say $5.
  assert.equal(move.dollars, 0.105, move.arithmetic)
  assert.match(move.arithmetic, /\b1 of 3 requests\b/)
  assert.doesNotMatch(move.arithmetic, /\$5\.00/)
})

test("the tally records each build's longest wait and its cache writes at the 5-minute rate", () => {
  const w = world('tally-cache')
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  w.report('E01', reportOf('E01', { start: at(0), end: at(460), at: at(470) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const builds = JSON.parse(tally.out).cache?.builds || []
  const build = builds.find((b) => b.epic === 'E01')
  assert.ok(build, `the build's cache measure: ${JSON.stringify(builds)}`)
  assert.equal(build.longest_wait_seconds, 400)
  // 1,600 tokens written at the 1-hour rate ($10/M), against the 5-minute rate ($6.25/M).
  assert.deepEqual(build.cache_writes, { tokens: 1600, dollars: 0.016, at_5m: 0.01 })
  assert.match(tally.err, /cache lifetime over the last 1 build: 1 waited over 300 s \(longest 400 s\); builder cache writes \$0\.02, \$0\.01 at the 5-minute rate/)
})

test("a build's report records the builder's longest wait and its cache writes at the 5-minute rate", () => {
  const w = world('report-cache')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript(buildLines(at))
  const report = w.loop('report', '--status', 'stopped')
  assert.equal(report.status, 0, report.err)
  const builder = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).usage.roles.builder
  assert.equal(builder.longest_wait_seconds, 400)
  assert.deepEqual(builder.cache_writes, { tokens: 1600, dollars: 0.016, at_5m: 0.01 })
})

test('a change to the specs alone is reported as specs, counting its own work since it began', () => {
  const w = world('spec-report')
  w.write('docs/design/stories/s01-a.md', `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  // Work from before the change began (a retro, an earlier task) is not the change's.
  w.transcript([request('before', '2020-01-01T00:00:00Z', usage(900000, 9000, 9000)), ...buildLines(at)])
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /^specs spec-[0-9a-f]{12} landed: /m)
  assert.doesNotMatch(report.out, /\bfeat\b/)
  const dir = fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-'))
  const said = JSON.parse(fs.readFileSync(path.join(w.work, 'tmp', 'loop', dir, 'report.json'), 'utf8'))
  assert.equal(said.kind, 'specs')
  assert.equal(said.usage.roles.builder.requests, 3, 'only the requests since the change began')
})

test('health, the builds and the retro rhythm count landed epics only', () => {
  const w = world('landed-only')
  const run = (epic, status, dollars, minute) =>
    w.report(epic, reportOf(epic, { status, dollars, start: `2026-12-01T10:${minute}:00Z`, end: `2026-12-01T10:${minute}:30Z`, at: `2026-12-01T10:${minute}:40Z` }))
  run('E01', 'landed', 10, '01')
  run('E02', 'stopped', 100, '02')
  run('spec-0123456789ab', 'landed', 50, '03')
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  assert.match(JSON.parse(health.out).line, /over the last 1 runs: S 1 run \$10\.00/)
  const tally = JSON.parse(w.loop('tally', '--json').out)
  assert.equal(tally.runs, 1, 'one build: a stopped run and a specs-only one are none')
  assert.equal(tally.landed, 1)
  assert.equal(tally.retro.landed_since, 1)
})

// A table of the architecture declaration, as archcheck derives it: the glossary, and each context's id, name, paths
// and published parts.
const GLOSSARY = 'docs/design/architecture/glossary.md'
const TABLE = {
  about: 'Generated by tools/archcheck from docs/design/architecture/architecture.toml.',
  glossary: GLOSSARY,
  contexts: [
    { id: 'kernel', name: 'Kernel', paths: ['crates/pinax-kernel/**'], published: [] },
    { id: 'views', name: 'Views', paths: ['crates/pinax-views/**'], published: [] },
    {
      id: 'new',
      name: 'New things',
      paths: ['crates/pinax-new/**'],
      published: [{ part: 'contracts', what: 'contracts', paths: ['crates/pinax-new/src/wire.rs'] }],
    },
    { id: 'acceptance', name: 'Acceptance', paths: ['tests/**'], published: [] },
  ],
}

test('the brief reports a gap when the Files change the published language without the glossary', () => {
  const w = world('glossary-gap', { declaration: TABLE })
  const files = ['crates/pinax-new/src/wire.rs', 'tests/tests/a.rs']
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, files } } })
  const without = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(without.status, 0, without.err)
  const gaps = JSON.parse(without.out).gaps
  assert.ok(
    gaps.some((g) => /published language/.test(g) && /contracts: crates\/pinax-new\/src\/wire\.rs/.test(g) && /docs\/design\/architecture\/glossary\.md/.test(g)),
    `a glossary gap, from the declaration's table: ${JSON.stringify(gaps)}`,
  )
  assert.match(without.err, /^gap: .*published language/m)

  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, files: [...files, GLOSSARY] } } })
  const listed = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.deepEqual(listed.gaps, [], 'no gap once the glossary is listed')
})

test("the glossary gap follows the declaration's table alone", () => {
  // The cli's arguments are published language in the checkout, but this table's contexts publish no such path.
  const w = world('glossary-table-only', { declaration: TABLE })
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, files: ['crates/pinax-cli/src/args.rs', 'tests/tests/a.rs'] } } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.deepEqual(JSON.parse(brief.out).gaps, [], 'no gap: the table publishes nothing these Files change')
})

test("the loop's config keeps no copy of the declaration, and its table is archcheck's", () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  assert.equal(cfg.published, undefined, 'no published-language table in the config')
  assert.equal(cfg.declaration, undefined, 'no declaration key in the config')
  const table = JSON.parse(fs.readFileSync(path.join(LOOP, 'declaration.json'), 'utf8'))
  assert.match(table.about, /tools\/archcheck/, 'the table says what generates it')
  assert.equal(table.glossary, GLOSSARY)
  const cli = table.contexts.find((c) => c.id === 'cli')
  assert.ok(cli?.published.some((p) => p.paths.includes('crates/pinax-cli/src/args.rs')), 'the cli publishes its arguments')
})

test("a brief written right after another epic landed takes its risk from its own Files, not that epic's diff", () => {
  const w = world('after-landing')
  const before = w.sh(['git', 'rev-parse', 'HEAD'])
  w.write('crates/pinax-gate/src/lib.rs', 'pub fn gate() {}\n')
  w.sh(['git', 'add', 'crates/pinax-gate/src/lib.rs'])
  w.sh(['git', 'commit', '-q', '-m', 'feat(gate): the gate', '-m', 'Why.', '-m', 'Epic: E00'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  const landedAt = w.sh(['git', 'rev-parse', 'HEAD'])
  const e00 = path.join(w.work, 'tmp', 'loop', 'E00')
  fs.mkdirSync(e00, { recursive: true })
  fs.writeFileSync(path.join(e00, 'brief.json'), '{}')
  fs.writeFileSync(path.join(e00, 'push.json'), JSON.stringify({ head: landedAt, base: before }))
  const past = new Date(Date.now() - 3600000)
  fs.utimesSync(path.join(e00, 'brief.json'), past, past)
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const risk = JSON.parse(brief.out).risk
  assert.equal(risk.level, 'low', JSON.stringify(risk.triggers))
  assert.equal(risk.diff, 'low')
})

test("a change to the specs alone counts its own editing from before its first commit", () => {
  const w = world('spec-editing')
  const story = 'docs/design/stories/s01-a.md'
  w.write(story, `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', story])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  const edit = { type: 'tool_use', id: 'e1', name: 'Edit', input: { file_path: path.join(w.work, story), old_string: 'a', new_string: 'b' } }
  w.transcript([
    request('retro', '2020-01-01T00:00:00Z', usage(900000, 9000, 9000)),
    request('edit', '2020-01-01T00:10:00Z', usage(1000, 10, 10), [edit]),
    toolResult('e1', '2020-01-01T00:10:01Z', 'ok'),
    request('after', '2020-01-01T00:11:00Z', usage(1000, 10, 10)),
  ])
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const dir = fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-'))
  const said = JSON.parse(fs.readFileSync(path.join(w.work, 'tmp', 'loop', dir, 'report.json'), 'utf8'))
  assert.equal(said.usage.roles.builder.requests, 2, 'the edit of its story and what followed, not the retro before it')
})

// An epic taken through its build to the base: brief, tests, red, code, gate, an empty review, ready, push (unless
// told to stop at ready).
const pushEpic = (w, { push = true } = {}) => {
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  w.reviewer('a1', path.join(w.records, file), [])
  assert.equal(w.loop('review', 'record', 'general', 'a1').status, 0)
  assert.equal(w.loop('ready').status, 0)
  if (!push) return
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.err)
}

test('the ci step returns while a run goes on, says it is still running, and next names ci again', () => {
  const w = world('ci-running', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushEpic(w)
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'in_progress', conclusion: '', url: 'https://ci/9' }] })
  const started = Date.now()
  const ci = w.loop('ci')
  const took = (Date.now() - started) / 1000
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(ci.out, /still running/)
  assert.ok(took < 30, `the ci step returned within its bound, not when the run ended: ${took} s`)
  const next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'ci', next.why)
  assert.match(next.why, /still running/)

  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/9' }] })
  const again = w.loop('ci')
  assert.equal(again.status, 0, again.out + again.err)
  assert.match(again.out, /passed/)
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'report')
})

test("once an epic's pushed head is in the base, next says it landed and points at the next ready epic", () => {
  const w = world('landed')
  pushEpic(w)
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  // The base moves past the epic's push: another change lands on main.
  w.write('docs/design/stories/index.md', '# Stories\n')
  w.sh(['git', 'add', 'docs/design/stories/index.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): the index', '-m', 'Why.'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  for (const args of [[], ['--epic', 'E01']]) {
    const next = JSON.parse(w.loop('next', ...args, '--json').out)
    assert.equal(next.epic, 'E01')
    assert.equal(next.step, 'done', `${args.join(' ')}: ${next.why}`)
    assert.match(next.why, /E01 landed/)
    assert.match(next.run, /^scripts\/dev story next$/)
  }
})

test("the gate reports one size, code and tests together, measures the loop's own scripts and tests, and no line count refuses or flags", () => {
  const w = world('size')
  // An estimate past the size's old cap flags nothing: the size is what an epic risks and holds, not its lines.
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, estimate: 'about 900 lines of code and 400 of tests' } } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.deepEqual(JSON.parse(brief.out).flags, [], 'no line count flags an epic')
  w.commit({ '.claude/skills/pinax/test/x.test.mjs': "import test from 'node:test'\ntest('x', () => {})\n" }, 'test(build): the loop does the thing')
  w.answers({ 'junit.xml': nodeJunit('does the thing', 'AssertionError [ERR_ASSERTION]'), 'test.exit': '1' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  const code = Array.from({ length: 500 }, (_, i) => `export const x${i} = ${i}\n`).join('')
  w.commit({ '.claude/skills/pinax/loop/x.mjs': code, 'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done') }, 'feat(build): the thing')
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.equal(JSON.parse(gate.out).size.lines, 502, "the loop's 500 lines of code and 2 of tests, together")
  assert.match(gate.err, /^ {2}size: 502 lines, code and tests together/m)
  assert.doesNotMatch(gate.err, /\blimit\b|\bover\b/, 'no cap is set against the size')
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  const said = fs.readFileSync(path.join(w.records, file), 'utf8')
  assert.match(said, /size 502 lines, code and tests together/)
  assert.doesNotMatch(said, /\blimit\b/)
})

test('the brief reports the contexts the Files reach, from the declaration, beside the size', () => {
  const w = world('contexts', { declaration: TABLE })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  assert.deepEqual(JSON.parse(brief.out).contexts, ['Kernel', 'New things', 'Acceptance'], 'in the declaration, in its order')
  assert.match(brief.err, /^E01: A thing \(S, risk [a-z]+; contexts: Kernel, New things, Acceptance\)/m)
})

test('the tally counts a file read through rtk read as a read', () => {
  const w = world('rtk-read')
  const t0 = Date.parse('2026-12-01T10:00:00Z')
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  const lines = buildLines(at)
  lines[0] = request('m1', at(0), usage(200000, 400, 1000), [{ type: 'tool_use', id: 't1', name: 'Bash', input: { command: 'rtk read crates/x.rs' } }])
  w.transcript(lines)
  w.report('E01', reportOf('E01', { start: at(0), end: at(460), at: at(470) }))
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  const move = JSON.parse(tally.out).moves.find((m) => m.role === 'builder')
  assert.ok(move, `a move for the builder: ${tally.err}`)
  assert.match(move.arithmetic, /\b1 of 3 requests only read facts \(1 reads, 1 through the shell\)/)
})

test("the brief flags a done check that runs a crate's own tests, not the black-box tests", () => {
  const w = world('slicing')
  const plain = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.deepEqual(plain.flags, [], 'black-box tests and the full check flag nothing')
  w.write('docs/design/stories/s01-a.md', STORY.replace('`scripts/dev test tests/tests/a.rs && scripts/dev check`', '`scripts/dev test crates/pinax-new && scripts/dev check`'))
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a crate done check', '-m', 'Why.'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const flags = JSON.parse(brief.out).flags
  assert.ok(
    flags.some((f) => /scripts\/dev test crates\/pinax-new/.test(f) && /black-box/.test(f) && /Slicing/.test(f)),
    `a slicing flag: ${JSON.stringify(flags)}`,
  )
  assert.match(brief.err, /^flag: .*black-box/m)
})

test("the spec reviewer judges slicing by the story format's Slicing", () => {
  const w = world('spec-slicing')
  w.write('docs/design/stories/s01-a.md', `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  const made = w.loop('review', 'brief', 'spec')
  assert.equal(made.status, 0, made.err)
  const dir = fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-'))
  const file = fs.readdirSync(path.join(w.work, 'tmp', 'loop', dir)).find((n) => /^review-brief-spec-[0-9a-f]{12}\.md$/.test(n))
  const said = fs.readFileSync(path.join(w.work, 'tmp', 'loop', dir, file), 'utf8')
  assert.match(said, /"Slicing"/)
  assert.match(said, /vertical slice/)
  assert.match(said, /names no crate's internals/)
})

test("a landed epic whose CI was red, or not yet seen to its end, is not left for the next epic", () => {
  const w = world('landed-ci', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushEpic(w)
  const pushedAt = w.sh(['git', 'rev-parse', 'HEAD'])
  // The base moves past the epic's push before its CI was followed.
  w.write('docs/design/stories/index.md', '# Stories\n')
  w.sh(['git', 'add', 'docs/design/stories/index.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): the index', '-m', 'Why.'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  let next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'ci', next.why)
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/8' }] })
  const ci = w.loop('ci')
  assert.equal(ci.status, 1, ci.out + ci.err)
  assert.equal(JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8')).head, pushedAt, "the pushed head's CI is followed, not HEAD's")
  next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'stop', next.why)
  assert.match(next.why, /CI failed/)

  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/8' }] })
  assert.equal(w.loop('ci').status, 0)
  next = JSON.parse(w.loop('next', '--json').out)
  assert.equal(next.step, 'report', next.why)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  assert.equal(JSON.parse(w.loop('next', '--json').out).step, 'done')
})

// A reviewer's brief of a kind, as `review brief` wrote it in a records folder: its file.
const briefOf = (dir, kind) => {
  const name = fs.readdirSync(dir).filter((n) => new RegExp(`^review-brief-${kind}-[0-9a-f]{12}\\.md$`).test(n)).sort((a, b) => fs.statSync(path.join(dir, a)).mtimeMs - fs.statSync(path.join(dir, b)).mtimeMs).pop()
  assert.ok(name, `a ${kind} brief in ${dir}`)
  return path.join(dir, name)
}
// A reviewer briefed, started and recorded: the brief written, the reviewer's transcript, its findings read.
const reviewBy = (w, dir, kind, id, findings = []) => {
  const made = w.loop('review', 'brief', kind)
  assert.equal(made.status, 0, made.out + made.err)
  w.reviewer(id, briefOf(dir, kind), findings)
  const recorded = w.loop('review', 'record', kind, id)
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
}
const nextOf = (w, ...args) => JSON.parse(w.loop('next', ...args, '--json').out)
const specDir = (w) => path.join(w.work, 'tmp', 'loop', fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-')))

test("a run's report is also kept in the clone's shared git directory, where the tally reads it once its worktree is gone", () => {
  const w = world('shared-report')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  const t0 = Date.now() + 60000
  w.transcript(buildLines((s) => new Date(t0 + s * 1000).toISOString()))
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  const common = w.sh(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'])
  // One copy per run: the epic and the session that reported it.
  const kept = path.join(common, 'pinax-loop', 'reports', 'E01--session-1.json')
  assert.ok(fs.existsSync(kept), `the report kept at ${kept}`)
  assert.equal(JSON.parse(fs.readFileSync(kept, 'utf8')).status, 'landed')
  assert.equal(JSON.parse(w.loop('tally', '--json').out).runs, 1, 'the report and its copy are one run')
  // Another session's run of the same epic keeps its own copy beside the first.
  assert.equal(w.loop('report', '--status', 'stopped', '--session', 'session-2').status, 0)
  assert.equal(fs.readdirSync(path.dirname(kept)).length, 2, 'each run of the epic is kept')
  // The worktree that built it goes, and its records with it.
  fs.rmSync(path.join(w.work, 'tmp', 'loop'), { recursive: true, force: true })
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  assert.equal(JSON.parse(tally.out).runs, 1, 'the build is still tallied from its kept copy')
})

test('a change to the specs alone is charged from its first edit, never from a shell command that only names its path', () => {
  const w = world('spec-shell')
  const story = 'docs/design/stories/s01-a.md'
  w.write(story, `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', story])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  const read = { type: 'tool_use', id: 'r1', name: 'Bash', input: { command: `cat ${story}` } }
  const edit = { type: 'tool_use', id: 'e1', name: 'Edit', input: { file_path: path.join(w.work, story), old_string: 'a', new_string: 'b' } }
  w.transcript([
    request('read', '2020-01-01T00:05:00Z', usage(900000, 9000, 9000), [read]),
    toolResult('r1', '2020-01-01T00:05:01Z', STORY),
    request('edit', '2020-01-01T00:10:00Z', usage(1000, 10, 10), [edit]),
    toolResult('e1', '2020-01-01T00:10:01Z', 'ok'),
    request('after', '2020-01-01T00:11:00Z', usage(1000, 10, 10)),
  ])
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const said = JSON.parse(fs.readFileSync(path.join(specDir(w), 'report.json'), 'utf8'))
  assert.equal(said.usage.roles.builder.requests, 2, 'the edit and what followed, not the read before it')
})

test('a rebase that leaves the change as it was keeps its red proof and its reviews, and the gate runs again', () => {
  const w = world('rebase')
  // At high risk, so a reviewer reads the tests commit and another the fixes after any review's head.
  const files = ['crates/pinax-gate/src/lib.rs', 'tests/tests/a.rs']
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, files } } })
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.equal(brief.risk.level, 'high')
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(nextOf(w).step, 'review-tests')
  reviewBy(w, w.records, 'tests', 't1')
  w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', 'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done') }, 'feat(gate): the thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'security', 's1')
  assert.equal(nextOf(w).step, 'push', 'gated and reviewed')

  // Another change lands; the build is rebased onto it, its own diff byte for byte the same.
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  let next = nextOf(w)
  assert.equal(next.step, 'gate', `the new head is gated again, nothing else: ${next.why}`)
  assert.equal(w.loop('gate').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', `neither red nor a review again: ${next.why}`)
  const ready = w.loop('ready')
  assert.equal(ready.status, 0, ready.out + ready.err)
})

test('a change to the specs alone keeps its records through a rebase that leaves it as it was', () => {
  const w = world('spec-rebase')
  w.write('docs/design/stories/s01-a.md', `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  const before = nextOf(w)
  assert.equal(before.step, 'push', before.why)

  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  let next = nextOf(w)
  assert.equal(next.epic, before.epic, 'the same change, under the same records')
  assert.equal(next.step, 'gate', next.why)
  assert.equal(w.loop('gate').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', `its review stands: ${next.why}`)
})

test('a change pushed by hand still gets its CI verdict and its report once it is in the base', () => {
  const w = world('hand-push')
  pushEpic(w, { push: false })
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  let next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(ci.out, /passed/)
  next = nextOf(w)
  assert.equal(next.step, 'report', next.why)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /feat E01 landed/)
  assert.equal(nextOf(w).step, 'done')
})

test('ci tells a job that never ran for want of a runner from a failure, reruns it once, and shows each job', () => {
  const w = world('ci-runner', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushEpic(w)
  const step = (n) => ({ name: `step ${n}`, number: n, status: 'completed', conclusion: 'success' })
  const linux = { name: 'check (linux)', status: 'completed', conclusion: 'success', steps: [step(1), step(2)] }
  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [linux, { name: 'check (macos)', status: 'completed', conclusion: 'cancelled', steps: [] }] },
  })
  const reruns = () => (fs.readFileSync(path.join(w.fake, 'gh-calls'), 'utf8').match(/^run rerun 11 --failed$/gm) || []).length
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.match(ci.out, /check \(macos\): not run: no runner/)
  assert.match(ci.out, /check \(linux\): done/)
  assert.doesNotMatch(ci.out, /: failed/)
  assert.equal(reruns(), 1, 'the run is rerun once')
  let next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  assert.match(next.why, /runner/)

  // Asked again before the rerun shows: rerun no more, still no verdict, and no word of a second shortage.
  const early = w.loop('ci')
  assert.equal(early.status, 0, early.out + early.err)
  assert.doesNotMatch(early.out, /again after a rerun/)
  assert.equal(reruns(), 1, 'never rerun twice')
  assert.equal(nextOf(w).step, 'ci')

  // The rerun goes on: one job done, one still waiting for a runner.
  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'in_progress', conclusion: '', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [linux, { name: 'check (macos)', status: 'queued', conclusion: '', steps: [] }, { name: 'package (nix)', status: 'in_progress', conclusion: '', steps: [step(1)] }] },
  })
  const going = w.loop('ci')
  assert.equal(going.status, 0, going.out + going.err)
  assert.match(going.out, /check \(macos\): queued/)
  assert.match(going.out, /package \(nix\): running/)
  assert.match(going.out, /check \(linux\): done/)
  assert.equal(nextOf(w).step, 'ci')

  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [linux, { ...linux, name: 'check (macos)' }] },
  })
  const passed = w.loop('ci')
  assert.equal(passed.status, 0, passed.out + passed.err)
  assert.match(passed.out, /passed/)
  assert.equal(nextOf(w).step, 'report')
})

test('the gate lists every test path changed since red, fixtures and the harness named as such', () => {
  const w = world('tests-changed')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit(
    {
      'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n',
      'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done'),
      'tests/src/lib.rs': '//! harness, changed\n',
      'tests/fixtures/archcheck/x.toml': 'x = 1\n',
    },
    'feat(new): the thing',
  )
  const gate = w.loop('gate', '--json')
  assert.equal(gate.status, 0, gate.out + gate.err)
  assert.deepEqual(JSON.parse(gate.out).tests_changed, ['tests/fixtures/archcheck/x.toml (fixture)', 'tests/src/lib.rs (harness)'])
  assert.match(gate.err, /changed since the red commit: tests\/fixtures\/archcheck\/x\.toml \(fixture\), tests\/src\/lib\.rs \(harness\)/)
})

test("an epic's change to the declaration or its check needs the architecture reviewer before it is ready", () => {
  const w = world('architecture')
  const toml = 'docs/design/architecture/architecture.toml'
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, files: [toml, 'crates/pinax-new/src/lib.rs', 'tests/tests/a.rs'] } } })
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.ok(brief.models.reviewers.some((r) => r.kind === 'architecture' && r.model === 'opus'), JSON.stringify(brief.models.reviewers))
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [toml]: '[contexts]\n', 'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'docs', 'd1')
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  assert.equal(w.loop('ready').status, 1, 'not ready before the architecture review')
  const made = JSON.parse(w.loop('review', 'brief', 'architecture', '--json').out)
  assert.equal(made.model, 'opus')
  const said = fs.readFileSync(briefOf(w.records, 'architecture'), 'utf8')
  assert.match(said, /rules 1 to 5/)
  assert.match(said, /decision record/)
  assert.match(said, /generated/)
  w.reviewer('a1', briefOf(w.records, 'architecture'), [])
  assert.equal(w.loop('review', 'record', 'architecture', 'a1').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
})

test('a change to the specs alone that touches the declaration needs the architecture reviewer too', () => {
  const w = world('architecture-spec')
  const toml = 'docs/design/architecture/architecture.toml'
  w.write(toml, '[contexts]\n')
  w.sh(['git', 'add', toml])
  w.sh(['git', 'commit', '-q', '-m', 'docs(architecture): a context', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  reviewBy(w, specDir(w), 'architecture', 'ar1')
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
})

test('a change to the specs alone pushed by hand still gets its CI verdict and its report', () => {
  const w = world('spec-hand-push')
  // An epic briefed earlier in the worktree, which a landed specs change must not be taken for.
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.write('docs/design/stories/s01-a.md', `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  const id = nextOf(w).epic
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  let next = nextOf(w)
  assert.equal(next.epic, id, next.why)
  assert.equal(next.step, 'ci', next.why)
  assert.match(w.loop('ci').out, /passed/)
  next = nextOf(w)
  assert.equal(next.step, 'report', next.why)
  const report = w.loop('report', '--status', 'landed')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /^specs spec-[0-9a-f]{12} landed/m)
  assert.equal(nextOf(w).step, 'done')
})

test('a change rebased and pushed by hand is found in the base by its patches, and its CI followed there', () => {
  const w = world('hand-rebase')
  pushEpic(w, { push: false })
  w.land({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() {}\npub fn more() {}\n' }, 'feat(kernel): more')
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
  w.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  const landedAt = w.sh(['git', 'rev-parse', 'HEAD'])
  const next = nextOf(w)
  assert.equal(next.step, 'ci', next.why)
  const ci = w.loop('ci')
  assert.equal(ci.status, 0, ci.out + ci.err)
  assert.equal(JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8')).head, landedAt, 'the commit that landed, not the one gated')
  assert.equal(nextOf(w).step, 'report')
})

test("a spec's Risk: high. counts only as a sentence outside a code span", () => {
  const w = world('spec-risk')
  const said = (doneWhen) => {
    const story = storyJson()
    story.epic.done_when = doneWhen
    w.answers({ 'story.json': story })
    const brief = w.loop('brief', 'S1', 'E01', '--json')
    assert.equal(brief.status, 0, brief.err)
    return JSON.parse(brief.out).risk
  }
  let risk = said('`scripts/dev test tests/tests/a.rs && scripts/dev check`, which proves the rule `Risk: high.` quoted')
  assert.equal(risk.spec, null, 'a code span that quotes the rule rates nothing')
  assert.equal(risk.level, 'low')
  risk = said('`scripts/dev test tests/tests/a.rs && scripts/dev check`. Risk: high.')
  assert.equal(risk.spec, 'high', 'the sentence outside a code span rates the epic')
  assert.equal(risk.level, 'high')
})

test('review record refuses a finding with no title or an unknown severity, records nothing and asks again', () => {
  const w = world('review-malformed')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = fs.readdirSync(w.records).find((n) => /^review-brief-general-[0-9a-f]{12}\.md$/.test(n))
  const before = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)).map((n) => fs.readFileSync(path.join(w.records, n), 'utf8'))
  const tryWith = (id, findings) => {
    w.reviewer(id, path.join(w.records, file), findings)
    return w.loop('review', 'record', 'general', id)
  }
  for (const [id, finding, said] of [
    ['b1', { severity: 'blocker', title: 'a thing', where: 'x:1', why: 'y' }, /blocker/],
    ['b2', { title: 'a thing', where: 'x:1', why: 'y' }, /severity/],
    ['b3', { severity: 'high', title: '  ', where: 'x:1', why: 'y' }, /title/],
  ]) {
    const recorded = tryWith(id, [{ severity: 'low', title: 'fine', where: 'x:2', why: 'z' }, finding])
    assert.equal(recorded.status, 1, recorded.out + recorded.err)
    assert.match(recorded.out + recorded.err, said)
    assert.match(recorded.out + recorded.err, /again/)
    const after = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)).map((n) => fs.readFileSync(path.join(w.records, n), 'utf8'))
    assert.deepEqual(after, before, 'nothing of it is recorded')
  }
  const fine = tryWith('b4', [{ severity: 'High', title: 'a thing', where: 'x:1', why: 'y' }])
  assert.equal(fine.status, 0, fine.out + fine.err)
  assert.match(fine.out, /\(high\) a thing/)
})

test('a failure raised while a test was set up is not red, and is named', () => {
  for (const [name, message, what] of [
    ['sandbox', 'a temporary directory: Os { code: 28, kind: StorageFull }', 'the sandbox'],
    ['identity', 'a git configuration: Os { code: 13, kind: PermissionDenied }', 'the git identity'],
    ['gnupg', 'gnupg mode: Os { code: 1, kind: PermissionDenied }', 'the GnuPG home'],
    ['binary', 'pinax runs (is PINAX_BIN built?): Os { code: 2, kind: NotFound }', 'the binary'],
  ]) {
    const w = world(`setup-${name}`)
    assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
    w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() {}\n#[test]\nfn other() {}\n' }, 'test(kernel): the thing works')
    w.answers({ 'junit.xml': junit([['works', message], ['other', 'assertion `left == right` failed']]), 'test.exit': '100' })
    const red = w.loop('red')
    assert.equal(red.status, 1, red.out + red.err)
    assert.match(red.out, /not red: 1 failed in its setup/)
    assert.match(red.out, new RegExp(`failed in its setup \\(${what}\\): \\S*works`))
  }
})
