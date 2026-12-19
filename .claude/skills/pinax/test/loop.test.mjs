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

- **Size**: S: one small behaviour in one crate
- **Risk**: low: it adds one function and publishes nothing
- **Status**: open
- **Depends on**: none
- **Open decisions**: none
- **Done when**: \`scripts/dev test tests/tests/a.rs && scripts/dev check\`
- **Contexts**: Kernel
`
// A general reviewer's re-rating of the size and the risk from the code, each with its reason.
const RERATING = { size: 'S', size_reason: 'one function in one crate, as predicted', risk: 'low', risk_reason: 'nothing it changes is relied on yet' }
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
          contexts: ['Kernel'],
          commands: [],
          read: [],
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
// A story, given, is the planted story's text in place of STORY, as the base has it.
const world = (name, { config: tweak, declaration, story = STORY } = {}) => {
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
  write('docs/design/stories/s01-a.md', story)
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
  // A reviewer, as Claude Code records one: told only to read its brief, ending with its findings, and a general
  // reviewer's re-rating of the size and the risk beside them (RERATING unless one is given; null gives none).
  const reviewer = (id, briefFile, findings, rerating = /review-brief-general-/.test(briefFile) ? RERATING : null) =>
    reviewerSaying(id, briefFile, `Checked.\n\`\`\`json\n${JSON.stringify({ findings, ...(rerating ? { rerating } : {}) })}\n\`\`\``)
  // A reviewer whose last message is the text given, as it wrote it.
  const reviewerSaying = (id, briefFile, text) => {
    const folder = path.join(claude, 'projects', work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
    fs.mkdirSync(folder, { recursive: true })
    const at = new Date().toISOString()
    const lines = [
      { type: 'user', timestamp: at, message: { role: 'user', content: `Read ${briefFile} and do what it says.` } },
      {
        type: 'assistant',
        timestamp: at,
        message: { id: `m-${id}`, model: 'claude-opus-5-5', content: [{ type: 'text', text }], usage: { input_tokens: 100, output_tokens: 20 } },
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
  return { work, remote, fake, sh, loop, commit, answers, reviewer, reviewerSaying, records, write, transcript, report, land }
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
  // Not pushed, so not landed (AC35): the run is reported as it stands.
  const report = w.loop('report', '--status', 'stopped')
  assert.equal(report.status, 0, report.err)
  assert.match(report.out, /^specs spec-[0-9a-f]{12} stopped: /m)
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
// The architecture declaration's path.
const TOML_FILE = 'docs/design/architecture/architecture.toml'
const TABLE = {
  about: 'Generated by tools/archcheck from docs/design/architecture/architecture.toml.',
  glossary: GLOSSARY,
  contexts: [
    { id: 'kernel', name: 'Kernel', crate: 'crates/pinax-kernel', paths: ['crates/pinax-kernel/**'], ports: [], published: [] },
    { id: 'views', name: 'Views', crate: 'crates/pinax-views', paths: ['crates/pinax-views/**'], ports: [], published: [] },
    {
      id: 'new',
      name: 'New things',
      crate: 'crates/pinax-new',
      paths: ['crates/pinax-new/**'],
      ports: [],
      published: [{ part: 'contracts', what: 'contracts', paths: ['crates/pinax-new/src/wire.rs'] }],
    },
    { id: 'acceptance', name: 'Acceptance', crate: null, paths: ['tests/**'], ports: [], published: [] },
  ],
}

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

test("a brief written right after another epic landed takes its risk from its declared call, not that epic's diff", () => {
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
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const dir = fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-'))
  const said = JSON.parse(fs.readFileSync(path.join(w.work, 'tmp', 'loop', dir, 'report.json'), 'utf8'))
  assert.equal(said.usage.roles.builder.requests, 2, 'the edit of its story and what followed, not the retro before it')
})

// An epic taken through its build to the base: brief, tests, red, code, gate, an empty review, ready, push (unless
// told to stop at ready).
const pushEpic = (w, { push = true, extra = {} } = {}) => {
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/stories/s01-a.md': STORY.replace('**Status**: open', '**Status**: done'), ...extra }, 'feat(new): the thing')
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

test('the brief reports the contexts the epic declares beside the size, and its fact sheet covers the domains their paths reach', () => {
  const w = world('contexts', { declaration: TABLE })
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, contexts: ['New things', 'Kernel'] } } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.contexts, ['Kernel', 'New things'], "the declared ones, in the declaration's order")
  assert.match(brief.err, /^E01: A thing \(S, risk [a-z]+; contexts: Kernel, New things\)/m)
  const names = said.domains.map((d) => d.name)
  assert.ok(names.includes('the pinax-kernel crate'), `the kernel's crate: ${names}`)
  assert.ok(said.domains.some((d) => d.name === 'the pinax-new crate' && d.files === 0), `a crate a declared context names is a domain before it exists: ${names}`)
  assert.ok(!names.includes('the tests crate') && !names.includes('the pinax-cli crate'), `no domain the declared contexts do not reach: ${names}`)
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
  pushEpic(w)
  assert.equal(w.loop('ci').status, 0)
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
  assert.equal(w.loop('report', '--status', 'stopped').status, 0)
  const said = JSON.parse(fs.readFileSync(path.join(specDir(w), 'report.json'), 'utf8'))
  assert.equal(said.usage.roles.builder.requests, 2, 'the edit and what followed, not the read before it')
})

test('a rebase that leaves the change as it was keeps its red proof and its reviews, and the gate runs again', () => {
  // Declared high, so a reviewer reads the tests commit and another the fixes after any review's head.
  const w = world('rebase', { story: STORY.replace('**Risk**: low: it adds one function and publishes nothing', '**Risk**: high: it changes the gate') })
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, contexts: ['Gate'] } } })
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.equal(brief.risk.level, 'high')
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(nextOf(w).step, 'review-tests')
  reviewBy(w, w.records, 'tests', 't1')
  w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', 'docs/design/stories/s01-a.md': STORY.replace('**Risk**: low: it adds one function and publishes nothing', '**Risk**: high: it changes the gate').replace('**Status**: open', '**Status**: done') }, 'feat(gate): the thing')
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
  // Before the code no path calls a reviewer: the diff's paths call the architecture reviewer once they change.
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.ok(!brief.models.reviewers.some((r) => r.kind === 'architecture'), JSON.stringify(brief.models.reviewers))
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
  let n = 0
  // The done check as the base's story has it, and as the story reader gives it.
  const said = (doneWhen) => {
    const w = world(`spec-risk-${++n}`, { story: STORY.replace(/^- \*\*Done when\*\*: .*$/m, `- **Done when**: ${doneWhen}`) })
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

// E58: loop changes judged on cost, time and quality, and each build's forecast (S16's AC20 to AC22, AC24).

const LOOP_FILE = (name) => `.claude/skills/pinax/loop/${name}`
const GUARANTEES = ['red', 'the gate', 'review', 'ready and push', 'ci', 'the done check', 'the risk floor', 'the judge']
// The retro's proposer, an agent of this session whose last message ends with its proposals: its id.
const proposer = (w, id, proposals) => {
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
  fs.mkdirSync(folder, { recursive: true })
  const at = new Date().toISOString()
  const lines = [
    { type: 'user', timestamp: at, message: { role: 'user', content: 'Read the brief and do what it says.' } },
    {
      type: 'assistant',
      timestamp: at,
      message: { id: `m-${id}`, model: 'claude-opus-5-5', content: [{ type: 'text', text: `Proposed.\n\`\`\`json\n${JSON.stringify({ proposals })}\n\`\`\`` }], usage: { input_tokens: 100, output_tokens: 20 } },
    },
  ]
  fs.writeFileSync(path.join(folder, `agent-${id}.jsonl`), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
  fs.writeFileSync(path.join(folder, `agent-${id}.meta.json`), JSON.stringify({ agentType: 'pinax-reader', description: 'retro: proposals' }))
  return id
}
// A proposal as the proposer must give it: the files it would touch, its expectations in the tally's units, its advice.
const assessed = (title, files, extra = {}) => ({
  kind: 'script',
  title,
  why: 'it reads',
  arithmetic: '$2 a build',
  files,
  expectations: [
    { size: 'M', measure: 'dollars', change: -1.5 },
    { size: 'M', measure: 'minutes', change: -4 },
  ],
  advice: { route: 'obvious', why: 'a fact the builder reads, no guarantee' },
  ...extra,
})
const proposalsOf = (w) => {
  const file = path.join(w.work, 'docs/design/proposals.json')
  return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')).proposals : null
}
const factsOf = (w, ...paths) => {
  const done = w.loop('retro', 'facts', ...paths, '--json')
  assert.equal(done.status, 0, done.out + done.err)
  return Object.fromEntries(JSON.parse(done.out).facts.map((f) => [f.path, f]))
}

test('retro facts says whether each path is in the loop and which guarantees it enforces', () => {
  const w = world('retro-facts')
  const found = factsOf(
    w,
    LOOP_FILE('red.mjs'),
    LOOP_FILE('gate.mjs'),
    LOOP_FILE('review.mjs'),
    LOOP_FILE('brief.mjs'),
    LOOP_FILE('lib.mjs'),
    LOOP_FILE('loop.mjs'),
    LOOP_FILE('tally.mjs'),
    '.claude/agents/pinax-reader.md',
    '.claude/skills/pinax/README.md',
    'crates/pinax-kernel/src/lib.rs',
  )
  const has = (file, ...gs) => {
    assert.equal(found[file].loop, true, `${file} is in the loop`)
    for (const g of gs) assert.ok(found[file].guarantees.includes(g), `${file} enforces ${g}: ${found[file].guarantees}`)
  }
  has(LOOP_FILE('red.mjs'), 'red')
  has(LOOP_FILE('gate.mjs'), 'the gate', 'ready and push', 'ci', 'the done check')
  has(LOOP_FILE('review.mjs'), 'review')
  has(LOOP_FILE('brief.mjs'), 'review', 'the done check', 'the risk floor')
  has(LOOP_FILE('lib.mjs'), 'red', 'the risk floor')
  has(LOOP_FILE('loop.mjs'), 'red', 'the gate', 'review', 'ready and push', 'ci')
  has(LOOP_FILE('tally.mjs'), 'the judge')
  has('.claude/agents/pinax-reader.md', 'review')
  assert.deepEqual(found['.claude/skills/pinax/README.md'], { path: '.claude/skills/pinax/README.md', loop: true, guarantees: [] })
  assert.deepEqual(found['crates/pinax-kernel/src/lib.rs'], { path: 'crates/pinax-kernel/src/lib.rs', loop: false, guarantees: [] })
  assert.equal(w.loop('retro', 'facts').status, 2, 'facts of no path is refused')
})

test("the proposer's brief gives it the loop's files and the guarantees each enforces before it proposes", () => {
  const w = world('retro-brief')
  const done = w.loop('retro', 'brief', '--json')
  assert.equal(done.status, 0, done.out + done.err)
  const out = JSON.parse(done.out)
  assert.ok(fs.existsSync(out.path), `the brief written: ${out.path}`)
  assert.ok(fs.existsSync(out.tally), `the tally written beside it: ${out.tally}`)
  const text = fs.readFileSync(out.path, 'utf8')
  assert.ok(text.includes(out.tally), 'the brief names the tally its proposer reads')
  for (const g of GUARANTEES) assert.ok(text.includes(g), `the brief names the guarantee ${g}`)
  assert.ok(text.includes(LOOP_FILE('red.mjs')) && text.includes(LOOP_FILE('gate.mjs')), "the brief gives the loop's files")
  assert.ok(text.includes('retro facts'), 'the brief says how to ask for any other path')
  assert.ok(text.includes('David'), 'the brief says every proposal waits for David')
  const red = out.facts.find((f) => f.path === LOOP_FILE('red.mjs'))
  assert.ok(red && red.guarantees.includes('red'), `the brief's facts: ${JSON.stringify(out.facts)}`)
  assert.ok(out.facts.every((f) => f.loop), 'the brief lists the files of the loop')
})

test("each recorded proposal keeps the script's facts for its files, its expectations and its advice, and waits for David", () => {
  const w = world('retro-record')
  const gateFile = LOOP_FILE('gate.mjs')
  const claims = assessed("Narrow the gate's output", [gateFile], { facts: [{ path: gateFile, loop: false, guarantees: [] }] })
  const other = assessed('Widen the fact sheet', ['crates/pinax-kernel/src/lib.rs'], { advice: { route: 'design', why: 'the brief decides what the builder reads' } })
  const done = w.loop('retro', 'record', proposer(w, 'p1', [claims, other]))
  assert.equal(done.status, 0, done.out + done.err)
  assert.match(done.out, /David/)
  const [gate, kernel] = proposalsOf(w)
  assert.deepEqual(gate.files, [gateFile])
  assert.equal(gate.facts.length, 1)
  assert.equal(gate.facts[0].loop, true, "the script's facts, never the proposer's word")
  assert.ok(gate.facts[0].guarantees.includes('the gate'), `the script's facts: ${JSON.stringify(gate.facts)}`)
  assert.deepEqual(kernel.facts, [{ path: 'crates/pinax-kernel/src/lib.rs', loop: false, guarantees: [] }])
  assert.deepEqual(gate.expectations, claims.expectations)
  assert.deepEqual(gate.advice, claims.advice)
  assert.deepEqual(kernel.advice, { route: 'design', why: 'the brief decides what the builder reads' })
  assert.ok([gate, kernel].every((p) => p.state === 'open'), 'an obvious proposal waits for David as a design one does')
})

test('a block in which a proposal lacks its files, expectations or advice is refused, and none of it is recorded', () => {
  const w = world('retro-refused')
  const good = assessed('Widen the fact sheet', [LOOP_FILE('tally.mjs')])
  const without = (key) => Object.fromEntries(Object.entries(good).filter(([k]) => k !== key))
  const bad = [
    without('files'),
    { ...good, files: [] },
    without('expectations'),
    without('advice'),
    { ...good, advice: { route: 'maybe', why: 'unsure' } },
    { ...good, advice: { route: 'design', why: ' ' } },
    { ...good, expectations: [{ size: 'M', measure: 'dollars' }] },
    { ...good, expectations: [{ size: 'M', measure: 'vibes', change: 1 }] },
    { ...good, expectations: [{ size: 'XL', measure: 'dollars', change: 1 }] },
    { ...good, expectations: [{ size: 'M', measure: '__proto__', change: 1 }] },
    { ...good, expectations: [{ size: 'constructor', measure: 'dollars', change: 1 }] },
  ]
  bad.forEach((proposal, i) => {
    const done = w.loop('retro', 'record', proposer(w, `bad${i}`, [good, proposal]))
    assert.equal(done.status, 1, `case ${i} was recorded: ${done.out}${done.err}`)
    assert.equal(proposalsOf(w), null, `case ${i} wrote the list`)
  })
})

// The judge's world: builds placed as reports, loop changes landed on the base as epics push them, each commit with
// its Epic: trailer (and a fix's Fixes-epic:), from a clone of its own.
const landChange = (w, epic, file = '.claude/skills/pinax/skills/retro/SKILL.md', { fixes = null, commits = 1, also = {} } = {}) => {
  const dir = path.dirname(w.work)
  const other = path.join(dir, `land-${epic}`)
  w.sh(['git', 'clone', '-q', w.remote, other], dir)
  const made = []
  for (let i = 0; i < commits; i++) {
    const rel = commits > 1 ? file.replace(/(\.[A-Za-z]+)$/, `-${i}$1`) : file
    fs.mkdirSync(path.dirname(path.join(other, rel)), { recursive: true })
    fs.writeFileSync(path.join(other, rel), `changed by ${epic}, part ${i}\n`)
    for (const [extra, text] of Object.entries(i ? {} : also)) {
      fs.mkdirSync(path.dirname(path.join(other, extra)), { recursive: true })
      fs.writeFileSync(path.join(other, extra), text)
    }
    w.sh(['git', 'add', rel, ...(i ? [] : Object.keys(also))], other)
    w.sh(['git', 'commit', '-q', '-m', `fix(x): a change by ${epic}`, '-m', 'Why.', '-m', `Epic: ${epic}${fixes ? `\nFixes-epic: ${fixes}` : ''}`], other)
    made.push(w.sh(['git', 'rev-parse', 'HEAD'], other))
  }
  w.sh(['git', 'push', '-q', 'origin', 'main'], other)
  w.sh(['git', 'fetch', '-q', 'origin'])
  return { first: made[0], head: made[made.length - 1] }
}
// A landed build as its report has it: the loop its brief ran on, its cost and time, its findings by severity and the
// CI runs red on its pushed head (none known when null).
const build = (w, epic, at, ranOn, { size = 'M', dollars = 12, minutes = 60, severities = {}, ciRed = 0 } = {}) => {
  const r = reportOf(epic, { size, dollars, at, start: at, end: at })
  r.usage.minutes = minutes
  r.ran_on = ranOn
  const n = Object.values(severities).reduce((a, b) => a + b, 0)
  r.review = { findings: n, fixed: n, rejected: 0, severities }
  if (ciRed !== null) r.ci = { red: ciRed }
  w.report(epic, r)
}
const series = (w, day, n, ranOn, opts = {}, first = 0) => {
  const epics = []
  for (let i = first; i < first + n; i++) {
    const epic = `E${day}${String(i).padStart(2, '0')}`
    build(w, epic, `2026-12-${day}T${String(i).padStart(2, '0')}:00:00Z`, ranOn, opts)
    epics.push(epic)
  }
  return epics
}
const tallied = (w) => {
  const json = w.loop('tally', '--json')
  assert.equal(json.status, 0, json.err)
  const text = w.loop('tally')
  assert.equal(text.status, 0, text.err)
  return { out: JSON.parse(json.out), text: text.out }
}
const changeOf = (out, epic) => {
  const found = (out.changes || []).filter((c) => c.epics.includes(epic))
  assert.equal(found.length, 1, `one loop change of ${epic}: ${JSON.stringify(out.changes)}`)
  return found[0]
}
const lineOf = (text, ...words) => {
  const found = text.split('\n').find((l) => words.every((x) => l.includes(x)))
  assert.ok(found, `a line holding ${words.join(', ')}: ${text}`)
  return found
}
const noLine = (text, ...words) => assert.ok(!text.split('\n').some((l) => words.every((x) => l.includes(x))), `no line holds ${words.join(', ')}: ${text}`)

test('a landed loop change is judged once five builds of a size ran on it, against the builds before it and its expectations', () => {
  const w = world('judge-cost')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 6, start, { dollars: 12, minutes: 60 })
  const one = assessed('Give the builder a fact sheet', ['.claude/skills/pinax/skills/retro/SKILL.md'])
  const two = { ...assessed('Trim the brief', ['.claude/skills/pinax/skills/retro/SKILL.md']), expectations: [{ size: 'M', measure: 'dollars', change: -0.5 }] }
  assert.equal(w.loop('retro', 'record', proposer(w, 'p7', [one, two])).status, 0)
  const ids = proposalsOf(w).map((p) => p.id)
  for (const id of ids) assert.equal(w.loop('retro', 'decide', id, '--accept', 'E07').status, 0)
  const { head } = landChange(w, 'E07')
  series(w, 14, 4, head, { dollars: 16, minutes: 80 })

  let { out, text } = tallied(w)
  let change = changeOf(out, 'E07')
  assert.equal(change.commit, head, 'the change is the commit that landed it')
  assert.deepEqual([...change.proposals].sort(), [...ids].sort())
  let m = change.sizes.M
  assert.equal(m.after.builds, 4)
  assert.equal(m.verdict, 'too early')
  assert.deepEqual(m.regressions, [])
  assert.ok(m.expectations.every((e) => e.measured === null), JSON.stringify(m.expectations))
  noLine(text, 'E07', 'regression')

  series(w, 14, 1, head, { dollars: 16, minutes: 80 }, 4)
  ;({ out, text } = tallied(w))
  m = changeOf(out, 'E07').sizes.M
  assert.equal(m.after.builds, 5)
  assert.equal(m.before.builds, 6)
  assert.deepEqual([m.before.dollars, m.after.dollars], [12, 16])
  assert.deepEqual([m.before.minutes, m.after.minutes], [60, 80])
  assert.deepEqual([...m.regressions].sort(), ['dollars', 'minutes'])
  assert.equal(m.verdict, 'regressed')
  const expected = Object.fromEntries(m.expectations.map((e) => [e.measure, [e.expected, e.measured]]))
  assert.deepEqual(expected, { dollars: [-2, 4], minutes: [-4, 20] })
  const regression = lineOf(text, 'E07', 'regression')
  for (const x of ['$12.00', '$16.00', '60 min', '80 min', 'David']) assert.ok(regression.includes(x), `${x} in ${regression}`)
  assert.ok(text.includes('-$2.00') && text.includes('+$4.00'), text)
  assert.equal(w.sh(['git', 'rev-parse', 'origin/main']), head, 'the tally reverted nothing')
})

test('a loop change no proposal made gets the regression check alone, and a change outside the loop is not judged', () => {
  const w = world('judge-alone')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'E08')
  series(w, 14, 5, head, { dollars: 16, minutes: 61 })
  const outside = landChange(w, 'E09', 'crates/pinax-kernel/src/more.rs')
  series(w, 15, 5, outside.head)
  const { out, text } = tallied(w)
  const m = changeOf(out, 'E08').sizes.M
  assert.deepEqual(changeOf(out, 'E08').proposals, [])
  assert.deepEqual(m.regressions, ['dollars'])
  assert.deepEqual(m.expectations, [])
  const regression = lineOf(text, 'E08', 'regression')
  assert.ok(regression.includes('$12.00') && regression.includes('$16.00'), regression)
  assert.ok(!out.changes.some((c) => c.epics.includes('E09')), 'a change outside the loop is not judged')
})

test("a product epic that regenerates the loop's table of the declaration is no loop change", () => {
  const w = world('judge-generated')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const table = JSON.parse(fs.readFileSync(path.join(w.work, LOOP_FILE('declaration.json')), 'utf8'))
  const regenerated = `${JSON.stringify({ ...table, about: `${table.about} Regenerated.` }, null, 2)}\n`
  const { head } = landChange(w, 'E10', 'docs/design/architecture/architecture.toml', { also: { [LOOP_FILE('declaration.json')]: regenerated } })
  assert.ok(w.sh(['git', 'show', '--name-only', '--format=', head]).includes(LOOP_FILE('declaration.json')), 'the epic regenerated the table')
  series(w, 14, 5, head, { dollars: 16 })
  const { out } = tallied(w)
  assert.ok(!out.changes.some((c) => c.epics.includes('E10')), `a generated file of the loop makes no loop change: ${JSON.stringify(out.changes)}`)
})

test('the build that lands a loop change ran on the loop its brief ran, before the change', () => {
  const w = world('judge-ran-on')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'E07')
  // Its report ran after the push, on the loop the change brought; its brief ran before, on the loop as it was.
  const own = reportOf('E07', { size: 'M', dollars: 40, at: '2026-12-13T20:00:00Z', start: '2026-12-13T19:00:00Z', end: '2026-12-13T20:00:00Z' })
  own.usage.minutes = 200
  own.loop = { source: 'origin/main', commit: head, digest: 'x' }
  w.report('E07', own)
  fs.writeFileSync(
    path.join(w.work, 'tmp', 'loop', 'E07', 'events.jsonl'),
    `${JSON.stringify({ step: 'brief', at: '2026-12-13T19:00:00Z', exit: 0, loop: { source: 'origin/main', commit: start } })}\n`,
  )
  series(w, 14, 5, head)
  const m = changeOf(tallied(w).out, 'E07').sizes.M
  assert.ok(!m.after.epics.includes('E07') && m.before.epics.includes('E07'), JSON.stringify(m))
})

