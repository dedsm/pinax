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
# A stand-in for gh: run list answers $FAKE_DIR/runs.json; run watch ends at once.
case "$1 $2" in
  "run list") cat "$FAKE_DIR/runs.json" ;;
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
const world = (name) => {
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
  const records = path.join(work, 'tmp', 'loop', 'E01')
  return { work, remote, fake, sh, loop, commit, answers, reviewer, records, write }
}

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
  assert.match(red.out, /none failed on an assertion/)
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
