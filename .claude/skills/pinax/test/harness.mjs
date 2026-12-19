// The loop's tests' harness, shared by every test file beside it (not a test file itself: red and the check run the
// *.test.mjs files). Each test builds a throwaway clone under the checkout's tmp/loop-test/<its file>/, with a bare
// remote as its origin, the loop committed as origin/main has it (so every step runs as it would here), an epic in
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
  epic) cat "$FAKE_DIR/epic.json"; exit "$(code epic)" ;;
  test)
    shift
    if [[ \${1-} == --junit ]]; then
      if [[ -f $FAKE_DIR/junit.xml ]]; then mkdir -p "$(dirname "$2")"; cp "$FAKE_DIR/junit.xml" "$2"; fi
      shift 2
    fi
    exit "$(code test)" ;;
  check)
    # Given --junit <dir>, the check's JUnit reports and its phases' times: the files in $FAKE_DIR/check-junit/, as its
    # run wrote them.
    if [[ \${2-} == --junit ]]; then mkdir -p "$3"; cp "$FAKE_DIR"/check-junit/* "$3"/ 2>/dev/null; fi
    exit "$(code check)" ;;
  cargo) exit 0 ;;
  *) exit 2 ;;
esac
`
export const FAKE_GH = `#!/usr/bin/env bash
# A stand-in for gh, each call logged in $FAKE_DIR/gh-calls: run list answers $FAKE_DIR/runs-<commit>.json for the commit
# it names when there is one, else $FAKE_DIR/runs.json; run view <id> answers $FAKE_DIR/jobs-<id>.json (no jobs when
# there is none); run rerun and run watch end at once.
echo "$*" >> "$FAKE_DIR/gh-calls"
case "$1 $2" in
  "run list")
    runs=$FAKE_DIR/runs.json
    for a in "$@"; do if [[ -f $FAKE_DIR/runs-$a.json ]]; then runs=$FAKE_DIR/runs-$a.json; fi; done
    cat "$runs" ;;
  "run view") if [[ -f $FAKE_DIR/jobs-$3.json ]]; then cat "$FAKE_DIR/jobs-$3.json"; else echo '{"jobs":[]}'; fi ;;
  "run rerun") exit 0 ;;
  "run watch") exit 0 ;;
  *) exit 2 ;;
esac
`
export const EPIC = `# EP1: An epic

### ST01: A thing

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
export const epicJson = (status = 'open') => ({
  path: 'docs/design/epics/ep01-a.md',
  epic: 'EP1',
  title: 'An epic',
  story:
    status === 'open'
      ? {
          id: 'ST01',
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
    { label: 'AC1', tag: 'test', text: '(ST01) the thing works' },
    { label: 'AC2', tag: 'test', text: '(ST02, ST03) another thing' },
  ],
  ...(status === 'open' ? {} : { not_ready: [`ST01: status is ${status}, not open`] }),
})
export const junit = (cases) =>
  `<?xml version="1.0" encoding="UTF-8"?>\n<testsuites name="nextest-run">\n<testsuite name="pinax-spec::a">\n${cases
    .map(([name, failure]) =>
      failure
        ? `<testcase name="${name}" classname="pinax-spec::a"><failure message="thread panicked" type="test failure with exit code 101">thread '${name}' (1) panicked at tests/tests/a.rs:3:5:\n${failure}</failure></testcase>`
        : `<testcase name="${name}" classname="pinax-spec::a"/>`,
    )
    .join('\n')}\n</testsuite>\n</testsuites>\n`
// A world's environment: its fakes first on PATH, its Claude Code records, git's config only the test identity.
const envOf = (dir) => {
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(LOOP_|PINAX_|GIT_|CLAUDE_)/.test(k)) delete env[k]
  return Object.assign(env, {
    FAKE_DIR: path.join(dir, 'fake'),
    PATH: `${path.join(dir, 'fake', 'bin')}:${process.env.PATH}`,
    CLAUDE_CONFIG_DIR: path.join(dir, 'claude'),
    CLAUDE_CODE_SESSION_ID: 'session-1',
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_AUTHOR_NAME: 'Test',
    GIT_AUTHOR_EMAIL: 'test@example.invalid',
    GIT_COMMITTER_NAME: 'Test',
    GIT_COMMITTER_EMAIL: 'test@example.invalid',
  })
}
const shIn = (env, argv, cwd) => {
  const done = spawnSync(argv[0], argv.slice(1), { cwd, env, encoding: 'utf8' })
  if (done.status !== 0) throw new Error(`${argv.join(' ')} failed: ${done.stderr}`)
  return done.stdout.trim()
}
const writeIn = (work, rel, text, mode) => {
  fs.mkdirSync(path.dirname(path.join(work, rel)), { recursive: true })
  fs.writeFileSync(path.join(work, rel), text, mode ? { mode } : undefined)
}
// A world's start in `dir`: a bare remote, its clone with the loop (config.json and declaration.json as given, else
// the checkout's) and the planted tree pushed as origin/main, the fakes' folder with gh and its first answers.
const start = (dir, { config, declaration, epic }) => {
  const env = envOf(dir)
  const [remote, work, fake] = ['remote.git', 'work', 'fake'].map((n) => path.join(dir, n))
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(fake, 'bin'), { recursive: true })
  fs.writeFileSync(path.join(fake, 'bin', 'gh'), FAKE_GH, { mode: 0o755 })
  shIn(env, ['git', 'init', '-q', '--bare', '-b', 'main', remote], dir)
  shIn(env, ['git', 'clone', '-q', remote, work], dir)
  fs.cpSync(LOOP, path.join(work, '.claude/skills/pinax/loop'), { recursive: true })
  if (config) writeIn(work, '.claude/skills/pinax/loop/config.json', config)
  if (declaration) writeIn(work, '.claude/skills/pinax/loop/declaration.json', declaration)
  writeIn(work, 'scripts/dev', FAKE_DEV, 0o755)
  writeIn(work, 'docs/design/epics/ep01-a.md', epic)
  writeIn(work, 'crates/pinax-kernel/src/lib.rs', 'pub fn kernel() {}\n')
  writeIn(work, 'crates/pinax-cli/src/main.rs', 'fn main() { pinax_kernel::kernel() }\n')
  writeIn(work, 'tests/src/lib.rs', '//! harness\n')
  writeIn(work, 'Cargo.toml', '[workspace]\n')
  writeIn(work, '.gitignore', 'tmp/\n')
  shIn(env, ['git', 'add', '.'], work)
  shIn(env, ['git', 'commit', '-q', '-m', 'chore: the start'], work)
  shIn(env, ['git', 'push', '-q', 'origin', 'main'], work)
  writeIn(fake, 'epic.json', JSON.stringify(epicJson()))
  // The full check's loop.xml, empty, as a check that ran the loop's tests writes it: a test of a check that ran none
  // removes it.
  writeIn(fake, 'check-junit/loop.xml', '<?xml version="1.0" encoding="utf-8"?>\n<testsuites>\n</testsuites>\n')
  writeIn(fake, 'runs.json', JSON.stringify([{ databaseId: 7, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/7' }]))
}
// Each distinct start is built once per test file's process, as a template under BASE/.templates/, and each world is a
// copy of it: a start's git processes run once, a copy runs none. The copy is the test's own; the template's files
// that name its folder (the clone's origin) are found once and rewritten in each copy to name the world's. Git finds
// the copied index's stat data stale and checks the files' contents, as for any copied checkout.
const templates = new Map()
// A world: the clone, its remote, the fakes' folder and Claude Code's records, each test's own.
// A config tweak, given, edits the loop's config.json before it is committed as origin/main has it; a declaration,
// given, is the loop's table of the architecture declaration (declaration.json, which archcheck derives), committed
// with it in place of the checkout's.
// An epic, given, is the planted epic's text in place of EPIC, as the base has it.
export const world = (name, { config: tweak, declaration, epic = EPIC } = {}) => {
  const dir = path.join(BASE, name)
  const [remote, work, fake, claude] = ['remote.git', 'work', 'fake', 'claude'].map((n) => path.join(dir, n))
  const cfg = tweak && JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  if (tweak) tweak(cfg)
  const begin = { config: cfg && JSON.stringify(cfg, null, 2), declaration: declaration && JSON.stringify(declaration, null, 2), epic }
  const key = JSON.stringify(begin)
  if (!templates.has(key)) {
    const at = path.join(BASE, '.templates', String(templates.size))
    start(at, begin)
    const files = fs.readdirSync(at, { recursive: true, withFileTypes: true }).filter((e) => e.isFile() && !/[\\/]objects$|[\\/]objects[\\/]/.test(e.parentPath))
    templates.set(key, { at, naming: files.map((e) => path.join(e.parentPath, e.name)).filter((f) => fs.readFileSync(f).includes(at + path.sep)).map((f) => path.relative(at, f)) })
  }
  const { at, naming } = templates.get(key)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.cpSync(at, dir, { recursive: true })
  for (const f of naming.map((rel) => path.join(dir, rel))) fs.writeFileSync(f, fs.readFileSync(f, 'utf8').replaceAll(at + path.sep, dir + path.sep))
  const env = envOf(dir)
  const sh = (argv, cwd = work) => shIn(env, argv, cwd)
  const write = (rel, text, mode) => writeIn(work, rel, text, mode)
  const answers = (files) => {
    for (const [file, text] of Object.entries(files)) fs.writeFileSync(path.join(fake, file), typeof text === 'string' ? text : JSON.stringify(text))
  }
  const loop = (...args) => {
    const done = spawnSync(process.execPath, [path.join(work, '.claude/skills/pinax/loop/loop.mjs'), ...args], { cwd: work, env, encoding: 'utf8' })
    return { status: done.status, out: done.stdout, err: done.stderr, pid: done.pid }
  }
  const commit = (files, subject) => {
    for (const [rel, text] of Object.entries(files)) write(rel, text)
    sh(['git', 'add', ...Object.keys(files)])
    sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.', '-m', 'Story: ST01'])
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
  const report = (story, data) => {
    fs.mkdirSync(path.join(work, 'tmp', 'loop', story), { recursive: true })
    fs.writeFileSync(path.join(work, 'tmp', 'loop', story, 'report.json'), JSON.stringify(data))
  }
  const records = path.join(work, 'tmp', 'loop', 'ST01')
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
export const reportOf = (story, { status = 'landed', size = 'S', dollars = 10, start, end, at }) => ({
  story,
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
// A story taken through its build to the base: brief, tests, red, code, gate, an empty review, ready, push (unless
// told to stop at ready).
export const pushStory = (w, { push = true, extra = {} } = {}) => {
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done'), ...extra }, 'feat(new): the thing')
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
// The judge's world: builds placed as reports, loop changes landed on the base as stories push them, each commit with
// its Story: trailer (and a fix's Fixes-story:), from a clone of its own; `old`, the trailers written before D-012
// (Epic:, Fixes-epic:), as history keeps them.
export const landChange = (w, story, file = '.claude/skills/pinax/skills/retro/SKILL.md', { fixes = null, commits = 1, also = {}, old = false } = {}) => {
  const dir = path.dirname(w.work)
  const other = path.join(dir, `land-${story}`)
  w.sh(['git', 'clone', '-q', w.remote, other], dir)
  const made = []
  for (let i = 0; i < commits; i++) {
    const rel = commits > 1 ? file.replace(/(\.[A-Za-z]+)$/, `-${i}$1`) : file
    fs.mkdirSync(path.dirname(path.join(other, rel)), { recursive: true })
    fs.writeFileSync(path.join(other, rel), `changed by ${story}, part ${i}\n`)
    for (const [extra, text] of Object.entries(i ? {} : also)) {
      fs.mkdirSync(path.dirname(path.join(other, extra)), { recursive: true })
      fs.writeFileSync(path.join(other, extra), text)
    }
    w.sh(['git', 'add', rel, ...(i ? [] : Object.keys(also))], other)
    w.sh(['git', 'commit', '-q', '-m', `fix(x): a change by ${story}`, '-m', 'Why.', '-m', old ? `Epic: ${story}${fixes ? `\nFixes-epic: ${fixes}` : ''}` : `Story: ${story}${fixes ? `\nFixes-story: ${fixes}` : ''}`], other)
    made.push(w.sh(['git', 'rev-parse', 'HEAD'], other))
  }
  w.sh(['git', 'push', '-q', 'origin', 'main'], other)
  w.sh(['git', 'fetch', '-q', 'origin'])
  return { first: made[0], head: made[made.length - 1] }
}
// A landed build as its report has it: the loop its brief ran on, its cost and time, its findings by severity and the
// CI runs red on its pushed head (none known when null); given, the risk it declared, its findings by reviewer kind and
// its builder's reading before its first write;
// `old`, its report as the loop wrote it before D-012 (its story an E id under `epic`, its epic an S id under `story`).
export const build = (w, story, at, ranOn, { size = 'M', dollars = 12, minutes = 60, severities = {}, ciRed = 0, risk = null, byKind = null, old = false, reading = null } = {}) => {
  const r = reportOf(story, { size, dollars, at, start: at, end: at })
  r.usage.minutes = minutes
  // The builder's reading before its first write, as its report recorded it (ST72); none for a report from before.
  if (reading) r.reading = reading
  r.ran_on = ranOn
  const n = Object.values(severities).reduce((a, b) => a + b, 0)
  r.review = { findings: n, fixed: n, rejected: 0, severities, ...(byKind ? { by_kind: byKind } : {}) }
  if (risk) r.forecast = { risk: { predicted: { level: risk, declared: risk, reason: 'as declared' } } }
  if (ciRed !== null) r.ci = { red: ciRed }
  if (old) {
    const { story: id, ...rest } = r
    w.report(story, { epic: id, story: 'S1', ...rest })
  } else w.report(story, r)
}
export const series = (w, day, n, ranOn, opts = {}, first = 0) => {
  const stories = []
  for (let i = first; i < first + n; i++) {
    const story = `${opts.old ? 'E' : 'ST'}${day}${String(i).padStart(2, '0')}`
    build(w, story, `2026-12-${day}T${String(i).padStart(2, '0')}:00:00Z`, ranOn, opts)
    stories.push(story)
  }
  return stories
}
export const tallied = (w) => {
  const json = w.loop('tally', '--json')
  assert.equal(json.status, 0, json.err)
  const text = w.loop('tally')
  assert.equal(text.status, 0, text.err)
  return { out: JSON.parse(json.out), text: text.out }
}
export const changeOf = (out, story) => {
  const found = (out.changes || []).filter((c) => c.stories.includes(story))
  assert.equal(found.length, 1, `one loop change of ${story}: ${JSON.stringify(out.changes)}`)
  return found[0]
}
export const lineOf = (text, ...words) => {
  const found = text.split('\n').find((l) => words.every((x) => l.includes(x)))
  assert.ok(found, `a line holding ${words.join(', ')}: ${text}`)
  return found
}
export const LOW = '**Risk**: low: it adds one function and publishes nothing'
export const declaring = (risk, size = '**Size**: S: one small behaviour in one crate') =>
  EPIC.replace(LOW, risk).replace('**Size**: S: one small behaviour in one crate', size)
// A story of the planted epic built to its gate, its code in `code` (with its epic marked done).
export const builtToGate = (w, code = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, epic = EPIC) => {
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  if (nextOf(w).step === 'review-tests') reviewBy(w, w.records, 'tests', 't1')
  w.commit({ ...code, 'docs/design/epics/ep01-a.md': epic.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  assert.equal(w.loop('gate').status, 0)
}
// A file of `n` numbered lines of 40 bytes each, so 1,000 of them pass the 32 KB a file is given whole.
// A Rust file of `n` lines of 40 bytes each (a one-letter tag), every one a public function named by its tag and number: each a public
// item an outline gives by its line.
export const pubFns = (n, tag = 'f') => Array.from({ length: n }, (_, i) => `pub fn ${tag}_${String(i + 1).padStart(5, '0')}() {} //${'.'.repeat(39 - tag.length - 21)}`).join('\n') + '\n'
export const bulk = (n, tag = 'x') => Array.from({ length: n }, (_, i) => `${tag} ${String(i + 1).padStart(5, '0')} ${'.'.repeat(39 - tag.length - 7)}`).join('\n') + '\n'
// The planted epic with its story's line citing brain's behaviour and a Read line naming `read`, and the epic reader's
// answer to match.
export const portingEpic = (read, ports = "Brain's behaviour (brain.py lines): 2–4, 7 (one line, `[1]` as D-001 has it), 8.5.") =>
  EPIC.replace('What the thing does.', `What the thing does.\n\n${ports}`).replace(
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
// A world whose story ports brain.py lines and names `read` on its Read line, in the context Kernel; `texts`, given,
// are files origin/main holds.
export const porting = (name, read, { brain = 'brain/brain.py', ports, texts = {} } = {}) => {
  const w = world(name, { epic: portingEpic(read, ports), config: (c) => { c.facts = { ...(c.facts || {}), reference: path.join(BASE, name, brain) } } })
  if (Object.keys(texts).length) atBase(w, texts)
  const said = epicJson()
  said.story.read = read.map((p) => ({ path: p, why: 'worth reading' }))
  w.answers({ 'epic.json': said })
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
// ST63: each build counted as it ran. A request of a role as Claude Code records it: its model, and the effort it ran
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
export const reading = (name, story = {}) => {
  const w = world(name, { declaration: READ_TABLE })
  atBase(w, READ_BASE)
  w.answers({ 'epic.json': { ...epicJson(), story: { ...epicJson().story, contexts: ['Pages'], commands: ['q'], read: [{ path: 'Cargo.toml', why: 'the workspace' }], ...story } } })
  return w
}
// The planted epic as the specs were written before D-012: a story (S1) holding its epic (E01), under
// docs/design/stories/.
export const OLD_STORY = EPIC.replace('# EP1: An epic', '# S1: A story').replace('### ST01: A thing', '### E01: A thing')
export const OLD_STORY_PATH = 'docs/design/stories/s01-a.md'