test('critical and high findings that rise are a regression though cost and time fell', () => {
  const w = world('judge-severe')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 6, start, { severities: { low: 1 } })
  const { head } = landChange(w, 'E07')
  series(w, 14, 3, head, { dollars: 8, minutes: 40, severities: { high: 1, low: 1 } })
  series(w, 14, 2, head, { dollars: 8, minutes: 40, severities: { critical: 1, low: 1 } }, 3)
  const { out, text } = tallied(w)
  const m = changeOf(out, 'E07').sizes.M
  assert.ok(m.quality, `the judge weighs quality: ${JSON.stringify(m)}`)
  assert.ok(m.after.dollars < m.before.dollars)
  assert.deepEqual([m.quality.severe.before, m.quality.severe.after], [0, 1])
  const after = m.quality.findings.by_severity.after
  assert.deepEqual([after.high, after.critical], [0.6, 0.4])
  assert.ok(m.regressions.includes('severe') && !m.regressions.includes('dollars'), JSON.stringify(m.regressions))
  assert.equal(m.verdict, 'regressed')
  const line = lineOf(text, '(E07)', 'regression')
  assert.ok(line.includes('critical and high') && line.includes('0 a build before') && line.includes('1 after'), line)
})

test('findings that rise within their threshold are no regression', () => {
  const w = world('judge-findings')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'E07')
  series(w, 14, 5, head, { severities: { low: 1 } })
  const { out, text } = tallied(w)
  const m = changeOf(out, 'E07').sizes.M
  assert.equal(m.quality.findings.after, 1)
  assert.deepEqual(m.regressions, [])
  assert.equal(m.verdict, 'held')
  noLine(text, 'E07', 'regression')
})

