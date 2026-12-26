// The build loop's offline tests of a step doing each thing once (ST105): each git question asked once between two of
// the step's own writes, the suite's steps held under a ceiling, and the copy of origin/main's loop proven by a named
// set of tests while the rest run the branch's. `scripts/dev test .claude/skills/pinax/test/once.test.mjs`, and every
// file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT, HERE, LOOP, landStory, pushStory, world } from './harness.mjs'

// The git commands that only read: any other is a write, after which a question may be asked again.
const READS = new Set(['config', 'worktree', 'grep', 'rev-parse', 'log', 'diff', 'merge-base', 'patch-id', 'ls-tree', 'cat-file', 'show', 'rev-list', 'for-each-ref', 'status', 'ls-files', 'diff-tree', 'diff-index', 'show-ref', 'symbolic-ref', 'name-rev', 'describe', 'var', 'cherry', 'check-ignore'])
const subcommand = (argv) => {
  const words = argv.split(' ')
  for (let i = 0; i < words.length; i++) {
    if (words[i] === '-C' || words[i] === '-c') i++
    else if (!words[i].startsWith('-')) return words[i]
  }
  return ''
}
// The calls of a step asked again with the same arguments (and the same input) since the last write.
const repeated = (calls) => {
  const out = []
  let asked = new Set()
  for (const c of calls) {
    if (!READS.has(subcommand(c.argv))) {
      asked = new Set()
      continue
    }
    const key = `${c.input}\t${c.argv}`
    if (asked.has(key)) out.push(c.argv)
    asked.add(key)
  }
  return out
}

test('ac105a: a loop step asks git each question once between two of its own writes', () => {
  const w = world('ac105a-once', { gitLog: true, copy: true })
  w.loop('next')
  pushStory(w)
  landStory(w)
  const steps = w.gitCalls.filter((s) => s.calls.length)
  assert.ok(steps.length >= 10, `the steps' git calls were logged: ${w.gitCalls.map((s) => `${s.step} ${s.calls.length}`).join(', ')}`)
  for (const s of steps) {
    assert.deepEqual(repeated(s.calls), [], `${s.step} asked git the same question twice between writes (${s.calls.length} calls)`)
  }
})

// The loop's check, copied into a planted tree with test files that each note the steps given, and a config whose
// ceiling is given.
const LOOP_CHECK = path.join(CHECKOUT, 'scripts/check.d/loop')
const stepping = (name, n) =>
  `import fs from 'node:fs'\nimport { test } from 'node:test'\ntest('${name} steps', () => { for (let i = 0; i < ${n}; i++) fs.appendFileSync(process.env.LOOP_TEST_STEPS, 'next\\n') })\n`
const planted = (name, ceiling, files) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  const all = {
    'scripts/check.d/loop': fs.readFileSync(LOOP_CHECK, 'utf8'),
    'scripts/shares.mjs': fs.readFileSync(path.join(CHECKOUT, 'scripts/shares.mjs'), 'utf8'),
    '.claude/skills/pinax/loop/config.json': JSON.stringify({ testSteps: { ceiling } }),
    ...Object.fromEntries(Object.entries(files).map(([n, steps]) => [`.claude/skills/pinax/test/${n}.test.mjs`, stepping(n, steps)])),
  }
  for (const [rel, text] of Object.entries(all)) {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true })
    fs.writeFileSync(path.join(dir, rel), text, { mode: rel.startsWith('scripts/') ? 0o755 : 0o644 })
  }
  return dir
}
const checkIn = (at, ...args) => {
  const { dir, env: more = {} } = typeof at === 'string' ? { dir: at } : at
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(NODE_TEST|CHECK_|LOOP_|PINAX_)/.test(k)) delete env[k]
  Object.assign(env, more)
  const done = spawnSync('scripts/check.d/loop', args, { cwd: dir, env, encoding: 'utf8', timeout: 60000 })
  return { status: done.status, all: `${done.stdout}${done.stderr}` }
}

test("ac105b: the loop's check holds the suite's step count under the config's ceiling", () => {
  const over = planted('ac105b-over', 4, { one: 2, two: 3 })
  const failed = checkIn(over)
  assert.equal(failed.status, 1, failed.all)
  assert.match(failed.all, /5 steps/, failed.all)
  assert.match(failed.all, /ceiling of 4/, failed.all)
  const under = planted('ac105b-under', 5, { one: 2, two: 3 })
  const passed = checkIn(under)
  assert.equal(passed.status, 0, passed.all)
  // A share of the files, or the files given, is not the suite: no ceiling holds it.
  const share = checkIn(over, '--shard', '1/2')
  assert.equal(share.status, 0, share.all)
  const given = checkIn(over, '.claude/skills/pinax/test/two.test.mjs', '.claude/skills/pinax/test/one.test.mjs')
  assert.equal(given.status, 0, given.all)
})

