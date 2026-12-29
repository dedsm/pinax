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
import { FAKE_CLAUDE, answering } from './harness-claude.mjs'
import { FAKE_DEV, LOGGING_GIT } from './harness-fakes.mjs'
import { copyOf, namingOf, sharedSnapshot } from './harness-snapshot.mjs'
import { FAKE_GH } from './harness-ci.mjs'
import { LOOP_LONG } from './harness-long.mjs'

export const HERE = path.dirname(fileURLToPath(import.meta.url))
export const CHECKOUT = path.resolve(HERE, '../../../..')
export const LOOP = path.join(CHECKOUT, '.claude/skills/pinax/loop')
// Each test file's clones apart from every other's, so the check runs the files at once (P34): node --test runs each
// file in a process of its own, the file its first argument.
export const BASE = path.join(CHECKOUT, 'tmp', 'loop-test', path.basename(process.argv[1] || 'loop', '.test.mjs'))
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
// What a general reviewer's answer always holds beside its findings: its re-rating of the size and the risk from the
// code, each with its reason, and its word that the change adds nothing of our own a tool does.
export const RERATING = { size: 'S', size_reason: 'one function in one crate, as predicted', risk: 'low', risk_reason: 'nothing it changes is relied on yet', own: [] }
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
          size_reason: 'one small behaviour in one crate',
          risk: 'low',
          risk_reason: 'it adds one function and publishes nothing',
          status,
          depends_on: [],
          open_decisions: 'none',
          done_when: '`scripts/dev test tests/tests/a.rs && scripts/dev check`',
          done_commands: ['scripts/dev test tests/tests/a.rs', 'scripts/dev check'],
          contexts: ['Kernel'],
          commands: [],
          refactor: null,
          section: { start: 3, end: EPIC.trimEnd().split('\n').length },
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
// A world's environment: its fakes first on PATH, its Claude Code records, git's config only the test identity. Its
// steps run the branch's own loop (PINAX_LOOP=branch), which the world's clone holds as origin/main holds it, unless the
// world is one of the named set that proves a step runs origin/main's copy (`copy`): the copy is proven there and paid
// for there alone.
const envOf = (dir, { copy = false } = {}) => {
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(LOOP_|PINAX_|GIT_|CLAUDE_|SKIP_)/.test(k) || k === 'CLAUDECODE') delete env[k]
  if (!copy) env.PINAX_LOOP = 'branch'
  return Object.assign(env, {
    FAKE_DIR: path.join(dir, 'fake'),
    PATH: `${path.join(dir, 'fake', 'bin')}:${process.env.PATH}`,
    // A home of the world's own: what a machine keeps for the loop under it never reaches the real one.
    HOME: path.join(dir, 'home'),
    XDG_STATE_HOME: path.join(dir, 'home', '.local', 'state'),
    CLAUDE_CONFIG_DIR: path.join(dir, 'claude'),
    CLAUDE_CODE_SESSION_ID: 'session-1',
    // The machine's account, as its shell has it and as the stand-in for `id` says: never that of whoever runs the tests.
    USER: 'quillon',
    LOGNAME: 'quillon',
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    // A name no record of the loop's holds: every word of the git identity's is cleaned from what the loop writes.
    GIT_AUTHOR_NAME: 'Quillon Harness',
    GIT_AUTHOR_EMAIL: 'test@example.invalid',
    GIT_COMMITTER_NAME: 'Quillon Harness',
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
const start = (dir, { config, declaration, epic, story }) => {
  const env = envOf(dir)
  const [remote, work, fake] = ['remote.git', 'work', 'fake'].map((n) => path.join(dir, n))
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(fake, 'bin'), { recursive: true })
  fs.mkdirSync(path.join(dir, 'home'), { recursive: true })
  fs.writeFileSync(path.join(fake, 'bin', 'gh'), FAKE_GH, { mode: 0o755 })
  fs.writeFileSync(path.join(fake, 'bin', 'id'), '#!/bin/sh\ncat "$FAKE_DIR/account"\n', { mode: 0o755 })
  fs.writeFileSync(path.join(fake, 'account'), 'quillon\n')
  fs.writeFileSync(path.join(fake, 'bin', 'claude'), FAKE_CLAUDE, { mode: 0o755 })
  fs.writeFileSync(path.join(fake, 'remote'), remote)
  shIn(env, ['git', 'init', '-q', '--bare', '-b', 'main', remote], dir)
  shIn(env, ['git', 'clone', '-q', remote, work], dir)
  fs.cpSync(LOOP, path.join(work, '.claude/skills/pinax/loop'), { recursive: true })
  if (config) writeIn(work, '.claude/skills/pinax/loop/config.json', config)
  if (declaration) writeIn(work, '.claude/skills/pinax/loop/declaration.json', declaration)
  writeIn(work, 'scripts/dev', FAKE_DEV, 0o755)
  // The agent the loop starts its reviewers as, whose definition names their tools and effort.
  writeIn(work, '.claude/agents/pinax-reader.md', fs.readFileSync(path.join(CHECKOUT, '.claude/agents/pinax-reader.md'), 'utf8'))
  writeIn(work, 'docs/design/epics/ep01-a.md', epic)
  writeIn(work, 'crates/pinax-kernel/src/lib.rs', 'pub fn kernel() {}\n')
  writeIn(work, 'crates/pinax-cli/src/main.rs', 'fn main() { pinax_kernel::kernel() }\n')
  writeIn(work, 'tests/src/lib.rs', '//! harness\n')
  writeIn(work, 'Cargo.toml', '[workspace]\n')
  writeIn(work, '.gitignore', 'tmp/\n')
  shIn(env, ['git', 'add', '.'], work)
  shIn(env, ['git', 'commit', '-q', '-m', 'chore: the start'], work)
  shIn(env, ['git', 'push', '-q', 'origin', 'main'], work)
  const said = epicJson()
  writeIn(fake, 'epic.json', JSON.stringify({ ...said, story: { ...said.story, ...story } }))
  // The check's loop.xml, as one that ran the loop's tests writes it.
  writeIn(fake, 'check-junit/loop.xml', '<?xml version="1.0" encoding="utf-8"?>\n<testsuites>\n</testsuites>\n')
  writeIn(fake, 'runs.json', JSON.stringify([{ databaseId: 7, name: 'CI', status: 'completed', conclusion: 'success', url: 'https://ci/7' }]))
}
// Each distinct start is built once per test file's process, as a template under BASE/.templates/, and each world is a
// copy of it: a start's git processes run once, a copy none. The template's files that name its folder (the clone's
// origin, the fake gh's remote) are found once and rewritten in each copy to name the world's.
const templates = new Map()
// The stages a world can start at, each the steps a test would otherwise replay to reach it: built once per test file's
// process and options, as a snapshot under BASE/.snapshots/, and each world at that stage a copy of it.
// Each is built from the one before it (`after`), so a step runs once for every stage past it.
const STAGES = {
  proven: { build: (w) => builtToRed(w) },
  tested: { after: 'proven', build: (w) => reviewBy(w, w.records, 'tests', 't1') },
  gated: { after: 'tested', build: (w, code) => builtToGate(w, code) },
  ready: { after: 'gated', build: (w) => pushStory(w, { push: false }) },
  pushed: { after: 'ready', build: (w) => assert.equal(w.loop('push').status, 0) },
  landed: { after: 'pushed', build: (w) => landStory(w) },
}
const snapshots = new Map()
// A world: the clone, its remote, the fakes' folder and Claude Code's records, each test's own.
// A config tweak, given, edits the loop's config.json before it is committed as origin/main has it; a declaration,
// given, is the loop's table of the architecture declaration (declaration.json, which archcheck derives), committed
// with it in place of the checkout's.
// An epic, given, is the planted epic's text in place of EPIC, as the base has it; a story, given, is laid over the
// reader's answer for its story (epicJson's), its fields as the epic reader gives them: the loop reads no Markdown.
// `at`, given, starts the world at a stage of STAGES; `copy` runs its steps as origin/main's copy (the named set that
// proves it); `base` gives files origin/main holds before a stage's story, and `code` those its story builds, worlds that give the same sharing one snapshot; `gitLog` logs every git call its steps make, each step's in `w.gitCalls`.
export const world = (name, { config: tweak, declaration, epic = EPIC, story, at: stage, base, code, copy = false, gitLog = false } = {}) => {
  const dir = path.join(BASE, name)
  const [remote, work, fake, claude] = ['remote.git', 'work', 'fake', 'claude'].map((n) => path.join(dir, n))
  const cfg = tweak && JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  if (tweak) tweak(cfg)
  const begin = { config: cfg && JSON.stringify(cfg, null, 2), declaration: declaration && JSON.stringify(declaration, null, 2), epic, story }
  const key = JSON.stringify(begin)
  if (stage) {
    const staged = JSON.stringify([stage, copy, key, base, code])
    if (!snapshots.has(staged)) snapshots.set(staged, sharedSnapshot(BASE, { loop: LOOP, harness: HERE, files: [path.join(CHECKOUT, '.claude/agents/pinax-reader.md')] }, staged, (rel) => {
      const { after, build } = STAGES[stage]
      const w = world(rel, { config: tweak, declaration, epic, story, copy, ...(after && { at: after, base, ...(!['proven', 'tested'].includes(after) && { code }) }) })
      if (base && !after) atBase(w, base)
      build(w, code)
    }))
    copyOf(snapshots.get(staged), dir)
  } else {
    if (!templates.has(key)) {
      const at = path.join(BASE, '.templates', String(templates.size))
      start(at, begin)
      templates.set(key, { at, naming: namingOf(at) })
    }
    copyOf(templates.get(key), dir)
  }
  if (gitLog) fs.writeFileSync(path.join(fake, 'bin', 'git'), LOGGING_GIT, { mode: 0o755 })
  const gitCalls = []
  const env = envOf(dir, { copy })
  const sh = (argv, cwd = work) => shIn(env, argv, cwd)
  const write = (rel, text, mode) => writeIn(work, rel, text, mode)
  const answers = (files) => {
    for (const [file, text] of Object.entries(files)) fs.writeFileSync(path.join(fake, file), typeof text === 'string' ? text : JSON.stringify(text))
  }
  // Each step a test runs is noted where LOOP_TEST_STEPS names, when it does: scripts/check.d/loop records the steps each
  // test file ran.
  const loop = (...args) => {
    if (process.env.LOOP_TEST_STEPS && args[0]) fs.appendFileSync(process.env.LOOP_TEST_STEPS, `${args[0]}\n`)
    const log = path.join(fake, 'git-calls')
    if (gitLog) fs.rmSync(log, { force: true })
    const done = spawnSync(process.execPath, [path.join(work, '.claude/skills/pinax/loop/loop.mjs'), ...args], { cwd: work, env, encoding: 'utf8' })
    if (gitLog) {
      const calls = fs.existsSync(log) ? fs.readFileSync(log, 'utf8').split('\n').filter(Boolean).map((l) => l.split('\t')) : []
      gitCalls.push({ step: args.join(' '), calls: calls.filter(([pid]) => Number(pid) === done.pid).map(([, input, argv]) => ({ input, argv })) })
    }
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
    reviewerSaying(id, briefFile, `Checked.\n\`\`\`json\n${JSON.stringify({ findings, ...(rerating || {}) })}\n\`\`\``)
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
  return { stage, work, remote, fake, env, sh, loop, commit, answers, reviewer, reviewerSaying, records, write, transcript, report, land, gitCalls }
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
// The day the config's prices were read, which a report written today names.
const PRICED = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')).prices.read
// A run's report as `report` writes it: its builder's usage and its one agent, the session.
export const reportOf = (story, { status = 'landed', size = 'S', dollars = 10, start, end, at }) => ({
  story,
  kind: String(story).startsWith('spec-') ? 'specs' : 'feat',
  status,
  head: null,
  at,
  span: { start, end, nested: [] },
  session: 'session-1',
  size: { declared: size, code: 10, tests: 10 },
  review: { findings: 0 },
  usage: {
    dollars,
    prices: PRICED,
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
export const RED = junit([['ac1_works', 'assertion `left == right` failed']])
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
    // The context the config's trial of two models sets aside.
    { id: 'tooling', name: 'Build and verification', crate: null, paths: ['scripts/**'], ports: [], published: [] },
  ],
}
// A story through its build: brief, tests, red, code, gate, empty reviews and closing read, push (unless told not to).
export const pushStory = (w, { push = true, extra = {} } = {}) => {
  if (w.stage !== 'gated') builtToGate(w, { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', ...extra })
  reviewBy(w, w.records, 'general', 'a1')
  reviewBy(w, w.records, 'closing', 'c1')
  if (!push) return
  const pushed = w.loop('push')
  assert.equal(pushed.status, 0, pushed.err)
}
// A pushed story's pull request, its checks passed (runs.json's answer), merged: the checkout at the base.
export const landStory = (w) => {
  for (const step of ['ci', 'land']) {
    const done = w.loop(step)
    assert.equal(done.status, 0, `${step}: ${done.out}${done.err}`)
  }
}
// A reviewer's brief of a kind, as `review brief` wrote it in a records folder: its file.
export const briefOf = (dir, kind) => {
  const name = fs.readdirSync(dir).filter((n) => new RegExp(`^review-brief-${kind}-[0-9a-f]{12}\\.md$`).test(n)).sort((a, b) => fs.statSync(path.join(dir, a)).mtimeMs - fs.statSync(path.join(dir, b)).mtimeMs).pop()
  assert.ok(name, `a ${kind} brief in ${dir}`)
  return path.join(dir, name)
}
// Several reviewers in one `review run`, side by side as a build runs them: `by` gives each kind its findings.
export const reviewsBy = (w, by) => {
  for (const [kind, findings] of Object.entries(by)) answering(w.fake, kind, [{ output: { findings, ...(kind === 'general' ? RERATING : {}) } }])
  const ran = w.loop('review', 'run', ...Object.keys(by))
  assert.equal(ran.status, 0, ran.out + ran.err)
  return ran.out
}
// A reviewer briefed, started and recorded in one step (`review run <kind>`): the loop starts it, the stand-in for
// Claude Code answering its findings (a general reviewer's with RERATING beside them). The id names nothing since the
// loop starts its reviewers itself; kept so each call still says which reviewer it stands for.
export const reviewBy = (w, dir, kind, id, findings = []) => {
  answering(w.fake, kind, [{ output: { findings, ...(kind === 'general' ? RERATING : {}) } }])
  const ran = w.loop('review', 'run', kind)
  assert.equal(ran.status, 0, ran.out + ran.err)
  return ran.out
}
export const nextOf = (w, ...args) => JSON.parse(w.loop('next', ...args, '--json').out)
export const specDir = (w) => path.join(w.work, 'tmp', 'loop', fs.readdirSync(path.join(w.work, 'tmp', 'loop')).find((n) => n.startsWith('spec-')))
export const LOOP_FILE = (name) => `.claude/skills/pinax/loop/${name}`
// The retro's proposer, an agent of this session whose last message ends with its proposals and its answer on the test
// suites' speed (`speed`: a proposal's title, or the measure's reason none is needed; null gives none), its answers to
// the retro's other questions beside it (ANSWERS): its id.
export const ANSWERS = {
  dollars: { none: 'the security reviewer is the dearest, $1.10 a build, and raised 6 high findings in 12 builds' },
  minutes: { none: 'the full checks take 20 of 60 minutes a build and failed in 7 of 12' },
  product: { none: 'no outside program costs more than 120 lines, no decision was amended more than once' },
  ...(LOOP_LONG.length ? { long_files: LOOP_LONG.map((f) => ({ path: f.path, whole: 'one step of the loop, read whole by whoever changes it' })) } : {}),
}
export const proposer = (w, id, proposals, speed = { none: 'the measure shows no suite, critical path or test grown on any machine' }, answers = ANSWERS) => {
  const folder = path.join(path.dirname(w.work), 'claude', 'projects', w.work.replace(/[^A-Za-z0-9]/g, '-'), 'session-1', 'subagents')
  fs.mkdirSync(folder, { recursive: true })
  const at = new Date().toISOString()
  const lines = [
    { type: 'user', timestamp: at, message: { role: 'user', content: 'Read the brief and do what it says.' } },
    {
      type: 'assistant',
      timestamp: at,
      message: { id: `m-${id}`, model: 'claude-opus-5-5', content: [{ type: 'text', text: `Proposed.\n\`\`\`json\n${JSON.stringify({ proposals, ...(speed ? { test_speed: speed } : {}), ...answers })}\n\`\`\`` }], usage: { input_tokens: 100, output_tokens: 20 } },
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
// its Story: trailer (and a fix's Fixes-story:), from a clone of its own.
export const landChange = (w, story, file = '.claude/skills/pinax/skills/retro/SKILL.md', { fixes = null, commits = 1, also = {} } = {}) => {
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
    w.sh(['git', 'commit', '-q', '-m', `fix(x): a change by ${story}`, '-m', 'Why.', '-m', `Story: ${story}${fixes ? `\nFixes-story: ${fixes}` : ''}`], other)
    made.push(w.sh(['git', 'rev-parse', 'HEAD'], other))
  }
  w.sh(['git', 'push', '-q', 'origin', 'main'], other)
  w.sh(['git', 'fetch', '-q', 'origin'])
  return { first: made[0], head: made[made.length - 1] }
}
// A landed build as its report has it: the loop its brief ran on, its cost and time, its findings by severity and the
// CI runs red on its pushed head (none known when null); given, the risk it declared, its findings by reviewer kind and
// its builder's reading before its first write. Its findings are the general reviewer's unless `byKind` says otherwise.
export const build = (w, story, at, ranOn, { size = 'M', dollars = 12, minutes = 60, severities = {}, ciRed = 0, risk = null, byKind = null, reading = null } = {}) => {
  const r = reportOf(story, { size, dollars, at, start: at, end: at })
  r.usage.minutes = minutes
  // The builder's reading before its first write, as its report recorded it (ST72); none for a report from before.
  if (reading) r.reading = reading
  r.ran_on = ranOn
  const n = Object.values(severities).reduce((a, b) => a + b, 0)
  r.review = { findings: n, fixed: n, rejected: 0, severities, by_kind: byKind || { general: { findings: n, severities } } }
  if (risk) r.forecast = { risk: { predicted: { level: risk, declared: risk, reason: 'as declared' } } }
  if (ciRed !== null) r.ci = { red: ciRed }
  w.report(story, r)
}
export const series = (w, day, n, ranOn, opts = {}, first = 0) => {
  const stories = []
  for (let i = first; i < first + n; i++) {
    const story = `ST${day}${String(i).padStart(2, '0')}`
    build(w, story, `2026-12-${day}T${String(i).padStart(2, '0')}:00:00Z`, ranOn, opts)
    stories.push(story)
  }
  return stories
}
// One run gives both: under --json a step's text goes to stderr.
export const tallied = (w) => {
  const tally = w.loop('tally', '--json')
  assert.equal(tally.status, 0, tally.err)
  return { out: JSON.parse(tally.out), text: tally.err }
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
// A story's size and risk as the epic reader gives them, each `<call>: <reason>` given here: the call before the first
// colon, the reason after it (none without one).
const call = (text) => {
  const at = text.indexOf(':')
  return at < 0 ? [text.trim(), null] : [text.slice(0, at).trim(), text.slice(at + 1).trim() || null]
}
export const HELD = 'high: a wrong step here would skip a review'
export const declaring = (risk, size = 'S: one small behaviour in one crate') => {
  const [[level, risk_reason], [sized, size_reason]] = [call(risk), call(size)]
  return { risk: level, risk_reason, size: sized, size_reason }
}
// A story of the planted epic up to its code: briefed, its tests red and reviewed (the stage `tested`).
export const builtToRed = (w) => {
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
}
export const builtToTests = (w) => {
  builtToRed(w)
  reviewBy(w, w.records, 'tests', 't1')
}
// A story of the planted epic built to its gate, its code in `code` (with its epic marked done), from the start or
// from the stage `tested`.
export const builtToGate = (w, code = { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, epic = EPIC) => {
  if (w.stage !== 'tested') builtToTests(w)
  w.commit({ ...code, 'docs/design/epics/ep01-a.md': epic.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  const gate = w.loop('gate')
  assert.equal(gate.status, 0, gate.out + gate.err)
  return gate.out
}
// The planted epic with a paragraph of its own after the story's outcome (`more`), and a Commands line naming `commands`,
// each when given.
export const epicWith = ({ more = '', commands = [] } = {}) =>
  EPIC.replace('What the thing does.', `What the thing does.${more && `\n\n${more}`}`).replace(
    /- \*\*Contexts\*\*: Kernel\n$/,
    `- **Contexts**: Kernel\n${commands.length ? `- **Commands**: ${commands.map((v) => `\`pinax ${v}\``).join(', ')}\n` : ''}`,
  )
// Files committed and pushed, so origin/main holds them.
export const atBase = (w, files, subject = 'chore: files the base holds') => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', subject])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
}
// A world of `epicWith`'s epic, its story's section where the epic reader says and its commands given; `texts`, given,
// are files origin/main holds.
export const storied = (name, { more, commands = [], texts = {}, declaration } = {}) => {
  const epic = epicWith({ more, commands })
  const w = world(name, { epic, declaration })
  if (Object.keys(texts).length) atBase(w, texts)
  const said = epicJson()
  said.story.commands = commands
  said.story.section = { start: 3, end: epic.trimEnd().split('\n').length }
  w.answers({ 'epic.json': said })
  return w
}
// The reviewer's brief of a kind, its text.
export const briefText = (dir, kind) => fs.readFileSync(briefOf(dir, kind), 'utf8')