test('CI runs red on the pushed head are a quality signal, and a report that never counted them weighs on neither side', () => {
  let w = world('judge-ci')
  let start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  let { head } = landChange(w, 'E07')
  series(w, 14, 5, head, { ciRed: 1 })
  let { out, text } = tallied(w)
  let m = changeOf(out, 'E07').sizes.M
  assert.deepEqual([m.quality.ci_red.before, m.quality.ci_red.after], [0, 1])
  assert.deepEqual(m.regressions, ['ci_red'])
  lineOf(text, '(E07)', 'regression', 'CI runs red')

  w = world('judge-ci-unknown')
  start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start, { ciRed: null })
  ;({ head } = landChange(w, 'E07'))
  series(w, 14, 5, head, { ciRed: 1 })
  ;({ out, text } = tallied(w))
  m = changeOf(out, 'E07').sizes.M
  assert.deepEqual([m.quality.ci_red.before, m.quality.ci_red.after], [null, 1])
  assert.deepEqual(m.regressions, [])
  assert.equal(m.verdict, 'held')
})

test("a fix of landed code is linked by its Fixes-epic: trailer to the epic that landed it, and counted once against its build", () => {
  const w = world('judge-defects')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'E07')
  const after = series(w, 14, 5, head)
  const fixes = [landChange(w, 'E20', 'crates/pinax-kernel/src/fix.rs', { fixes: after[0] }).first, landChange(w, 'E21', 'crates/pinax-kernel/src/fix2.rs', { fixes: after[1], commits: 2 }).first]
  const { out, text } = tallied(w)
  assert.deepEqual(
    (out.defects || []).map((d) => [d.commit, d.epic, d.fixes]).sort(),
    [
      [fixes[0], 'E20', after[0]],
      [fixes[1], 'E21', after[1]],
    ].sort(),
    'one defect for each epic a fix names, at its first commit, however many commits the fix took',
  )
  const m = changeOf(out, 'E07').sizes.M
  assert.deepEqual([m.quality.defects.before, m.quality.defects.after], [0, 0.4])
  assert.ok(m.regressions.includes('defects'), JSON.stringify(m.regressions))
  lineOf(text, '(E07)', 'regression', 'defects')
  assert.ok(!out.changes.some((c) => c.epics.includes('E20') || c.epics.includes('E21')), 'a fix outside the loop is no loop change')
})

test('loop changes whose windows of builds overlap are named as one set, and nothing reverts itself', () => {
  const w = world('judge-sets')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 12, 5, start)
  const seven = landChange(w, 'E07').head
  series(w, 13, 2, seven)
  const eight = landChange(w, 'E08', '.claude/skills/pinax/skills/review/SKILL.md').head
  series(w, 14, 5, eight, { dollars: 16 })
  const nine = landChange(w, 'E09', '.claude/skills/pinax/skills/feat/SKILL.md').head
  series(w, 15, 5, nine, { dollars: 16 })
  const { out, text } = tallied(w)
  assert.deepEqual(changeOf(out, 'E07').shared, [eight])
  assert.deepEqual(changeOf(out, 'E08').shared, [seven])
  assert.deepEqual(changeOf(out, 'E09').shared, [])
  for (const epic of ['E07', 'E08']) {
    const line = lineOf(text, `(${epic})`, 'regression')
    assert.ok(line.includes('set') && line.includes('E07') && line.includes('E08'), line)
  }
  assert.ok(lineOf(text, '(E08)', 'shares').includes('E07'))
  noLine(text, '(E09)', 'shares')
  assert.equal(w.sh(['git', 'rev-parse', 'origin/main']), nine, 'the tally reverted nothing')
})

test("each build's report sets the predicted risk, size and cost beside what happened, the loop its brief ran on, and CI's red runs", () => {
  const w = world('forecast', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  // The Files predict no trigger; the code also changes a dev command, which raises one.
  pushEpic(w, { extra: { 'scripts/check.d/more': '#!/bin/sh\n' } })
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/8' }] })
  assert.equal(w.loop('ci').status, 1)
  w.answers({ 'runs.json': [{ databaseId: 8, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/8' }] })
  assert.equal(w.loop('ci').status, 0)
  const done = w.loop('report', '--status', 'landed')
  assert.equal(done.status, 0, done.err)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(r.ran_on, start, 'the loop its brief ran on')
  assert.notEqual(r.loop.commit, start, "the report's own loop is the one after the push")
  assert.equal(r.ci?.red, 1, 'one pushed head whose CI went red')
  const f = r.forecast
  assert.ok(f, `the report sets nothing predicted beside what happened: ${Object.keys(r)}`)
  assert.deepEqual(f.risk.predicted, { level: 'low', declared: 'low', reason: 'it adds one function and publishes nothing' })
  assert.deepEqual(f.risk.rerated, { level: RERATING.risk, reason: RERATING.risk_reason })
  assert.equal(f.risk.actual.level, 'medium')
  assert.deepEqual(f.risk.actual.triggers.map((t) => t.trigger), ['the sandbox, the dev commands or CI'])
  assert.equal(f.risk.miss, 'under', 'the re-rating, held at its floor, the diff')
  assert.deepEqual(f.size, {
    declared: 'S',
    reason: 'one small behaviour in one crate',
    rerated: { size: RERATING.size, reason: RERATING.size_reason },
    lines: r.size.lines,
  })
  assert.deepEqual(f.cost, { declared: { size: 'S', dollars: 9.2 }, actual: r.usage.dollars })
})

test('the tally names a risk trigger predicted over or under its diff in two builds or more, and changes nothing', () => {
  const w = world('misses')
  const pair = (predicted, actual) => ({
    risk: {
      predicted: { level: predicted.length ? 'medium' : 'low', triggers: predicted.map((t) => ({ trigger: t, level: 'medium' })) },
      actual: { level: actual.length ? 'medium' : 'low', triggers: actual.map((t) => ({ trigger: t, level: 'medium' })) },
    },
  })
  const LOOPS = "the loop's own scripts"
  const DEV = 'the sandbox, the dev commands or CI'
  const SCOPE = 'the real-store guard or the store\'s selection'
  for (const [epic, hour, forecast] of [
    ['E101', '10', pair([LOOPS], [])],
    ['E102', '11', pair([LOOPS], [])],
    ['E103', '12', pair([LOOPS], [LOOPS])],
    ['E104', '13', pair([], [DEV])],
    ['E105', '14', pair([], [SCOPE])],
    ['E106', '15', pair([], [SCOPE])],
  ]) {
    const r = reportOf(epic, { at: `2026-12-13T${hour}:00:00Z`, start: `2026-12-13T${hour}:00:00Z`, end: `2026-12-13T${hour}:00:00Z` })
    r.forecast = forecast
    w.report(epic, r)
  }
  const before = w.sh(['git', 'status', '--porcelain'])
  const { out, text } = tallied(w)
  const named = Object.fromEntries((out.misses?.risk || []).map((m) => [m.name, m]))
  assert.deepEqual(named[LOOPS], { name: LOOPS, over: ['E101', 'E102'], under: [] })
  assert.deepEqual(named[SCOPE], { name: SCOPE, over: [], under: ['E105', 'E106'] })
  assert.ok(!named[DEV], `a miss in one build is not named: ${JSON.stringify(out.misses)}`)
  const line = lineOf(text, LOOPS, 'over')
  assert.ok(line.includes('E101, E102'), line)
  assert.ok(lineOf(text, SCOPE, 'under').includes('E105, E106'))
  assert.equal(w.sh(['git', 'status', '--porcelain']), before, 'the tally changed nothing')
})

test('AGENTS.md and the feat skill say how a fix of landed code names its epic, and the README that loop changes are judged', () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const commits = read('AGENTS.md').split('\n## ').find((s) => s.startsWith('Commits'))
  assert.ok(commits && commits.includes('Fixes-epic: <'), "AGENTS.md's Commits names the Fixes-epic: trailer")
  assert.ok(read('.claude/skills/pinax/skills/feat/SKILL.md').includes('Fixes-epic: <'), 'the feat skill names the trailer')
  const readme = read('.claude/skills/pinax/README.md')
  assert.match(readme, /loop changes? (?:is|are) judged/i)
  assert.match(readme, /wait(?:s)? for David/)
})

// E59: an epic's size and risk declared with a reason and re-rated from its code (S16's AC25 to AC28, D-007).

const LOW = '**Risk**: low: it adds one function and publishes nothing'
const declaring = (risk, size = '**Size**: S: one small behaviour in one crate') =>
  STORY.replace(LOW, risk).replace('**Size**: S: one small behaviour in one crate', size)

test("the brief takes the size and the risk, each with its reason, as origin/main's story has them, never the checkout's", () => {
  const w = world('declared-base')
  // The checkout's story, committed on the branch, and the story reader that reads it, say otherwise: neither counts.
  w.write('docs/design/stories/s01-a.md', declaring('**Risk**: high: the builder says so', '**Size**: XS: the builder says so too'))
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): the builder rates its own epic', '-m', 'Why.'])
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, size: 'XS' } } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const said = JSON.parse(brief.out)
  assert.deepEqual(said.declared, {
    size: 'S',
    size_reason: 'one small behaviour in one crate',
    risk: 'low',
    risk_reason: 'it adds one function and publishes nothing',
  })
  assert.equal(said.epic.size, 'S', "the size is the base's")
  assert.equal(said.risk.level, 'low')
  assert.match(brief.err, /^size S, as declared: one small behaviour in one crate$/m)
  assert.match(brief.err, /^risk low, as declared: it adds one function and publishes nothing$/m)
})

test('the brief refuses an epic with no risk or a risk with no reason, naming what is missing, and names a size with no reason as a gap', () => {
  for (const [name, risk, said] of [
    ['none', null, /E01 declares no risk/],
    ['bare', '**Risk**: medium', /E01 declares its risk medium with no reason/],
    ['stop', '**Risk**: high.', /E01 declares its risk high with no reason/],
    ['colonless', '**Risk**: medium it changes a thing', /E01 declares its risk medium with no reason/],
    ['unknown', '**Risk**: severe: it is', /E01 declares its risk as "severe: it is", not low, medium or high/],
  ]) {
    const story = risk ? declaring(risk) : STORY.replace(`- ${LOW}\n`, '')
    const w = world(`undeclared-${name}`, { story })
    const brief = w.loop('brief', 'S1', 'E01')
    assert.equal(brief.status, 1, `${name}: ${brief.out}${brief.err}`)
    assert.match(brief.out + brief.err, said)
    assert.match(brief.out + brief.err, /\*\*Risk\*\*/, 'it says how to declare it')
    assert.ok(!fs.existsSync(path.join(w.records, 'brief.json')), 'no brief is written')
  }
  const w = world('undeclared-size', { story: declaring(LOW, '**Size**: S') })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const gaps = JSON.parse(brief.out).gaps
  assert.ok(gaps.some((g) => /size S .*no reason/.test(g)), `a size with no reason is a gap: ${gaps}`)
  assert.match(brief.err, /^gap: .*size S .*no reason/m)
})

test('what runs before the code follows the declared risk alone: the brief computes no triggers from a list of paths', () => {
  // Declared low in a context a high trigger's paths hold, its Read line naming the declaration: the builder's effort
  // and no reviewer of the tests follow the call, and no path predicts a trigger or calls a reviewer.
  const low = world('declared-low', { story: declaring(LOW, '**Size**: M: one command') })
  low.land({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n', [TOML_FILE]: '[project]\n' }, 'feat(gate): the gate')
  low.sh(['git', 'pull', '-q', '--rebase', 'origin', 'main'])
  low.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, size: 'M', contexts: ['Gate'], read: [{ path: TOML_FILE, why: 'the map' }] } } })
  const made = low.loop('brief', 'S1', 'E01', '--json')
  assert.equal(made.status, 0, made.out + made.err)
  let brief = JSON.parse(made.out)
  assert.equal(brief.risk.level, 'low')
  assert.equal(brief.models.builder.effort, 'medium', "the declared risk's effort")
  assert.ok(!brief.models.reviewers.some((r) => r.kind === 'tests' || r.kind === 'architecture'), JSON.stringify(brief.models.reviewers))
  assert.equal(brief.risk.files, undefined, `no triggers from a list of paths: ${JSON.stringify(brief.risk)}`)
  assert.equal(brief.risk.touches, undefined, `no risk from a list of paths: ${JSON.stringify(brief.risk)}`)
  assert.doesNotMatch(made.err, /trigger in the Files/)
  low.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  low.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(low.loop('red').status, 0)
  assert.equal(nextOf(low).step, 'build', 'no reviewer of the tests at the declared low')

  // Declared high on Files no trigger names: the builder at high effort, and a reviewer of the tests before the code.
  const high = world('declared-high', { story: declaring('**Risk**: high: it rewrites how commits are made', '**Size**: M: one command') })
  high.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, size: 'M' } } })
  brief = JSON.parse(high.loop('brief', 'S1', 'E01', '--json').out)
  assert.equal(brief.risk.level, 'high')
  assert.equal(brief.models.builder.effort, 'high')
  high.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  high.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(high.loop('red').status, 0)
  assert.equal(nextOf(high).step, 'review-tests')

  // Declared low, its tests commit on a path a high trigger names: the diff's floor, already there, asks for the
  // reviewer of the tests.
  const floor = world('declared-floor')
  assert.equal(floor.loop('brief', 'S1', 'E01').status, 0)
  floor.commit({ 'crates/pinax-gate/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(gate): the thing works')
  floor.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(floor.loop('red').status, 0)
  assert.equal(nextOf(floor).step, 'review-tests')
})