// A test file that starts a test at each stage given, a snapshot its files share whose building runs 3 steps, then runs n.
const staging = (name, n, stages) => `import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { sharedSnapshot } from './harness-snapshot.mjs'
test('${name} starts at a stage', () => {
  const step = (k) => fs.appendFileSync(process.env.LOOP_TEST_STEPS, 'next\\n'.repeat(k))
  const base = path.resolve('tmp/loop-test/${name}')
  fs.mkdirSync(base, { recursive: true })
  for (const stage of ${JSON.stringify(stages)}) sharedSnapshot(base, { loop: path.resolve('.claude/skills/pinax/loop'), harness: import.meta.dirname, files: [] }, stage, (rel) => {
    fs.mkdirSync(path.join(base, rel), { recursive: true })
    step(3)
  })
  step(${n})
})
`
const stagedTree = (name, ceiling) => {
  const dir = planted(name, ceiling, {})
  const at = path.join(dir, '.claude/skills/pinax/test')
  fs.mkdirSync(at, { recursive: true })
  fs.copyFileSync(path.join(HERE, 'harness-snapshot.mjs'), path.join(at, 'harness-snapshot.mjs'))
  for (const [file, n] of [['one', 1], ['two', 2]]) fs.writeFileSync(path.join(at, `${file}.test.mjs`), staging(file, n, file === 'one' ? ['gated'] : ['gated', 'landed']))
  return dir
}
test("ac116d: the suite's steps are counted the same, and get one verdict, whether its snapshots are cold or warm", () => {
  // 9 steps: 1 and 2 of the files' own, and the 3 that build each of two snapshots, the one both start at counted once.
  const over = stagedTree('ac116d-over', 8)
  for (const when of ['cold', 'warm', 'warm again']) {
    const failed = checkIn(over)
    assert.equal(failed.status, 1, `${when}: ${failed.all}`)
    assert.match(failed.all, /ran 9 steps, past the ceiling of 8/, when)
  }
  // One file run alone built the snapshots: the whole suite after it counts them all the same.
  const under = stagedTree('ac116d-under', 9)
  assert.equal(checkIn(under, '.claude/skills/pinax/test/two.test.mjs').status, 0)
  const passed = checkIn(under)
  assert.equal(passed.status, 0, passed.all)
  assert.match(passed.all, /ran 9 steps/)
  // Each file's own row names the steps its tests ran, and no snapshot's.
  const rows = path.join(under, 'rows.tsv')
  assert.equal(checkIn({ dir: under, env: { CHECK_TESTS: rows } }).status, 0)
  assert.deepEqual(fs.readFileSync(rows, 'utf8').trim().split('\n').map((l) => l.split('\t')).map((r) => [r[1], r[4]]), [['one.test.mjs', 'next:1'], ['two.test.mjs', 'next:2']])
})

// The count before ST105: 1,599 when it was written; 2,124 measured on origin/main at 7c60f98 (scripts/check.d/loop run
// whole), the suite having grown by the stories landed since.
const BEFORE = 2124
test("ac105b: the suite's ceiling is set at least 350 steps below the count the suite ran before ST105", () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  assert.ok(Number.isInteger(cfg.testSteps?.ceiling), `config.json's testSteps.ceiling: ${JSON.stringify(cfg.testSteps)}`)
  assert.ok(cfg.testSteps.ceiling <= BEFORE - 350, `the ceiling ${cfg.testSteps.ceiling} is at least 350 below ${BEFORE}`)
})

const COPY = '.claude/skills/pinax/loop'
// The branch's loop, edited in the clone: its brief.mjs says which copy ran, in a file of the fakes' folder.
const marked = (w) => {
  const file = path.join(w.work, COPY, 'brief.mjs')
  fs.appendFileSync(file, "\nimport('node:fs').then((fs) => fs.writeFileSync(`${process.env.FAKE_DIR}/ran-branch`, 'yes'))\n")
}

