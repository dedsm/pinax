// The loop's tests' harness, shared by every test file beside it (not a test file itself: red and the check run the
// *.test.mjs files). Each test builds a throwaway clone under the checkout's tmp/loop-test/<its file>/, with a bare
// remote as its origin, the loop committed as origin/main has it (so every step runs as it would here), a story in
// Pinax's shape, a stand-in for scripts/dev and for gh whose answers are files in the test's own folder, and Claude
// Code's records in a folder of its own (CLAUDE_CONFIG_DIR). Nothing reaches the network, a real store, a real GnuPG
// agent or the user's git config.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

export const HERE = path.dirname(fileURLToPath(import.meta.url))
export const CHECKOUT = path.resolve(HERE, '../../../..')
export const LOOP = path.join(CHECKOUT, '.claude/skills/pinax/loop')
// Each test file's clones apart from every other's, so the check runs the files at once (P34): node --test runs each
// file in a process of its own, the file its first argument.
export const BASE = path.join(CHECKOUT, 'tmp', 'loop-test', path.basename(process.argv[1] || 'loop', '.test.mjs'))
export const FAKE_DEV = `#!/usr/bin/env bash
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
  check)
    # Given --junit <dir>, the check's JUnit reports: the files in $FAKE_DIR/check-junit/, as its run wrote them.
    if [[ \${2-} == --junit ]]; then mkdir -p "$3"; cp "$FAKE_DIR"/check-junit/*.xml "$3"/ 2>/dev/null; fi
    exit "$(code check)" ;;
  cargo) exit 0 ;;
  *) exit 2 ;;
esac
`
export const FAKE_GH = `#!/usr/bin/env bash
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
export const STORY = `# S1: A story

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
export const RERATING = { size: 'S', size_reason: 'one function in one crate, as predicted', risk: 'low', risk_reason: 'nothing it changes is relied on yet' }
export const storyJson = (status = 'open') => ({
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
export const junit = (cases) =>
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
export const world = (name, { config: tweak, declaration, story = STORY } = {}) => {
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
export const request = (id, at, usage, content = [{ type: 'text', text: 'ok' }]) => ({
  type: 'assistant',
  timestamp: at,
  message: { id, role: 'assistant', model: 'claude-opus-5-5', content, usage },
})
export const toolResult = (id, at, text) => ({ type: 'user', timestamp: at, message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: id, content: text }] } })
// A request's usage, its cache writes all at the 1-hour rate, as the builder's are.
export const usage = (cacheRead, output, cacheWrite) => ({
  input_tokens: 10,
  output_tokens: output,
  cache_read_input_tokens: cacheRead,
  cache_creation_input_tokens: cacheWrite,
  cache_creation: { ephemeral_1h_input_tokens: cacheWrite, ephemeral_5m_input_tokens: 0 },
})
// A build's three requests: one that only reads a file (2,000 characters back), one that runs the tests, one that ends
// the turn after a wait of 400 s; 1,600 tokens of cache writes, all at the 1-hour rate.
export const buildLines = (at) => [
  request('m1', at(0), usage(200000, 400, 1000), [{ type: 'tool_use', id: 't1', name: 'Read', input: { file_path: 'crates/x.rs' } }]),
  toolResult('t1', at(1), 'x'.repeat(2000)),
  request('m2', at(60), usage(300000, 100, 500), [{ type: 'tool_use', id: 't2', name: 'Bash', input: { command: 'scripts/dev test tests/tests/a.rs' } }]),
  toolResult('t2', at(61), 'ok'),
  request('m3', at(460), usage(310000, 50, 100)),
]
// A run's report as `report` writes it: its builder's usage and its one agent, the session.
export const reportOf = (epic, { status = 'landed', size = 'S', dollars = 10, start, end, at }) => ({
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
export const RED = junit([['works', 'assertion `left == right` failed']])
// node --test's JUnit report: a test case, no suite around it, its failure's cause written out.
export const nodeJunit = (name, cause) =>
  `<?xml version="1.0" encoding="utf-8"?>\n<testsuites>\n<testcase name="${name}" classname="test" file="/x/.claude/skills/pinax/test/x.test.mjs" failure="m"><failure type="testCodeFailure" message="m">[Error [ERR_TEST_FAILURE]: m] {\n  code: 'ERR_TEST_FAILURE',\n  failureType: 'testCodeFailure',\n  cause: ${cause}: m\n}</failure></testcase>\n</testsuites>\n`
// A table of the architecture declaration, as archcheck derives it: the glossary, and each context's id, name, paths
// and published parts.
export const GLOSSARY = 'docs/design/architecture/glossary.md'
export const TABLE = {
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
// An epic taken through its build to the base: brief, tests, red, code, gate, an empty review, ready, push (unless
// told to stop at ready).
export const pushEpic = (w, { push = true, extra = {} } = {}) => {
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
// A reviewer's brief of a kind, as `review brief` wrote it in a records folder: its file.
export const briefOf = (dir, kind) => {
  const name = fs.readdirSync(dir).filter((n) => new RegExp(`^review-brief-${kind}-[0-9a-f]{12}\\.md$`).test(n)).sort((a, b) => fs.statSync(path.join(dir, a)).mtimeMs - fs.statSync(path.join(dir, b)).mtimeMs).pop()
  assert.ok(name, `a ${kind} brief in ${dir}`)
  return path.join(dir, name)
}
// A reviewer briefed, started and recorded: the brief written, the reviewer's transcript, its findings read.
export const reviewBy = (w, dir, kind, id, findings = []) => {
  const made = w.loop('review', 'brief', kind)
  assert.equal(made.status, 0, made.out + made.err)
  w.reviewer(id, briefOf(dir, kind), findings)
  const recorded = w.loop('review', 'record', kind, id)
  assert.equal(recorded.status, 0, recorded.out + recorded.err)
}
export const nextOf = (w, ...args) => JSON.parse(w.loop('next', ...args, '--json').out)
export const specDir = (w) => path.join(w.work, 'tmp', 'loop', fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-')))
export const LOOP_FILE = (name) => `.claude/skills/pinax/loop/${name}`
// The retro's proposer, an agent of this session whose last message ends with its proposals: its id.
export const proposer = (w, id, proposals) => {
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
export const assessed = (title, files, extra = {}) => ({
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
export const proposalsOf = (w) => {
  const file = path.join(w.work, 'docs/design/proposals.json')
  return fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')).proposals : null
}
// The judge's world: builds placed as reports, loop changes landed on the base as epics push them, each commit with
// its Epic: trailer (and a fix's Fixes-epic:), from a clone of its own.
export const landChange = (w, epic, file = '.claude/skills/pinax/skills/retro/SKILL.md', { fixes = null, commits = 1, also = {} } = {}) => {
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
// CI runs red on its pushed head (none known when null); given, the risk it declared and its findings by reviewer kind.
export const build = (w, epic, at, ranOn, { size = 'M', dollars = 12, minutes = 60, severities = {}, ciRed = 0, risk = null, byKind = null } = {}) => {
  const r = reportOf(epic, { size, dollars, at, start: at, end: at })
  r.usage.minutes = minutes
  r.ran_on = ranOn
  const n = Object.values(severities).reduce((a, b) => a + b, 0)
  r.review = { findings: n, fixed: n, rejected: 0, severities, ...(byKind ? { by_kind: byKind } : {}) }
  if (risk) r.forecast = { risk: { predicted: { level: risk, declared: risk, reason: 'as declared' } } }
  if (ciRed !== null) r.ci = { red: ciRed }
  w.report(epic, r)
}
export const series = (w, day, n, ranOn, opts = {}, first = 0) => {
  const epics = []
  for (let i = first; i < first + n; i++) {
    const epic = `E${day}${String(i).padStart(2, '0')}`
    build(w, epic, `2026-12-${day}T${String(i).padStart(2, '0')}:00:00Z`, ranOn, opts)
    epics.push(epic)
  }
  return epics
}
export const tallied = (w) => {
  const json = w.loop('tally', '--json')
  assert.equal(json.status, 0, json.err)
  const text = w.loop('tally')
  assert.equal(text.status, 0, text.err)
  return { out: JSON.parse(json.out), text: text.out }
}
export const changeOf = (out, epic) => {
  const found = (out.changes || []).filter((c) => c.epics.includes(epic))
  assert.equal(found.length, 1, `one loop change of ${epic}: ${JSON.stringify(out.changes)}`)
  return found[0]
}
export const lineOf = (text, ...words) => {
  const found = text.split('\n').find((l) => words.every((x) => l.includes(x)))
  assert.ok(found, `a line holding ${words.join(', ')}: ${text}`)
  return found
}
export const LOW = '**Risk**: low: it adds one function and publishes nothing'
export const declaring = (risk, size = '**Size**: S: one small behaviour in one crate') =>
  STORY.replace(LOW, risk).replace('**Size**: S: one small behaviour in one crate', size)
// An epic of the planted story built to its gate, its code in `code` (with its story marked done).
export const builtToGate = (w, code = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, story = STORY) => {
  assert.equal(w.loop('brief', 'S1', 'E01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  if (nextOf(w).step === 'review-tests') reviewBy(w, w.records, 'tests', 't1')
  w.commit({ ...code, 'docs/design/stories/s01-a.md': story.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
}
// A file of `n` numbered lines of 40 bytes each, so 1,000 of them pass the 32 KB a file is given whole.
export const bulk = (n, tag = 'x') => Array.from({ length: n }, (_, i) => `${tag} ${String(i + 1).padStart(5, '0')} ${'.'.repeat(39 - tag.length - 7)}`).join('\n') + '\n'
// The planted story with its epic's Ports line and a Read line naming `read`, and the story reader's answer to match.
export const portingStory = (read, ports = 'Ports (brain.py lines): 2–4, 7 (one line, `[1]` as D-001 has it), 8.5.') =>
  STORY.replace('What the thing does.', `What the thing does.\n\n${ports}`).replace(
    /- \*\*Contexts\*\*: Kernel\n$/,
    `- **Contexts**: Kernel\n- **Read**: ${read.map((f) => `\`${f}\` — worth reading`).join('; ')}\n`,
  )
// Files committed and pushed, so origin/main holds them.
export const atBase = (w, files, subject = 'chore: files the base holds') => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', subject])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
}
// A world whose epic ports brain.py lines and names `read` on its Read line, in the context Kernel; `texts`, given,
// are files origin/main holds.
export const porting = (name, read, { brain = 'brain/brain.py', ports, texts = {} } = {}) => {
  const w = world(name, { story: portingStory(read, ports), config: (c) => { c.facts = { ...(c.facts || {}), reference: path.join(BASE, name, brain) } } })
  if (Object.keys(texts).length) atBase(w, texts)
  const said = storyJson()
  said.epic.read = read.map((p) => ({ path: p, why: 'worth reading' }))
  w.answers({ 'story.json': said })
  return w
}
export const builderFacts = (w, brief) => {
  const data = JSON.parse(brief.out)
  assert.ok(data.facts, `the brief names its facts file: ${brief.out}`)
  assert.match(brief.err, new RegExp(`^facts: ${data.facts.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\b.*read it before any other file`, 'm'))
  return fs.readFileSync(path.resolve(w.work, data.facts), 'utf8')
}
// The reviewer's brief of a kind, its text.
export const briefText = (dir, kind) => fs.readFileSync(briefOf(dir, kind), 'utf8')
// E63: each build counted as it ran. A request of a role as Claude Code records it: its model, and the effort it ran
// at on its line.
export const ranLine = (id, at, model, effort) => ({
  type: 'assistant',
  timestamp: at,
  ...(effort ? { effort } : {}),
  message: { id, role: 'assistant', model, content: [{ type: 'text', text: 'ok' }], usage: usage(1000, 10, 10) },
})
// A table of the declaration whose contexts have crates, ports and published parts, as archcheck derives it.
export const READ_TABLE = {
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
export const READ_BASE = {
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
export const reading = (name, epic = {}) => {
  const w = world(name, { declaration: READ_TABLE })
  atBase(w, READ_BASE)
  w.answers({ 'story.json': { ...storyJson(), epic: { ...storyJson().epic, contexts: ['Pages'], commands: ['q'], read: [{ path: 'Cargo.toml', why: 'the workspace' }], ...epic } } })
  return w
}