// An epic of the planted story built to its gate, its code in `code` (with its story marked done).
const builtToGate = (w, code = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, story = STORY) => {
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  if (nextOf(w).step === 'review-tests') reviewBy(w, w.records, 'tests', 't1')
  w.commit({ ...code, 'docs/design/stories/s01-a.md': story.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
}

test('the general reviewer is given the declared calls and the facts, and review record refuses its review without a re-rating', () => {
  const w = world('rerate-brief', { declaration: TABLE })
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'scripts/check.d/more': '#!/bin/sh\n' })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = fs.readFileSync(briefOf(w.records, 'general'), 'utf8')
  assert.match(said, /one small behaviour in one crate/, "the size's reason")
  assert.match(said, /it adds one function and publishes nothing/, "the risk's reason")
  assert.match(said, /the sandbox, the dev commands or CI \(medium\)/, "the risk the diff's paths trigger")
  assert.match(said, /\d+ lines, code and tests together/, 'the lines measured')
  assert.match(said, /contexts the diff reaches: [^\n]*New things/, 'the contexts the diff reaches')
  assert.match(said, /"risk_reason"/, 'its answer holds the re-rating')
  const before = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
  w.reviewer('g0', briefOf(w.records, 'general'), [], null)
  const bare = w.loop('review', 'record', 'general', 'g0')
  assert.equal(bare.status, 1, bare.out + bare.err)
  assert.match(bare.out + bare.err, /re-rating/)
  assert.deepEqual(fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)), before, 'nothing recorded')
  w.reviewer('g1', briefOf(w.records, 'general'), [], { ...RERATING, risk_reason: ' ' })
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 1, 'a re-rating needs each reason')
  w.reviewer('g2', briefOf(w.records, 'general'), [])
  const recorded = w.loop('review', 'record', 'general', 'g2')
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
  assert.match(recorded.out, /re-rated: size S/)
  assert.match(recorded.out, /risk now: medium/, 'the re-rating held at its floor, the diff')
  assert.equal(nextOf(w).step, 'push', 'no security reviewer at medium')
})

test('after the code the risk is the highest re-rating, at its floors: the security reviewer and the reviewer of the fixes follow it', () => {
  // Re-rated higher: the security reviewer, then the reviewer of the fixes.
  const up = world('rerate-up')
  builtToGate(up)
  assert.equal(up.loop('review', 'brief', 'general').status, 0)
  up.reviewer('g1', briefOf(up.records, 'general'), [{ severity: 'low', title: 'a nit', where: 'x:1', why: 'y' }], { ...RERATING, risk: 'high', risk_reason: 'it reaches the commit path after all' })
  assert.equal(up.loop('review', 'record', 'general', 'g1').status, 0)
  let next = nextOf(up)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)
  reviewBy(up, up.records, 'security', 's1')
  const fix = up.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the nit')
  assert.equal(up.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(up.loop('gate').status, 0)
  next = nextOf(up)
  assert.equal(next.step, 'review-fix', next.why)

  // Several general reviews: the highest re-rating counts, a later lower one taking nothing away.
  const many = world('rerate-many')
  builtToGate(many)
  assert.equal(many.loop('review', 'brief', 'general').status, 0)
  many.reviewer('g1', briefOf(many.records, 'general'), [], { ...RERATING, risk: 'high', risk_reason: 'it reaches the commit path after all' })
  assert.equal(many.loop('review', 'record', 'general', 'g1').status, 0)
  many.reviewer('g2', briefOf(many.records, 'general'), [], { ...RERATING, risk: 'low' })
  const later = many.loop('review', 'record', 'general', 'g2')
  assert.equal(later.status, 0, later.out + later.err)
  assert.match(later.out, /risk now: high/)
  next = nextOf(many)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)

  // Re-rated low, a spec's own Risk: high. under it: the spec holds it there.
  const done = '- **Done when**: `scripts/dev test tests/tests/a.rs && scripts/dev check`'
  const specced = STORY.replace(done, `${done}. Risk: high.`)
  const spec = world('rerate-spec', { story: specced })
  builtToGate(spec, undefined, specced)
  reviewBy(spec, spec.records, 'general', 'g1')
  next = nextOf(spec)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)

  // Declared high and re-rated low, above no floor: no security reviewer.
  const high = '**Risk**: high: it might touch the commit path'
  const down = world('rerate-down', { story: declaring(high) })
  builtToGate(down, undefined, declaring(high))
  reviewBy(down, down.records, 'general', 'g1')
  next = nextOf(down)
  assert.equal(next.step, 'push', next.why)

  // Re-rated low, its floor high: the diff's paths hold it there.
  const floor = world('rerate-floor')
  builtToGate(floor, { 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n' })
  reviewBy(floor, floor.records, 'general', 'g1')
  next = nextOf(floor)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)
})

test("the spec reviewer judges each epic's size and risk and their reasons against the stories index", () => {
  const w = world('spec-calls')
  w.write('docs/design/stories/s01-a.md', `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'spec').status, 0)
  const said = fs.readFileSync(briefOf(specDir(w), 'spec'), 'utf8')
  assert.match(said, /size and (?:its|their) risk/)
  assert.match(said, /reason/)
  assert.match(said, /docs\/design\/stories\/index\.md/)
})

test('the tally names a declared size or risk its re-ratings set lower or higher in two builds or more', () => {
  const w = world('declared-misses')
  const called = (risk, rerisk, size, resize) => ({
    risk: { predicted: { level: risk, declared: risk, reason: 'why' }, rerated: { level: rerisk, reason: 'why not' }, actual: { level: 'low', triggers: [] } },
    size: { declared: size, reason: 'why', rerated: { size: resize, reason: 'why not' }, lines: 10 },
  })
  for (const [epic, hour, forecast] of [
    ['E201', '10', called('high', 'medium', 'M', 'S')],
    ['E202', '11', called('high', 'low', 'M', 'S')],
    ['E203', '12', called('medium', 'medium', 'S', 'M')],
    ['E204', '13', called('low', 'medium', 'S', 'S')],
  ]) {
    const r = reportOf(epic, { at: `2026-12-14T${hour}:00:00Z`, start: `2026-12-14T${hour}:00:00Z`, end: `2026-12-14T${hour}:00:00Z` })
    r.forecast = forecast
    w.report(epic, r)
  }
  const before = w.sh(['git', 'status', '--porcelain'])
  const { out, text } = tallied(w)
  const declared = out.misses?.declared || []
  const of = (call, value) => declared.find((m) => m.call === call && m.declared === value)
  assert.deepEqual(of('risk', 'high'), { call: 'risk', declared: 'high', over: ['E201', 'E202'], under: [] })
  assert.deepEqual(of('size', 'M'), { call: 'size', declared: 'M', over: ['E201', 'E202'], under: [] })
  assert.ok(!of('risk', 'low') && !of('size', 'S'), `a call re-rated in one build is not named: ${JSON.stringify(declared)}`)
  assert.ok(lineOf(text, 'declared risk high', 'lower').includes('E201, E202'))
  assert.ok(lineOf(text, 'declared size M', 'lower').includes('E201, E202'))
  assert.equal(w.sh(['git', 'status', '--porcelain']), before, 'the tally changed nothing')
})

test("the stories index says how an epic declares its risk and its size's reason, and D-007 says why", () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const format = read('docs/design/stories/index.md').split('\n## ').find((s) => s.startsWith('Format'))
  assert.ok(format, 'the index has its Format')
  assert.match(format, /\*\*Risk\*\*: low, medium or high, a colon, then its reason/)
  assert.match(format, /`M: <[^`>]+>`/, "the size's reason on its line, after its size and a colon")
  assert.match(format, /D-007/)
  assert.doesNotMatch(format, /Until E59 lands/, 'no word of the loop before it')
  assert.match(read('docs/design/stories/_template.md'), /^- \*\*Size\*\*: XS \| S \| M(?:: | \[)/m)
  const why = read('docs/design/decisions/d-007-size-and-risk-judged-with-a-reason.md')
  assert.match(why, /^status: accepted$/m)
  assert.match(why, /## Decision/)
  assert.match(why, /## Rejected/)
})

// E62: what the builder reads first, and the diff in each reviewer's brief (proposal P16).

// A file of `n` numbered lines of 40 bytes each, so 1,000 of them pass the 32 KB a file is given whole.
const bulk = (n, tag = 'x') => Array.from({ length: n }, (_, i) => `${tag} ${String(i + 1).padStart(5, '0')} ${'.'.repeat(39 - tag.length - 7)}`).join('\n') + '\n'
// The planted story with its epic's Ports line and a Read line naming `read`, and the story reader's answer to match.
const portingStory = (read, ports = 'Ports (brain.py lines): 2–4, 7 (one line, `[1]` as D-001 has it), 8.5.') =>
  STORY.replace('What the thing does.', `What the thing does.\n\n${ports}`).replace(
    /- \*\*Contexts\*\*: Kernel\n$/,
    `- **Contexts**: Kernel\n- **Read**: ${read.map((f) => `\`${f}\` — worth reading`).join('; ')}\n`,
  )
// Files committed and pushed, so origin/main holds them.
const atBase = (w, files, subject = 'chore: files the base holds') => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', subject])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
}
// A world whose epic ports brain.py lines and names `read` on its Read line, in the context Kernel; `texts`, given,
// are files origin/main holds.
const porting = (name, read, { brain = 'brain/brain.py', ports, texts = {} } = {}) => {
  const w = world(name, { story: portingStory(read, ports), config: (c) => { c.facts = { ...(c.facts || {}), reference: path.join(BASE, name, brain) } } })
  if (Object.keys(texts).length) atBase(w, texts)
  const said = storyJson()
  said.epic.read = read.map((p) => ({ path: p, why: 'worth reading' }))
  w.answers({ 'story.json': said })
  return w
}
const builderFacts = (w, brief) => {
  const data = JSON.parse(brief.out)
  assert.ok(data.facts, `the brief names its facts file: ${brief.out}`)
  assert.match(brief.err, new RegExp(`^facts: ${data.facts.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\b.*read it before any other file`, 'm'))
  return fs.readFileSync(path.resolve(w.work, data.facts), 'utf8')
}

test("the brief writes the builder's facts to one file: the epic's section, its Read list's text and the brain.py lines its Ports cite, numbered", () => {
  const w = porting('facts-whole', ['crates/pinax-kernel/src/lib.rs', 'crates/pinax-kernel/src', 'assets/logo.png'], {
    texts: { 'assets/logo.png': Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x00, 0x00, 0x01, 0x02]) },
  })
  fs.mkdirSync(path.join(BASE, 'facts-whole', 'brain'), { recursive: true })
  fs.writeFileSync(path.join(BASE, 'facts-whole', 'brain', 'brain.py'), Array.from({ length: 10 }, (_, i) => `brain line ${i + 1}`).join('\n') + '\n')
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +3\t### E01: A thing$/m, "the epic's section, with the story's line numbers")
  assert.match(facts, /^ +\d+\tPorts \(brain\.py lines\): 2–4, 7/m)
  assert.match(facts, /^ +\d+\t- \*\*Done when\*\*:/m, 'the section whole')
  assert.match(facts, /crates\/pinax-kernel\/src\/lib\.rs[^\n]*\n[\s\S]*?^ +1\tpub fn kernel\(\) \{\}$/m, "a file's text, numbered")
  assert.equal(facts.match(/^### `crates\/pinax-kernel\/src\/lib\.rs`/gm)?.length, 1, 'read once, though the Read line and the crate root both name it')
  assert.match(facts, /crates\/pinax-kernel\/src`?[^\n/]*a directory/, 'a directory is named')
  assert.match(facts, /assets\/logo\.png[^\n]*a binary file/, 'a binary file is named')
  assert.doesNotMatch(facts, /PNG/, 'never printed')
  for (const n of [2, 3, 4, 7]) assert.match(facts, new RegExp(`^ +${n}\\tbrain line ${n}$`, 'm'), `brain.py line ${n}, numbered`)
  for (const n of [1, 5, 6, 8]) assert.doesNotMatch(facts, new RegExp(`\\tbrain line ${n}$`, 'm'), `brain.py line ${n} is not cited: an id, a code span and a decimal cite none`)
  assert.ok(facts.indexOf('### E01: A thing') < facts.indexOf('pub fn kernel'), 'the section first')
  assert.ok(facts.indexOf('\tbrain line 2') < facts.indexOf('pub fn kernel'), 'the brain.py lines before the files its Read line names')
})

test('the facts file gives a file up to 32 KB whole, cuts a larger one at a line, and past 96 KB names the rest', () => {
  const files = ['crates/pinax-kernel/src/a.rs', 'crates/pinax-kernel/src/b.rs', 'crates/pinax-kernel/src/c.rs', 'crates/pinax-kernel/src/d.rs', 'crates/pinax-kernel/src/e.rs']
  // 800 lines (32,000 bytes) whole; 1,000 lines (40,000 bytes) cut; then past 96 KB in all.
  const texts = { [files[0]]: bulk(800, 'a'), [files[1]]: bulk(1000, 'b'), [files[2]]: bulk(1000, 'c'), [files[3]]: bulk(1000, 'd'), [files[4]]: bulk(10, 'e') }
  const w = porting('facts-bounds', files, { texts })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +800\ta 00800 /m, 'a file of 32,000 bytes is given whole')
  assert.match(facts, /^ +819\tb 00819 /m, 'a larger one to its first 32 KB')
  assert.doesNotMatch(facts, /^ +820\tb 00820 /m, 'and no further')
  assert.match(facts, /crates\/pinax-kernel\/src\/b\.rs[^\n]*1000 lines[^\n]*stopped at line 819|crates\/pinax-kernel\/src\/b\.rs[^\n]*stopped at line 819[^\n]*1000 lines/, 'its line count and the line it stopped at')
  assert.match(facts, /^ +\d+\tc 0\d{4} /m, 'the third file still given, up to the bound')
  assert.doesNotMatch(facts, /\td 00100 /, 'the whole bounded at 96 KB')
  assert.match(facts, /crates\/pinax-kernel\/src\/e\.rs[^\n]*400 bytes[^\n]*10 lines/, 'past 96 KB a file is named with its size and line count')
  assert.doesNotMatch(facts, /\te 00001 /, 'and never printed')
  // The whole is what the file prints, its section, headings and line numbers included, the names after it aside.
  const named = facts.split('\n').filter((l) => /^### .*: left out, /.test(l))
  const bytes = Buffer.byteLength(facts) - named.reduce((n, l) => n + Buffer.byteLength(l) + 2, 0)
  assert.ok(bytes <= 98304 + 256, `the facts file stays within 96 KB in all: ${bytes}`)
})

test('a brain.py not where the config says is named, and the brief goes on', () => {
  const w = porting('facts-no-brain', ['crates/pinax-kernel/src/lib.rs'], { brain: 'nowhere/brain.py' })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /brain\.py[^\n]*not (?:found )?at [^\n]*nowhere\/brain\.py/, 'brain.py named as missing, with where it was looked for')
  assert.match(facts, /^ +1\tpub fn kernel\(\) \{\}$/m, 'the rest still given')
  assert.equal(JSON.parse(brief.out).next.step, 'tests')
})