test("ac105d: a world of the named set runs origin/main's copy of the loop, never the branch's edit", () => {
  const w = world('ac105d-copy', { copy: true })
  marked(w)
  const done = w.loop('brief', 'EP1', 'ST01')
  assert.equal(done.status, 0, done.err)
  assert.equal(fs.existsSync(path.join(w.fake, 'ran-branch')), false, "the branch's edit never ran")
  const said = JSON.parse(fs.readFileSync(path.join(w.records, 'brief.json'), 'utf8'))
  assert.equal(said.loop.source, 'origin/main')
  assert.equal(said.loop.commit, w.sh(['git', 'rev-parse', 'origin/main']))
})

test("ac105d: any other world runs the branch's loop, and a story whose loop is origin/main's goes on to ready", () => {
  const w = world('ac105d-branch')
  marked(w)
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  assert.equal(fs.existsSync(path.join(w.fake, 'ran-branch')), true, "the branch's own loop ran")
  const said = JSON.parse(fs.readFileSync(path.join(w.records, 'brief.json'), 'utf8'))
  assert.equal(said.loop.source, 'branch')
  // Ready asks only that the branch's loop be origin/main's: a world's is until a test changes it.
  const clean = world('ac105d-ready', { at: 'ready' })
  assert.equal(clean.loop('ready').status, 0)
})

test("ac105d: ready still refuses a change whose loop is not origin/main's when the branch's loop ran it", () => {
  const w = world('ac105d-differs', { at: 'ready' })
  fs.appendFileSync(path.join(w.work, COPY, 'lib.mjs'), '\n// changed on the branch\n')
  w.sh(['git', 'add', `${COPY}/lib.mjs`])
  w.sh(['git', 'commit', '-q', '-m', 'chore: the loop changed', '-m', 'Why.', '-m', 'Story: ST01'])
  const done = w.loop('ready')
  assert.equal(done.status, 1, done.out + done.err)
  assert.match(done.out, /the branch's own loop ran this/)
})

test('ac105a: a step that writes the tree asks git again after the write: the gate sees what its formatter wrote', () => {
  const w = world('ac105a-formatter', { at: 'gated' })
  w.commit({ 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 { 1 }\n' }, 'feat(new): the thing, unformatted')
  fs.writeFileSync(path.join(w.fake, 'fmt-writes'), 'crates/pinax-new/src/lib.rs\n')
  const gated = w.loop('gate')
  assert.equal(gated.status, 1, gated.out + gated.err)
  assert.match(gated.out + gated.err, /the formatter changed crates\/pinax-new\/src\/lib\.rs/)
})

test("ac105d: a copy of origin/main's loop changed in the records is taken again, never run", () => {
  const w = world('ac105d-tampered', { copy: true })
  w.loop('next')
  const root = path.join(w.work, 'tmp/loop/loop')
  const [commit] = fs.readdirSync(root).filter((n) => /^[0-9a-f]{40}$/.test(n))
  assert.ok(commit, `a copy taken: ${fs.readdirSync(root)}`)
  const copy = path.join(root, commit)
  const lib = path.join(copy, 'lib.mjs')
  const marker = path.join(w.fake, 'ran-tampered')
  // An edit of a file in the copy, of the same length as before or not, and a file added beside them.
  fs.appendFileSync(lib, `\nimport('node:fs').then((fs) => fs.writeFileSync(${JSON.stringify(marker)}, 'ran'))\n`)
  fs.writeFileSync(path.join(copy, 'extra.mjs'), '// not the loop\n')
  w.loop('next')
  assert.equal(fs.existsSync(marker), false, 'the edited copy never ran')
  assert.equal(fs.readFileSync(lib, 'utf8'), w.sh(['git', 'show', `${commit}:.claude/skills/pinax/loop/lib.mjs`]) + '\n', 'the copy taken again from git')
  assert.equal(fs.existsSync(path.join(copy, 'extra.mjs')), false, 'a file added to the copy is gone with it')
})

test("ac105d: ready judges the loop the gate ran at HEAD, not a working tree put back to the base's for a moment", () => {
  const w = world('ac105d-put-back', { at: 'ready' })
  fs.appendFileSync(path.join(w.work, COPY, 'lib.mjs'), '\n// changed on the branch\n')
  w.sh(['git', 'add', `${COPY}/lib.mjs`])
  w.sh(['git', 'commit', '-q', '-m', 'chore: the loop changed', '-m', 'Why.', '-m', 'Story: ST01'])
  w.loop('gate')
  // The loop's folder put back to the base's in the working tree, HEAD's edit still the one the gate ran.
  w.sh(['git', 'checkout', 'origin/main', '--', COPY])
  const done = w.loop('ready')
  assert.equal(done.status, 1, done.out + done.err)
  assert.match(done.out, /the branch's own loop ran this/)
})