test("the feat skill has the builder read the brief's facts file before any other", () => {
  const skill = fs.readFileSync(path.join(CHECKOUT, '.claude/skills/pinax/skills/feat/SKILL.md'), 'utf8')
  const step = skill.split(/\n(?=\d+\. \*\*)/).find((s) => s.startsWith('1. **Brief**'))
  assert.ok(step, 'the feat skill has its Brief step')
  assert.match(step, /facts file/)
  assert.match(step, /before any other/)
})

// The reviewer's brief of a kind, its text.
const briefText = (dir, kind) => fs.readFileSync(briefOf(dir, kind), 'utf8')

test("each reviewer's brief inlines the diff of the range it reviews: the whole change, the tests commit, the fixes", () => {
  // At high risk, a reviewer of the tests commit reads its diff alone.
  const w = world('diff-ranges', { story: STORY.replace(LOW, '**Risk**: high: it changes the gate') })
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(nextOf(w).step, 'review-tests')
  assert.equal(w.loop('review', 'brief', 'tests').status, 0)
  let said = briefText(w.records, 'tests')
  assert.match(said, /^diff --git a\/tests\/tests\/a\.rs b\/tests\/tests\/a\.rs$/m, "the tests commit's diff")
  assert.match(said, /^\+fn works\(\) \{ assert_eq!\(1, 2\) \}$/m)
  reviewBy(w, w.records, 'tests', 't1')

  // The general reviewer reads the whole change.
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/stories/s01-a.md': STORY.replace(LOW, '**Risk**: high: it changes the gate').replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  said = briefText(w.records, 'general')
  assert.match(said, /^diff --git a\/crates\/pinax-new\/src\/lib\.rs b\/crates\/pinax-new\/src\/lib\.rs$/m, "the code's diff")
  assert.match(said, /^\+pub fn new\(\) \{\}$/m)
  assert.match(said, /^diff --git a\/tests\/tests\/a\.rs b\/tests\/tests\/a\.rs$/m, "and the tests'")
  w.reviewer('g1', briefOf(w.records, 'general'), [{ severity: 'high', title: 'a fault', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 0)
  if (nextOf(w).step === 'review') reviewBy(w, w.records, 'security', 's1')

  // The reviewer of the fixes reads the fixes since the last review alone.
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the fault')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  assert.equal(nextOf(w).step, 'review-fix')
  assert.equal(w.loop('review', 'brief', 'fix').status, 0)
  said = briefText(w.records, 'fix')
  assert.match(said, /^\+pub fn new\(\) -> u8 \{$/m, "the fix's diff")
  assert.doesNotMatch(said, /^diff --git a\/tests\/tests\/a\.rs/m, 'nothing before the last review')
})

test("a spec reviewer's brief inlines the change's diff", () => {
  const w = world('diff-spec')
  w.write('docs/design/stories/s01-a.md', `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  assert.equal(w.loop('review', 'brief', 'spec').status, 0)
  const said = briefText(specDir(w), 'spec')
  assert.match(said, /^diff --git a\/docs\/design\/stories\/s01-a\.md b\/docs\/design\/stories\/s01-a\.md$/m)
  assert.match(said, /^\+A clearer line\.$/m)
})

test("a reviewer's diff is bounded as the facts are: a file's cut at 32 KB and past 96 KB left out, each named with the git diff that shows the rest", () => {
  const w = world('diff-bounds')
  const big = { 'crates/pinax-new/src/a.rs': bulk(1000, 'a'), 'crates/pinax-new/src/b.rs': bulk(1000, 'b'), 'crates/pinax-new/src/c.rs': bulk(1000, 'c'), 'crates/pinax-new/src/d.rs': bulk(1000, 'd'), 'crates/pinax-new/src/e.rs': bulk(1000, 'e') }
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', ...big })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = briefText(w.records, 'general')
  const range = '[0-9a-f]{40}\\.\\.[0-9a-f]{40}'
  assert.match(said, /^\+a 00001 /m, 'the first file given')
  assert.doesNotMatch(said, /^\+a 01000 /m, 'to its first 32 KB')
  assert.match(said, new RegExp(`crates/pinax-new/src/a\\.rs[^\\n]*cut[^\\n]*\`git diff ${range} -- crates/pinax-new/src/a\\.rs\``), 'the cut file named with the git diff that shows the rest')
  // a.rs, b.rs and c.rs cut at 32 KB each; d.rs given what is left of 96 KB; e.rs past it.
  assert.doesNotMatch(said, /^\+d 00100 /m, 'the whole bounded at 96 KB')
  assert.doesNotMatch(said, /^\+e 00001 /m, 'a file past 96 KB is left out')
  assert.match(said, new RegExp(`crates/pinax-new/src/e\\.rs[^\\n]*left out[^\\n]*\`git diff ${range} -- crates/pinax-new/src/e\\.rs\``), 'and named with the git diff that shows it')
  assert.match(said, new RegExp(`tests/tests/a\\.rs[^\\n]*\`git diff ${range} -- tests/tests/a\\.rs\``), 'every file after it too')
  for (const f of ['b', 'c', 'd']) {
    assert.match(said, new RegExp(`crates/pinax-new/src/${f}\\.rs[^\\n]*(?:cut|left out)[^\\n]*\`git diff ${range} -- crates/pinax-new/src/${f}\\.rs\``), `${f}.rs, cut or left out, named with its git diff`)
  }
  // The whole is the brief: what it says before the diff counts, and so does every line of the diff.
  const named = said.split('\n').filter((l) => /^- `[^`]+`: (?:cut|left out)/.test(l))
  const bytes = Buffer.byteLength(said.split('\n## Your answer')[0]) - named.reduce((n, l) => n + Buffer.byteLength(l) + 1, 0)
  assert.ok(bytes <= 98304 + 256, `the brief up to its diff's end stays within 96 KB: ${bytes}`)
})

test('a file whose first line alone passes 32 KB is named for that, and the files after it are still given', () => {
  const files = ['crates/pinax-kernel/src/long.rs', 'crates/pinax-kernel/src/lib.rs']
  const w = porting('facts-long-line', files, { texts: { [files[0]]: `${'x'.repeat(40000)}\n` } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /crates\/pinax-kernel\/src\/long\.rs[^\n]*left out[^\n]*first line alone passes 32768 bytes/, 'named for its long line')
  assert.doesNotMatch(facts, /reached 98304 bytes/, 'not for a total it never reached')
  assert.match(facts, /^ +1\tpub fn kernel\(\) \{\}$/m, 'the file after it still given')
})

test('a cited range of brain.py past 32 KB is cut at a line with where it stopped, and one past 96 KB is named alone', () => {
  const w = porting('facts-ranges', ['crates/pinax-kernel/src/lib.rs'], { ports: 'Ports (brain.py lines): 1–1000, 2001–3000, 4001–5000, 6001–7000.' })
  fs.mkdirSync(path.join(BASE, 'facts-ranges', 'brain'), { recursive: true })
  const brain = path.join(BASE, 'facts-ranges', 'brain', 'brain.py')
  fs.writeFileSync(brain, bulk(8000, 'p'))
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.err)
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +819\tp 00819 /m, 'a range given to its first 32 KB')
  assert.doesNotMatch(facts, /^ +820\tp 00820 /m, 'and no further')
  assert.match(facts, /brain\.py lines 1–1000 \(1000 lines, 40000 bytes\): cut[^\n]*stopped at line 819[^\n]*read on from line 820 of [^\n]*brain\.py/, 'its line count, where it stopped and where the rest is')
  assert.match(facts, /^ +2001\tp 02001 /m, 'the next range from its first line')
  assert.match(facts, /brain\.py lines 6001–7000: left out, 40000 bytes, 1000 lines/, 'a range past 96 KB named with its size and line count')
  assert.doesNotMatch(facts, /\tp 06001 /, 'and never printed')
})
// E63: each build counted as it ran. A request of a role as Claude Code records it: its model, and the effort it ran
// at on its line.
const ranLine = (id, at, model, effort) => ({
  type: 'assistant',
  timestamp: at,
  ...(effort ? { effort } : {}),
  message: { id, role: 'assistant', model, content: [{ type: 'text', text: 'ok' }], usage: usage(1000, 10, 10) },
})
// A session's own transcript, under any name, in the world's records of Claude Code.
const sessionLog = (w, session, lines) => {
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'))
  fs.mkdirSync(folder, { recursive: true })
  fs.writeFileSync(path.join(folder, `${session}.jsonl`), `${lines.map((l) => JSON.stringify(l)).join('\n')}\n`)
}
// A landed build, its builder briefed at a model and an effort, and its requests by model and effort as it ran them: in
// its report, or, for a report written before it kept them (old), only in its session's transcript.
const OPUS_HIGH = [{ model: 'claude-opus-5-5', effort: 'high', requests: 3 }]
const ranBuild = (w, epic, at, { size = 'S', dollars = 10, briefed = { model: 'opus', effort: 'high' }, split = OPUS_HIGH, old = false, ranOn = null, status = 'landed' } = {}) => {
  const session = `session-${epic}`
  const r = reportOf(epic, { status, size, dollars, at, start: at, end: at })
  r.session = session
  r.usage.agents[0].id = session
  r.usage.roles.builder.model = split[0].model
  r.usage.roles.builder.requests = split.reduce((n, x) => n + x.requests, 0)
  r.models = { builder: briefed }
  r.ran_on = ranOn
  if (old) sessionLog(w, session, split.flatMap((x, i) => Array.from({ length: x.requests }, (_, k) => ranLine(`${epic}-${i}-${k}`, at, x.model, x.effort))))
  else r.usage.roles.builder.ran = split
  w.report(epic, r)
}

test("a report records each role's requests by model and effort beside the brief's, and the report and next name a builder off its brief", () => {
  const w = world('ran-report')
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.deepEqual(brief.models.builder, { model: 'opus', effort: 'medium', trial: true }, 'an S epic is briefed into the effort trial')
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  // Two requests at high, then one on Sonnet at the briefed effort, written as two lines (one per content block).
  w.transcript([
    ranLine('m1', at(0), 'claude-opus-5-5', 'high'),
    ranLine('m2', at(10), 'claude-opus-5-5', 'high'),
    ranLine('m3', at(20), 'claude-sonnet-5-5', 'medium'),
    ranLine('m3', at(21), 'claude-sonnet-5-5', 'medium'),
  ])
  w.reviewer('g1', path.join(w.records, 'brief.json'), [])

  const next = w.loop('next')
  assert.equal(next.status, 0, next.err)
  assert.match(next.out, /off its brief \(opus at medium\)/)
  assert.ok(next.out.includes('claude-opus-5-5 at high 2') && next.out.includes('claude-sonnet-5-5 at medium 1'), next.out)

  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.deepEqual(r.usage.roles.builder.ran, [
    { model: 'claude-opus-5-5', effort: 'high', requests: 2 },
    { model: 'claude-sonnet-5-5', effort: 'medium', requests: 1 },
  ])
  assert.deepEqual(r.usage.roles.agent.ran, [{ model: 'claude-opus-5-5', effort: null, requests: 1 }], "every role's, an effort its transcript does not name unknown")
  assert.deepEqual(r.models.builder, brief.models.builder, 'beside what the brief set the builder')
  assert.deepEqual(r.models.off, { model: 1, effort: 2, of: 3 })
  assert.match(done.out, /off its brief \(opus at medium\): claude-opus-5-5 at high 2, claude-sonnet-5-5 at medium 1/)
})

test('a build any of whose builder requests ran off the configured model is kept out of health and the baselines, and listed apart', () => {
  const w = world('ran-apart')
  // E53 ran wholly on Sonnet, its report written before reports kept the split: its transcript says so. E11 began on
  // Sonnet, its report keeping the split.
  ranBuild(w, 'E53', '2026-12-01T01:00:00Z', { dollars: 2, old: true, split: [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }] })
  ranBuild(w, 'E11', '2026-12-01T02:00:00Z', {
    dollars: 3,
    split: [
      { model: 'claude-sonnet-5-5', effort: 'high', requests: 1 },
      { model: 'claude-opus-5-5', effort: 'high', requests: 5 },
    ],
  })
  for (let i = 0; i < 5; i++) ranBuild(w, `E2${i}`, `2026-12-01T1${i}:00:00Z`, { dollars: 10 + i, old: i === 0 })
  const health = w.loop('health', '--json')
  assert.equal(health.status, 0, health.err)
  // Kept out: five runs, $10 to $14, whose first five set the S baseline at their median, $12.
  assert.match(JSON.parse(health.out).line, /S 5 runs \$12\.00 \(baseline \$12\.00, \+0%\)/)
  const { out, text } = tallied(w)
  assert.equal(out.runs, 5)
  assert.deepEqual(
    (out.apart || []).map((a) => [a.epic, a.split]),
    [
      ['E53', [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }]],
      [
        'E11',
        [
          { model: 'claude-sonnet-5-5', effort: 'high', requests: 1 },
          { model: 'claude-opus-5-5', effort: 'high', requests: 5 },
        ],
      ],
    ],
  )
  const line = lineOf(text, 'kept apart', 'E53')
  assert.ok(line.includes('claude-sonnet-5-5 at high 4') && line.includes('E11'), line)
})

test("a build off the configured model is kept out of the judge's verdicts on loop changes and the verdict on a role's model", () => {
  const w = world('ran-judge')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'E07')
  ranBuild(w, 'E1400', '2026-12-14T00:00:00Z', { size: 'M', dollars: 40, ranOn: head, split: [{ model: 'claude-sonnet-5-5', effort: 'high', requests: 4 }] })
  series(w, 14, 5, head, {}, 1)
  const { out } = tallied(w)
  const m = changeOf(out, 'E07').sizes.M
  assert.equal(m.after.builds, 5)
  assert.ok(!m.after.epics.includes('E1400') && !m.before.epics.includes('E1400'), JSON.stringify(m))
  assert.ok(!out.models.some((x) => x.role === 'builder'), `the builder's model never changed by design: ${JSON.stringify(out.models)}`)
})

test("the effort trial counts a build only when every builder request ran at its effort, and the brief keeps XS and S epics in it until that many have", () => {
  const w = world('ran-trial')
  const trial = { model: 'opus', effort: 'medium', trial: true }
  const high = [{ model: 'claude-opus-5-5', effort: 'high', requests: 3 }]
  const medium = [{ model: 'claude-opus-5-5', effort: 'medium', requests: 3 }]
  // E60 and E61 were briefed at medium in the trial and ran every request at high, as their transcripts show; E43 too,
  // its report keeping the split; E30 and E31 ran at medium.
  ranBuild(w, 'E60', '2026-12-02T01:00:00Z', { briefed: trial, split: high, old: true })
  ranBuild(w, 'E61', '2026-12-02T02:00:00Z', { briefed: trial, split: high, old: true })
  ranBuild(w, 'E43', '2026-12-02T03:00:00Z', { briefed: trial, split: high })
  ranBuild(w, 'E30', '2026-12-02T04:00:00Z', { briefed: trial, split: medium })
  ranBuild(w, 'E31', '2026-12-02T05:00:00Z', { briefed: trial, split: medium, old: true })
  const { out, text } = tallied(w)
  assert.equal(out.trial.builds, 2, JSON.stringify(out.trial))
  lineOf(text, 'trial of medium effort', '2 of 5 builds')
  const health = w.loop('health')
  assert.equal(health.status, 0, health.err)
  const said = lineOf(health.out, 'trial', 'off its effort')
  assert.ok(said.includes('3 of 5') && ['E60', 'E61', 'E43'].every((e) => said.includes(e)), said)
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.deepEqual(brief.models.builder, trial, 'two trial builds ran at its effort, of the five it counts')
})

test('a single critical or high finding, red CI run or later defect in a window of five is a regression; findings keep their threshold of 1', () => {
  const w = world('judge-zero')
  const start = w.sh(['git', 'rev-parse', 'origin/main'])
  series(w, 13, 5, start)
  const { head } = landChange(w, 'E07')
  const after = [
    ...series(w, 14, 1, head, { severities: { high: 1 } }),
    ...series(w, 14, 1, head, { ciRed: 1 }, 1),
    ...series(w, 14, 3, head, {}, 2),
  ]
  landChange(w, 'E20', 'crates/pinax-kernel/src/fix.rs', { fixes: after[2] })
  const { out, text } = tallied(w)
  const m = changeOf(out, 'E07').sizes.M
  assert.deepEqual([m.quality.severe.after, m.quality.ci_red.after, m.quality.defects.after, m.quality.findings.after], [0.2, 0.2, 0.2, 0.2])
  assert.deepEqual([...m.regressions].sort(), ['ci_red', 'defects', 'severe'], 'a finding of any severity rises past 1 only')
  assert.equal(m.verdict, 'regressed')
  lineOf(text, '(E07)', 'regression', 'critical and high')
})

test('report --status landed refuses a run whose CI on its pushed head has not passed, naming the step it is at', () => {
  const landedNow = (w, step, why) => {
    const r = w.loop('report', '--status', 'landed')
    assert.equal(r.status, 2, `refused at ${step}: ${r.out}${r.err}`)
    assert.match(r.err, new RegExp(`next is ${step}: .*${why}`))
    const kept = readJsonFile(path.join(w.records, 'report.json'))
    assert.ok(!kept || kept.status !== 'landed', 'no landed report written')
  }
  let w = world('landed-refused', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  landedNow(w, 'tests', 'no commit')
  pushEpic(w)
  landedNow(w, 'ci', 'not yet seen|follow its CI')
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'in_progress', conclusion: '', url: 'https://ci/9' }] })
  assert.equal(w.loop('ci').status, 0)
  landedNow(w, 'ci', 'still running')
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/9' }] })
  assert.equal(w.loop('ci').status, 1)
  landedNow(w, 'stop', 'CI failed')
  w.answers({ 'runs.json': [{ databaseId: 9, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/9' }] })
  assert.equal(w.loop('ci').status, 0)
  const done = w.loop('report', '--status', 'landed')
  assert.equal(done.status, 0, done.err)
  assert.match(done.out, /feat E01 landed/)

  w = world('landed-refused-runner', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushEpic(w)
  w.answers({
    'runs.json': [{ databaseId: 11, name: 'CI', status: 'completed', conclusion: 'failure', url: 'https://ci/11' }],
    'jobs-11.json': { jobs: [{ name: 'check (macos)', status: 'completed', conclusion: 'cancelled', steps: [] }] },
  })
  assert.equal(w.loop('ci').status, 0)
  landedNow(w, 'ci', 'runner')

  // A change to the specs alone, its CI on its pushed head not yet seen.
  w = world('landed-refused-spec')
  w.write('docs/design/stories/s01-a.md', `${STORY}\nA clearer line.\n`)
  w.sh(['git', 'add', 'docs/design/stories/s01-a.md'])
  w.sh(['git', 'commit', '-q', '-m', 'docs(stories): a clearer line', '-m', 'Why.'])
  const r = w.loop('report', '--status', 'landed')
  assert.equal(r.status, 2, r.out + r.err)
  assert.match(r.err, /next is gate: /)
})
const readJsonFile = (file) => (fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : null)

test('the report and next name a builder off its briefed effort alone, on the configured model', () => {
  const w = world('ran-effort')
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  const t0 = Date.now() + 60000
  const at = (s) => new Date(t0 + s * 1000).toISOString()
  w.transcript([ranLine('m1', at(0), 'claude-opus-5-5', 'high'), ranLine('m2', at(10), 'claude-opus-5-5', 'high')])
  const next = w.loop('next')
  assert.match(next.out, /off its brief \(opus at medium\): claude-opus-5-5 at high 2/)
  const done = w.loop('report', '--status', 'stopped')
  assert.equal(done.status, 0, done.err)
  assert.match(done.out, /off its brief \(opus at medium\): claude-opus-5-5 at high 2/)
  assert.deepEqual(JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8')).models.off, { model: 0, effort: 2, of: 2 })
})

test('the effort trial counts no build off the configured model, and the brief counts landed builds as the tally does', () => {
  const w = world('ran-trial-model')
  const trial = { model: 'opus', effort: 'medium', trial: true }
  const medium = [{ model: 'claude-opus-5-5', effort: 'medium', requests: 3 }]
  for (let i = 0; i < 4; i++) ranBuild(w, `E3${i}`, `2026-12-02T0${i}:00:00Z`, { briefed: trial, split: medium })
  // At the trial's effort, but on Sonnet; and a run at its effort that stopped.
  ranBuild(w, 'E40', '2026-12-02T05:00:00Z', { briefed: trial, split: [{ model: 'claude-sonnet-5-5', effort: 'medium', requests: 3 }] })
  ranBuild(w, 'E41', '2026-12-02T06:00:00Z', { briefed: trial, split: medium, status: 'stopped' })
  assert.equal(tallied(w).out.trial.builds, 4)
  const brief = JSON.parse(w.loop('brief', 'S1', 'E01', '--json').out)
  assert.deepEqual(brief.models.builder, trial, 'four builds counted, of the five the trial counts')
})

// E64: the review guarantee's holes closed: the architecture reviewer on the fixes, the reviewer of the fixes never
// stood in for, a re-rating that records, the published files no part names (S16's AC36 to AC40, P27, P29, P31).

const TOML = 'docs/design/architecture/architecture.toml'
const doneStory = (story = STORY) => story.replace('**Status**: open', '**Status**: done')

test('once the architecture reviewer has read a change, a fix that changes the declaration, its check or a decision record calls it again on the fixes since', () => {
  const w = world('architecture-again')
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [TOML]: '[contexts]\n' })
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  reviewBy(w, w.records, 'docs', 'd1')
  reviewBy(w, w.records, 'architecture', 'a1')
  // A fix of the code alone calls no one again.
  const fix = w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }, 'fix(new): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  let next = nextOf(w)
  assert.equal(next.step, 'push', next.why)

  let n = 1
  for (const [file, text] of [
    [TOML, '[contexts]\n[contexts.new]\n'],
    ['tools/archcheck/src/main.rs', 'fn main() {}\n'],
    ['docs/design/decisions/d-009-a-choice.md', '# D-009: A choice\n'],
  ]) {
    w.commit({ [file]: text }, `fix(new): ${file}`)
    assert.equal(w.loop('gate').status, 0)
    next = nextOf(w)
    assert.equal(next.step, 'review', `${file}: ${next.why}`)
    assert.match(next.why, /architecture/, file)
    assert.equal(w.loop('ready').status, 1, `${file}: not ready before the architecture reviewer reads the fix`)
    assert.equal(w.loop('review', 'brief', 'architecture').status, 0)
    const said = briefText(w.records, 'architecture')
    assert.ok(said.includes(`diff --git a/${file} b/${file}`), `${file}: the fix's diff`)
    assert.doesNotMatch(said, /^diff --git a\/tests\/tests\/a\.rs/m, `${file}: nothing before its last review`)
    w.reviewer(`a${++n}`, briefOf(w.records, 'architecture'), [])
    assert.equal(w.loop('review', 'record', 'architecture', `a${n}`).status, 0)
    next = nextOf(w)
    assert.equal(next.step, 'push', `${file}: ${next.why}`)
  }
})

test('a change to the specs alone calls the architecture reviewer again when a fix after its review changes the declaration', () => {
  const w = world('architecture-spec-again')
  w.write(TOML, '[contexts]\n')
  w.sh(['git', 'add', TOML])
  w.sh(['git', 'commit', '-q', '-m', 'docs(architecture): a context', '-m', 'Why.'])
  assert.equal(w.loop('gate').status, 0)
  reviewBy(w, specDir(w), 'spec', 'sp1')
  reviewBy(w, specDir(w), 'architecture', 'ar1', [{ severity: 'low', title: 'the context unnamed', where: `${TOML}:1`, why: 'y' }])
  w.write(TOML, '[contexts]\n[contexts.new]\n')
  w.sh(['git', 'add', TOML])
  w.sh(['git', 'commit', '-q', '-m', 'docs(architecture): the context named', '-m', 'Why.'])
  const fix = w.sh(['git', 'rev-parse', 'HEAD'])
  assert.equal(w.loop('gate').status, 0)
  // The round of fixes answered first, then one re-read of it.
  let next = nextOf(w)
  assert.equal(next.step, 'fix', next.why)
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  assert.equal(w.loop('ready').status, 1, 'not ready before the architecture reviewer reads the fix')
  assert.equal(w.loop('review', 'brief', 'architecture').status, 0)
  const said = briefText(specDir(w), 'architecture')
  assert.match(said, /^\+\[contexts\.new\]$/m, "the fix's diff")
  assert.doesNotMatch(said, /^\+\[contexts\]$/m, 'nothing before its last review')
  assert.match(said, /R1 \(low\) the context unnamed[^\n]*fixed in/, 'the findings so far, with their answers')
  w.reviewer('ar2', briefOf(specDir(w), 'architecture'), [])
  assert.equal(w.loop('review', 'record', 'architecture', 'ar2').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)
})

test('a decision record calls the architecture reviewer at its first review', () => {
  const w = world('architecture-decision')
  const record = 'docs/design/decisions/d-009-a-choice.md'
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', [record]: '# D-009: A choice\n' })
  reviewBy(w, w.records, 'general', 'g1')
  reviewBy(w, w.records, 'docs', 'd1')
  const next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /architecture/)
  assert.equal(w.loop('review', 'brief', 'architecture').status, 0)
  assert.match(briefText(w.records, 'architecture'), /decision record/)
})

test('a review first due after the fixes never stands in for the reviewer of the fixes', () => {
  // A fix raises the risk to high: the security reviewer, first due then, reads HEAD, and the reviewer of the fixes is
  // still called.
  const w = world('fix-not-stood-in')
  builtToGate(w)
  reviewBy(w, w.records, 'general', 'g1', [{ severity: 'low', title: 'a nit', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  const fix = w.commit({ 'crates/pinax-gate/src/lib.rs': 'pub fn gate() {}\n' }, 'fix(gate): the nit')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  assert.equal(w.loop('gate').status, 0)
  let next = nextOf(w)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /security/)
  reviewBy(w, w.records, 'security', 's1')
  next = nextOf(w)
  assert.equal(next.step, 'review-fix', next.why)
  assert.equal(w.loop('ready').status, 1, 'not ready before the reviewer of the fixes')
  assert.equal(w.loop('review', 'brief', 'fix').status, 0)
  const said = briefText(w.records, 'fix')
  assert.match(said, /^diff --git a\/crates\/pinax-gate\/src\/lib\.rs/m, "the fix's diff")
  assert.doesNotMatch(said, /^diff --git a\/tests\/tests\/a\.rs/m, 'nothing before the review it fixes')
  w.reviewer('f1', briefOf(w.records, 'fix'), [])
  assert.equal(w.loop('review', 'record', 'fix', 'f1').status, 0)
  next = nextOf(w)
  assert.equal(next.step, 'push', next.why)

  // A high finding fixed in a fix that touches the docs: the docs reviewer, first due then, reads HEAD and finds
  // nothing, and the reviewer of the fixes is still called.
  const d = world('fix-not-stood-in-docs')
  builtToGate(d)
  reviewBy(d, d.records, 'general', 'g1', [{ severity: 'high', title: 'a fault', where: 'crates/pinax-new/src/lib.rs:1', why: 'y' }])
  const fixed = d.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n', 'docs/guide.md': '# Guide\n' }, 'fix(new): the fault')
  assert.equal(d.loop('review', 'answer', 'R1', '--fixed', fixed).status, 0)
  assert.equal(d.loop('gate').status, 0)
  next = nextOf(d)
  assert.equal(next.step, 'review', next.why)
  assert.match(next.why, /docs/)
  reviewBy(d, d.records, 'docs', 'd1')
  next = nextOf(d)
  assert.equal(next.step, 'review-fix', next.why)
})

test("a critical or high finding fixed in any record, the tests reviewer's included, calls the reviewer of the fixes", () => {
  const high = '**Risk**: high: it might touch the commit path'
  const w = world('fix-tests-finding', { story: declaring(high) })
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  assert.equal(nextOf(w).step, 'review-tests')
  reviewBy(w, w.records, 'tests', 't1', [{ severity: 'high', title: 'a case unproven', where: 'tests/tests/a.rs:2', why: 'y' }])
  const fix = w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n#[test]\nfn more() { assert_eq!(1, 3) }\n' }, 'test(kernel): the case')
  assert.equal(w.loop('review', 'answer', 'R1', '--fixed', fix).status, 0)
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/stories/s01-a.md': doneStory(declaring(high)) }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
  // Re-rated low, above no floor: the general reviewer alone, and the tests reviewer's fixed finding still calls the
  // reviewer of the fixes.
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  w.reviewer('g1', briefOf(w.records, 'general'), [])
  assert.equal(w.loop('review', 'record', 'general', 'g1').status, 0)
  const next = nextOf(w)
  assert.equal(next.step, 'review-fix', next.why)
  assert.match(next.why, /critical or high/)
})

test('the general reviewer is asked for its re-rating flat beside its findings, and the flat and the nested forms both record', () => {
  const w = world('rerate-flat')
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = briefText(w.records, 'general')
  assert.match(said, /^\{"findings": \[.*\], "size": "XS\|S\|M\|past M", "size_reason": [^\n]*"risk": "low\|medium\|high", "risk_reason": [^\n]*\}$/m, 'the re-rating flat beside the findings')
  assert.doesNotMatch(said, /"rerating"/, 'not nested')
  const file = briefOf(w.records, 'general')
  w.reviewerSaying('g1', file, `Checked.\n\`\`\`json\n${JSON.stringify({ findings: [], ...RERATING, risk: 'medium' })}\n\`\`\``)
  const flat = w.loop('review', 'record', 'general', 'g1')
  assert.equal(flat.status, 0, flat.out + flat.err)
  assert.match(flat.out, /re-rated: size S \(one function in one crate, as predicted\); risk medium/)
  w.reviewer('g2', file, [], RERATING)
  const nested = w.loop('review', 'record', 'general', 'g2')
  assert.equal(nested.status, 0, nested.out + nested.err)
  assert.match(nested.out, /re-rated: size S/)
})

test('review record tells a block that does not parse, with the parser\'s message, from a missing one', () => {
  const w = world('review-unparsed')
  builtToGate(w)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const file = briefOf(w.records, 'general')
  const before = fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n))
  // The nested re-rating closed in the wrong place, as E11's general reviewer wrote it.
  const broken = '{"findings": [], "rerating": {"size": "S", "size_reason": "x"}, "risk": "low", "risk_reason": "y"}}'
  let message = ''
  try {
    JSON.parse(broken)
  } catch (e) {
    message = e.message
  }
  assert.ok(message, 'the block does not parse')
  w.reviewerSaying('g1', file, `Checked.\n\`\`\`json\n${broken}\n\`\`\``)
  const bad = w.loop('review', 'record', 'general', 'g1')
  assert.equal(bad.status, 1, bad.out + bad.err)
  assert.match(bad.out + bad.err, /does not parse/)
  assert.ok((bad.out + bad.err).includes(message), `the parser's message: ${bad.out + bad.err}`)
  assert.doesNotMatch(bad.out + bad.err, /no findings block/)
  w.reviewerSaying('g2', file, 'Checked, and nothing to say.')
  const missing = w.loop('review', 'record', 'general', 'g2')
  assert.equal(missing.status, 1, missing.out + missing.err)
  assert.match(missing.out + missing.err, /no findings block/)
  assert.doesNotMatch(missing.out + missing.err, /does not parse/)
  assert.deepEqual(fs.readdirSync(w.records).filter((n) => /^review-[0-9a-f]{40}\.json$/.test(n)), before, 'nothing recorded')
})

test("the general reviewer's brief lists each changed file of a context with published parts that no part of it names", () => {
  const w = world('unnamed-published', { declaration: TABLE })
  builtToGate(w, {
    'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n',
    'crates/pinax-new/src/wire.rs': 'pub struct Wire;\n',
    'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() -> u8 { 1 }\n',
  })
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = briefText(w.records, 'general')
  const line = said.split('\n').find((l) => /no part of it names/.test(l))
  assert.ok(line, 'a line names the files no published part names')
  assert.match(line, /`crates\/pinax-new\/src\/lib\.rs` \(New things\)/)
  assert.doesNotMatch(line, /wire\.rs/, 'a file a part names is not listed')
  assert.doesNotMatch(line, /pinax-kernel/, 'a context with no published parts is not listed')
  assert.match(line, /rule 7/)
})

test('AGENTS.md rule 1 and D-005 say naming a file in a published part is rule 7\'s bookkeeping, and the map still takes a decision record', () => {
  const read = (rel) => fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')
  const rule = read('AGENTS.md').split(/^1\. \*\*Contexts own facts\.\*\*/m)[1].split(/^2\. /m)[0].replace(/\s+/g, ' ')
  assert.match(rule, /published part/)
  assert.match(rule, /rule 7's bookkeeping/)
  assert.match(rule, /the epic whose finding asks for it/)
  assert.match(rule, /`owns`, `reads` and `uses`/)
  assert.match(rule, /decision record/)
  assert.match(rule, /second reviewer/)
  const d005 = read('docs/design/decisions/d-005-published-parts-in-the-declaration.md').replace(/\s+/g, ' ')
  assert.match(d005, /## Amended \(E64\)/)
  assert.match(d005, /rule 7's bookkeeping/)
  const skill = read('.claude/skills/pinax/skills/feat/SKILL.md').replace(/\s+/g, ' ')
  assert.match(skill, /decision record/)
  assert.match(skill, /architecture reviewer again/)
  assert.match(read('.claude/skills/pinax/skills/review/SKILL.md').replace(/\s+/g, ' '), /architecture reviewer again/)
  assert.match(read('.claude/skills/pinax/README.md').replace(/\s+/g, ' '), /flat beside its findings/)
})

// E65: an epic declares its contexts, and the brief computes what the builder reads (S16's AC41 to AC47, D-010).

// The gate's record at HEAD.
const gateAt = (w) => JSON.parse(fs.readFileSync(path.join(w.records, `gate-${w.sh(['git', 'rev-parse', 'HEAD'])}.json`), 'utf8'))

test('the gate and the general reviewer\'s brief name a published file the change touches with the glossary unchanged, as a fact', () => {
  const w = world('glossary-gap', { declaration: TABLE })
  builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'crates/pinax-new/src/wire.rs': 'pub struct Wire;\n' })
  const gate = gateAt(w)
  assert.equal(gate.ok, true, `a fact, never a refusal: ${gate.why}`)
  assert.deepEqual(gate.glossary_gap, [{ path: 'crates/pinax-new/src/wire.rs', what: 'contracts', context: 'New things' }])
  const again = w.loop('gate')
  assert.equal(again.status, 0, again.out + again.err)
  assert.match(again.out + again.err, /^ {2}[^\n]*glossary[^\n]*crates\/pinax-new\/src\/wire\.rs \(contracts, New things\)/m)
  assert.equal(w.loop('review', 'brief', 'general').status, 0)
  const said = fs.readFileSync(briefOf(w.records, 'general'), 'utf8')
  assert.match(said, /^- [^\n]*glossary[^\n]*`crates\/pinax-new\/src\/wire\.rs` \(contracts, New things\)/m, 'the general reviewer is told')

  // The same change with the glossary changed beside it: no gap.
  const v = world('glossary-said', { declaration: TABLE })
  builtToGate(v, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'crates/pinax-new/src/wire.rs': 'pub struct Wire;\n', [GLOSSARY]: '# Glossary\n\nThe wire.\n' })
  assert.deepEqual(gateAt(v).glossary_gap, [], 'no gap once the glossary changes')
  assert.equal(v.loop('review', 'brief', 'general').status, 0)
  assert.match(fs.readFileSync(briefOf(v.records, 'general'), 'utf8'), /^- [^\n]*glossary[^\n]*: none/m)
})

test("the glossary gap follows the declaration's table alone, on the diff, and the brief no longer looks for it in a list of paths", () => {
  // The cli's arguments are published language in the checkout, but this table's contexts publish no such path.
  const w = world('glossary-table-only', { declaration: TABLE })
  // A Read line naming a published file is something to read, never a gap.
  w.land({ 'crates/pinax-new/src/wire.rs': 'pub struct Wire;\n' }, 'feat(new): the wire')
  w.sh(['git', 'pull', '-q', '--rebase', 'origin', 'main'])
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, read: [{ path: 'crates/pinax-new/src/wire.rs', why: 'the wire' }] } } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  assert.deepEqual(JSON.parse(brief.out).gaps, [], 'no gap at brief time: the brief reads no list of paths for it')
  builtToGate(w, { 'crates/pinax-cli/src/args.rs': 'pub struct Args;\n' })
  assert.deepEqual(gateAt(w).glossary_gap, [], 'no gap: the table publishes nothing this diff changes')
})

// A table of the declaration whose contexts have crates, ports and published parts, as archcheck derives it.
const READ_TABLE = {
  about: 'Generated by tools/archcheck from docs/design/architecture/architecture.toml.',
  glossary: GLOSSARY,
  contexts: [
    {
      id: 'kernel',
      name: 'Kernel',
      crate: 'crates/pinax-kernel',
      paths: ['crates/pinax-kernel/**'],
      ports: [{ name: 'StoreFiles', defined_in: 'kernel' }],
      published: [{ part: 'files', what: 'store and machine files and their format', paths: ['crates/pinax-kernel/src/store.rs'] }],
    },
    {
      id: 'pages',
      name: 'Pages',
      crate: 'crates/pinax-pages',
      paths: ['crates/pinax-pages/**'],
      ports: [
        { name: 'PageUniverse', defined_in: 'pages' },
        { name: 'StoreFiles', defined_in: 'kernel' },
      ],
      published: [{ part: 'output', what: 'text and --json output outside the contracts', paths: ['crates/pinax-pages/src/query.rs', 'crates/pinax-pages/src/gone.rs'] }],
    },
    {
      id: 'cli',
      name: 'Command line (composition root)',
      crate: 'crates/pinax-cli',
      paths: ['crates/pinax-cli/**'],
      ports: [],
      published: [{ part: 'commands', what: 'commands and flags', paths: ['crates/pinax-cli/src/args.rs'] }],
    },
    { id: 'tooling', name: 'Build and verification', crate: null, paths: ['Cargo.toml', 'scripts/**', '.claude/**'], ports: [], published: [] },
  ],
}
// What origin/main holds for it: a command's module beside a helper module, the glossary, the crates' roots, the
// files declaring their ports, and a published file.
const READ_BASE = {
  'crates/pinax-cli/src/cmd/q.rs': 'pub fn q() {}\n',
  'crates/pinax-cli/src/cmd/json.rs': 'pub fn json() {}\n',
  'crates/pinax-cli/src/cmd/mod.rs': 'pub mod json;\npub mod q;\n',
  [GLOSSARY]: [
    '# Glossary',
    '',
    '### Command-line surface',
    'pinax check [paths] [--strict] · q [--status S] [--json] · links [--to P] [--json] · version [--stamp].',
    '',
    '### Query',
    '`pinax q [--status S] [--json]` lists the pages that pass every filter.',
    '',
    '### Links',
    '`pinax links [--strict]` lints the links; a page reader, as `pinax version` is not.',
    '',
    '### Check',
    'A page that `pinax q --json` would list is checked too.',
    '',
  ].join('\n'),
  'crates/pinax-pages/src/lib.rs': 'pub mod ports;\npub mod query;\n',
  'crates/pinax-pages/src/ports.rs': '/// The pages a store holds.\npub trait PageUniverse {\n    fn pages(&self);\n}\n',
  'crates/pinax-pages/src/query.rs': 'pub fn query() {}\n',
  'crates/pinax-kernel/src/store.rs': '/// A store\'s files.\npub trait StoreFiles {\n    fn read(&self);\n}\n',
}
// Files committed on the branch alone, no epic's: the checkout has them, origin/main does not.
const onBranch = (w, files) => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', 'chore: on the branch alone'])
}
const reading = (name, epic = {}) => {
  const w = world(name, { declaration: READ_TABLE })
  atBase(w, READ_BASE)
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, contexts: ['Pages'], commands: ['q'], read: [{ path: 'Cargo.toml', why: 'the workspace' }], ...epic } } })
  return w
}

test("the brief computes the builder's Read list at origin/main: the commands, the brain.py lines, the Read line, then each context's crate root, ports and published files", () => {
  const w = reading('read-list')
  // The checkout moves past origin/main: the list is read from origin/main all the same.
  onBranch(w, { 'crates/pinax-pages/src/query.rs': 'pub fn on_the_branch_alone() {}\n' })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const said = JSON.parse(brief.out)
  assert.ok(Array.isArray(said.read), `the brief records its Read list: ${Object.keys(said)}`)
  assert.deepEqual(
    said.read.map((r) => r.path),
    [
      'crates/pinax-cli/src/cmd/q.rs',
      GLOSSARY,
      'Cargo.toml',
      'crates/pinax-pages/src/lib.rs',
      'crates/pinax-pages/src/ports.rs',
      'crates/pinax-kernel/src/store.rs',
      'crates/pinax-pages/src/query.rs',
    ],
    "the command's module and glossary text, the Read line's file, then Pages' crate root, the files declaring its ports wherever they are defined, and its published files that exist",
  )
  assert.ok(said.read.every((r) => r.why), `each with why it is read: ${JSON.stringify(said.read)}`)
  assert.ok(!said.read.some((r) => /json\.rs|mod\.rs|gone\.rs/.test(r.path)), 'a helper module is never a command, and a file not there is not given')
  const facts = builderFacts(w, brief)
  assert.match(facts, /^ +1\tpub fn q\(\) \{\}$/m, "the command's module")
  assert.match(facts, /(?<!pinax )q \[--status S\] \[--json\]/, "the verb's entry in the Command-line surface")
  assert.match(facts, /^ +7\t`pinax q \[--status S\] \[--json\]` lists the pages/m, 'the paragraph naming it, with its line number')
  assert.match(facts, /^ +13\tA page that `pinax q --json` would list/m, 'every paragraph naming it')
  assert.doesNotMatch(facts, /lints the links/, 'no paragraph that names another command')
  assert.match(facts, /^ +2\tpub trait PageUniverse \{$/m, 'the file declaring a port of the context')
  assert.match(facts, /^ +2\tpub trait StoreFiles \{$/m, 'and one another context defines')
  assert.match(facts, /^ +1\tpub fn query\(\) \{\}$/m, 'a published file, as origin/main has it')
  assert.doesNotMatch(facts, /on_the_branch_alone/, "never the checkout's text")
  assert.doesNotMatch(facts, /pub fn json\(\)/, 'never a helper module')
})

test('the same epic on the same origin/main gives the same Read list and the same facts', () => {
  const w = reading('read-same')
  const first = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(first.status, 0, first.out + first.err)
  const one = builderFacts(w, first).split('\n').slice(3).join('\n')
  const second = w.loop('brief', 'S1', 'E01', '--json')
  assert.deepEqual(JSON.parse(second.out).read, JSON.parse(first.out).read)
  assert.equal(builderFacts(w, second).split('\n').slice(3).join('\n'), one, 'the facts after their header, byte for byte')
})

test("the brief refuses an epic, as not ready and naming the path, whose Read line names a file origin/main does not hold", () => {
  const w = reading('read-stale', { read: [{ path: 'crates/pinax-pages/src/moved.rs', why: 'where resolution was' }] })
  // The checkout has it; origin/main does not.
  onBranch(w, { 'crates/pinax-pages/src/moved.rs': 'pub fn moved() {}\n' })
  const brief = w.loop('brief', 'S1', 'E01')
  assert.equal(brief.status, 1, brief.out + brief.err)
  assert.match(brief.out + brief.err, /not ready/)
  assert.match(brief.out + brief.err, /crates\/pinax-pages\/src\/moved\.rs/)
  assert.ok(!fs.existsSync(path.join(w.records, 'brief.json')), 'no brief is written')
})

test('a report predicts no triggers, and the tally counts trigger misses only in the reports that predicted some', () => {
  const w = world('no-predicted-triggers', { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) })
  pushEpic(w, { extra: { 'scripts/check.d/more': '#!/bin/sh\n' } })
  assert.equal(w.loop('ci').status, 0)
  assert.equal(w.loop('report', '--status', 'landed').status, 0)
  const r = JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
  assert.equal(r.forecast.risk.predicted.triggers, undefined, `no triggers predicted: ${JSON.stringify(r.forecast.risk.predicted)}`)

  // Two builds whose reports predicted no triggers, their diffs raising one: no miss. Two that predicted one their
  // diffs did not raise: a miss, as before.
  const t = world('no-predicted-misses')
  const DEV = 'the sandbox, the dev commands or CI'
  const LOOPS = "the loop's own scripts"
  const raised = (triggers) => ({ level: triggers.length ? 'medium' : 'low', triggers: triggers.map((x) => ({ trigger: x, level: 'medium' })) })
  for (const [epic, hour, predicted, actual] of [
    ['E201', '10', { level: 'low' }, raised([DEV])],
    ['E202', '11', { level: 'low' }, raised([DEV])],
    ['E203', '12', raised([LOOPS]), raised([])],
    ['E204', '13', raised([LOOPS]), raised([])],
  ]) {
    const each = reportOf(epic, { at: `2026-12-14T${hour}:00:00Z`, start: `2026-12-14T${hour}:00:00Z`, end: `2026-12-14T${hour}:00:00Z` })
    each.forecast = { risk: { predicted, actual } }
    t.report(epic, each)
  }
  const { out } = tallied(t)
  const named = Object.fromEntries((out.misses?.risk || []).map((m) => [m.name, m]))
  assert.ok(!named[DEV], `no miss where nothing was predicted: ${JSON.stringify(out.misses)}`)
  assert.deepEqual(named[LOOPS], { name: LOOPS, over: ['E203', 'E204'], under: [] })
})

test("a published part holding every command module gives only the epic's commands' modules, a hyphenated verb's by its Rust name", () => {
  const cli = { ...READ_TABLE.contexts[2], published: [{ part: 'commands', what: 'commands and flags', paths: ['crates/pinax-cli/src/args.rs', 'crates/pinax-cli/src/cmd/**'] }] }
  const w = world('read-commands', { declaration: { ...READ_TABLE, contexts: [READ_TABLE.contexts[0], READ_TABLE.contexts[1], cli, READ_TABLE.contexts[3]] } })
  atBase(w, { ...READ_BASE, 'crates/pinax-cli/src/cmd/rotate_log.rs': 'pub fn rotate_log() {}\n', 'crates/pinax-cli/src/args.rs': 'pub struct Args;\n', 'crates/pinax-cli/src/main.rs': 'fn main() {}\n' })
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, contexts: ['Command line (composition root)'], commands: ['rotate-log'], read: [] } } })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const paths = JSON.parse(brief.out).read.map((r) => r.path)
  assert.deepEqual(paths, ['crates/pinax-cli/src/cmd/rotate_log.rs', 'crates/pinax-cli/src/main.rs', 'crates/pinax-cli/src/args.rs'], 'the module of `pinax rotate-log`, then the crate root and the published args, never another command module')
})

test('a Read line may name a directory with its trailing slash, and naming the glossary gives it whole', () => {
  const w = reading('read-dir-glossary', { read: [{ path: 'crates/pinax-pages/src/', why: 'the crate' }, { path: GLOSSARY, why: 'the whole language' }] })
  const brief = w.loop('brief', 'S1', 'E01', '--json')
  assert.equal(brief.status, 0, brief.out + brief.err)
  const read = JSON.parse(brief.out).read
  assert.ok(read.some((r) => r.path === 'crates/pinax-pages/src' && r.directory), JSON.stringify(read))
  const glossary = read.find((r) => r.path === GLOSSARY)
  assert.equal(glossary?.why, 'the whole language')
  assert.equal(glossary.glossary, undefined, 'not the excerpt of its commands')
  assert.match(builderFacts(w, brief), /^ +10\t`pinax links \[--strict\]` lints the links/m, 'the whole glossary, a paragraph no command of the epic names included')
})
