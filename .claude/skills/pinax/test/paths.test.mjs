// The build loop's offline tests of its own paths (ST78): the one list of them in the loop's config, which the risk
// table's loop row reads, scripts/check.d/loop runs the loop's tests by, and the gate holds the check's report to.
// `scripts/dev test .claude/skills/pinax/test/paths.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT, EPIC, LOOP, RED, nodeJunit, world } from './harness.mjs'

const LOOP_CHECK = path.join(CHECKOUT, 'scripts/check.d/loop')
const passing = (name) =>
  `import fs from 'node:fs'\nimport { test } from 'node:test'\ntest('${name} passes', () => { fs.appendFileSync(process.env.D + '/ran', '${name}\\n') })\n`

// What a planted run sees: none of this run's own test runner's, check's or git's variables, git's config only the test
// identity, and $D the tree's folder (beside its clone), where a planted test writes that it ran.
const envOf = (dir, extra = {}) => {
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(NODE_TEST|CHECK_|LOOP_|PINAX_|GIT_)/.test(k)) delete env[k]
  return {
    ...env,
    D: dir,
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_AUTHOR_NAME: 'Test',
    GIT_AUTHOR_EMAIL: 'test@example.invalid',
    GIT_COMMITTER_NAME: 'Test',
    GIT_COMMITTER_EMAIL: 'test@example.invalid',
    ...extra,
  }
}
// A clone with a bare remote as its origin, holding the checkout's loop (its config as `tweak` edits it), its check of the
// loop's tests, one loop test and one file outside the loop, pushed as origin/main.
const gitTree = (name, tweak = null) => {
  const dir = path.join(BASE, name)
  const work = path.join(dir, 'work')
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(dir, { recursive: true })
  const sh = (argv, cwd = work) => {
    const done = spawnSync(argv[0], argv.slice(1), { cwd, env: envOf(dir), encoding: 'utf8' })
    if (done.status !== 0) throw new Error(`setting up the test: ${argv.join(' ')} failed: ${done.stderr}`)
    return done.stdout.trim()
  }
  const write = (rel, text, mode) => {
    fs.mkdirSync(path.dirname(path.join(work, rel)), { recursive: true })
    fs.writeFileSync(path.join(work, rel), text, mode ? { mode } : undefined)
  }
  sh(['git', 'init', '-q', '--bare', '-b', 'main', path.join(dir, 'remote.git')], dir)
  sh(['git', 'clone', '-q', path.join(dir, 'remote.git'), work], dir)
  fs.cpSync(LOOP, path.join(work, '.claude/skills/pinax/loop'), { recursive: true })
  if (tweak) {
    const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
    tweak(cfg)
    write('.claude/skills/pinax/loop/config.json', JSON.stringify(cfg, null, 2))
  }
  write('scripts/check.d/loop', fs.readFileSync(LOOP_CHECK, 'utf8'), 0o755)
  write('.claude/skills/pinax/test/one.test.mjs', passing('one'))
  write('crates/pinax-kernel/src/lib.rs', 'pub fn kernel() {}\n')
  write('.gitignore', 'tmp/\n')
  sh(['git', 'add', '.'])
  sh(['git', 'commit', '-q', '-m', 'chore: the start'])
  sh(['git', 'push', '-q', 'origin', 'main'])
  const commit = (files, subject) => {
    for (const [rel, text] of Object.entries(files)) write(rel, text)
    sh(['git', 'add', ...Object.keys(files)])
    sh(['git', 'commit', '-q', '-m', subject])
    return sh(['git', 'rev-parse', 'HEAD'])
  }
  const junit = path.join(dir, 'junit')
  // The loop's check run as the full check runs it, its JUnit report asked for: its status, its output, which planted
  // tests ran, and whether it wrote loop.xml.
  const check = (...args) => {
    fs.rmSync(path.join(dir, 'ran'), { force: true })
    fs.rmSync(junit, { recursive: true, force: true })
    fs.mkdirSync(junit)
    const done = spawnSync(path.join(work, 'scripts/check.d/loop'), args, { cwd: work, env: envOf(dir, { CHECK_JUNIT: junit }), encoding: 'utf8', timeout: 60000 })
    const ran = fs.existsSync(path.join(dir, 'ran')) ? fs.readFileSync(path.join(dir, 'ran'), 'utf8').split('\n').filter(Boolean).sort() : []
    const all = `${done.stdout || ''}${done.stderr || ''}`
    return { status: done.status, all, ran, report: fs.existsSync(path.join(junit, 'loop.xml')) }
  }
  return { dir, work, sh, write, commit, check }
}

test("with no change to the loop's paths against origin/main, the loop's check skips its tests, says why, and writes no loop.xml", () => {
  const t = gitTree('paths-none')
  const none = t.check()
  assert.equal(none.status, 0, none.all)
  assert.deepEqual(none.ran, [], 'no loop test ran')
  assert.equal(none.report, false, 'no loop.xml')
  assert.match(none.all, /skipped/)
  assert.match(none.all, /touches none of the loop's paths/)
  assert.match(none.all, /origin\/main/, 'against what')

  // Code outside the loop, committed and in the working tree, tracked or not, touches none of them.
  t.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): a change outside the loop')
  t.write('crates/pinax-kernel/src/lib.rs', 'pub fn kernel() {  }\n')
  t.write('crates/pinax-new/src/lib.rs', 'pub fn new() {}\n')
  const outside = t.check()
  assert.equal(outside.status, 0, outside.all)
  assert.deepEqual(outside.ran, [])
  assert.equal(outside.report, false)
  assert.match(outside.all, /skipped/)
})

test("a change touching the loop's paths runs every loop test, committed or only in the working tree, tracked or not", () => {
  const t = gitTree('paths-touched')
  t.write('.claude/skills/pinax/test/two.test.mjs', passing('two'))
  const untracked = t.check()
  assert.equal(untracked.status, 0, untracked.all)
  assert.deepEqual(untracked.ran, ['one', 'two'], 'every loop test, not only the one changed')
  assert.equal(untracked.report, true, 'loop.xml written')
  assert.match(untracked.all, /\.claude\/skills\/pinax\/test\/two\.test\.mjs/, 'the loop path it touches named')

  t.commit({ '.claude/skills/pinax/test/two.test.mjs': passing('two') }, 'test(build): another')
  const committed = t.check()
  assert.equal(committed.status, 0, committed.all)
  assert.deepEqual(committed.ran, ['one', 'two'])
  assert.equal(committed.report, true)

  // A tracked loop file changed in the working tree alone, nothing committed past origin/main.
  t.sh(['git', 'push', '-q', 'origin', 'main'])
  t.write('.claude/skills/pinax/loop/config.json', `${fs.readFileSync(path.join(t.work, '.claude/skills/pinax/loop/config.json'), 'utf8')}\n`)
  const modified = t.check()
  assert.equal(modified.status, 0, modified.all)
  assert.deepEqual(modified.ran, ['one', 'two'])
})

test("--since <rev> compares the range from it, as CI compares a push's", () => {
  const t = gitTree('paths-since')
  const loopAt = t.commit({ '.claude/skills/pinax/test/two.test.mjs': passing('two') }, 'test(build): another')
  const codeAt = t.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): outside the loop')
  t.sh(['git', 'push', '-q', 'origin', 'main'])
  const after = t.check('--since', loopAt)
  assert.equal(after.status, 0, after.all)
  assert.deepEqual(after.ran, [], `only ${codeAt.slice(0, 12)} since it, outside the loop`)
  assert.equal(after.report, false)
  assert.match(after.all, /skipped/)
  assert.match(after.all, new RegExp(loopAt.slice(0, 7)), 'since what')
  const before = t.check('--since', `${loopAt}^`)
  assert.equal(before.status, 0, before.all)
  assert.deepEqual(before.ran, ['one', 'two'])
  assert.equal(before.report, true)
  // A range it cannot read (a push's first commit, or a base not fetched) runs them all, and says why.
  const unknown = t.check('--since', '0000000000000000000000000000000000000000')
  assert.equal(unknown.status, 0, unknown.all)
  assert.deepEqual(unknown.ran, ['one', 'two'])
  assert.match(unknown.all, /0000000/)
})

test("the loop's paths are one list in its config, which its check and the risk table's loop row both read", () => {
  const t = gitTree('paths-config', (c) => {
    c.loopPaths = [...(c.loopPaths || []), 'odd/**']
  })
  t.write('odd/x.txt', 'x\n')
  const odd = t.check()
  assert.equal(odd.status, 0, odd.all)
  assert.deepEqual(odd.ran, ['one'], 'a path the list adds runs the loop tests')

  const w = world('paths-risk', {
    config: (c) => {
      c.loopPaths = [...(c.loopPaths || []), 'odd/**']
    },
  })
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.commit({ 'odd/x.txt': 'x\n' }, 'feat(kernel): the thing')
  const again = w.loop('brief', 'EP1', 'ST01')
  assert.equal(again.status, 0, again.err)
  assert.match(again.out, /^trigger: the loop's own [^\n]*\(medium\): [^\n]*odd\/x\.txt/m, "the loop row triggers on a path of the list")
})

// The planted story built to its gate's door, its code in `code`, the check's reports as `junit` gives them.
const toGate = (name, code, junit = {}) => {
  const w = world(name)
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { assert_eq!(1, 2) }\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': RED, 'test.exit': '100' })
  assert.equal(w.loop('red').status, 0)
  w.answers({ 'test.exit': '0' })
  fs.rmSync(path.join(w.fake, 'check-junit'), { recursive: true, force: true })
  fs.mkdirSync(path.join(w.fake, 'check-junit'), { recursive: true })
  for (const [file, text] of Object.entries(junit)) fs.writeFileSync(path.join(w.fake, 'check-junit', file), text)
  w.commit({ ...code, 'docs/design/epics/ep01-a.md': EPIC.replace('**Status**: open', '**Status**: done') }, 'feat(new): the thing')
  return w
}

test('the gate takes a check that wrote no loop.xml as no loop change only when no loop path changed', () => {
  const outside = toGate('paths-gate-outside', { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' })
  const passed = outside.loop('gate')
  assert.equal(passed.status, 0, passed.out + passed.err)

  const inside = toGate('paths-gate-inside', { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', '.claude/agents/helper.md': 'A helper.\n' })
  const refused = inside.loop('gate')
  assert.equal(refused.status, 1, refused.out + refused.err)
  assert.match(refused.out, /^ {2}- [^\n]*loop's tests[^\n]*\.claude\/agents\/helper\.md/m, 'the loop path named, and the loop tests the check did not run')

  const ran = toGate('paths-gate-ran', { 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n', '.claude/agents/helper.md': 'A helper.\n' }, { 'loop.xml': nodeJunit('x', 'AssertionError').replace(/<failure[\s\S]*<\/failure>/, '').replace(' failure="m"', '') })
  const gated = ran.loop('gate')
  assert.equal(gated.status, 0, gated.out + gated.err)
})

test("AGENTS.md and the loop's README say the loop's tests run, in the check and in CI, only when a change touches the loop", () => {
  for (const rel of ['AGENTS.md', '.claude/skills/pinax/README.md']) {
    const said = fs.readFileSync(path.join(CHECKOUT, rel), 'utf8').replace(/\s+/g, ' ')
    assert.match(said, /only when (?:a|the) change touches the loop/, `${rel} says when they run`)
    assert.match(said, /loopPaths/, `${rel} names the list`)
  }
})

// The files of the checkout outside the loop's own folders that a loop test reads by name (`read('…')`, or
// `path.join(CHECKOUT, '…')`): each one a change to which can fail the loop's tests.
const readByTests = () => {
  const folder = path.join(CHECKOUT, '.claude/skills/pinax/test')
  const named = new Set()
  for (const name of fs.readdirSync(folder).filter((n) => n.endsWith('.mjs'))) {
    const text = fs.readFileSync(path.join(folder, name), 'utf8')
    for (const m of text.matchAll(/\bread\('([^'$`]+)'\)|path\.join\(CHECKOUT, '([^'$`]+)'\)/g)) named.add(m[1] || m[2])
  }
  return [...named].filter((p) => !p.startsWith('.claude/') && fs.statSync(path.join(CHECKOUT, p), { throwIfNoEntry: false })?.isFile()).sort()
}

test("the loop's paths hold each file of the checkout the loop's tests read, and no decision record they do not read", () => {
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  const globs = cfg.loopPaths || []
  const toRe = (g) => new RegExp(`^${g.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*\*\/?/g, '\u0000').replace(/\*/g, '[^/]*').replace(/\u0000/g, '.*')}$`)
  const isLoop = (p) => globs.some((g) => toRe(g).test(p))
  const read = readByTests()
  assert.ok(read.includes('AGENTS.md') && read.includes('docs/design/decisions/d-007-size-and-risk-judged-with-a-reason.md'), `the tests' reads found: ${read}`)
  for (const p of read) assert.ok(isLoop(p), `${p}, which a loop test reads, is one of the loop's paths`)
  assert.ok(!globs.includes('docs/design/decisions/**'), 'not every decision record')
  assert.equal(isLoop('docs/design/decisions/d-099-a-product-choice.md'), false, 'a decision record no loop test reads is no loop path')

  // A product story's decision record runs none of the loop's tests (ST81's R3).
  const t = gitTree('paths-decision')
  t.commit({ 'docs/design/decisions/d-099-a-product-choice.md': '# D-099: A product choice\n' }, 'docs(decisions): D-099')
  const decided = t.check('--since', 'HEAD~1')
  assert.equal(decided.status, 0, decided.all)
  assert.match(decided.all, /touches none of the loop's paths/)
  assert.deepEqual(decided.ran, [])
})

test("a file generated from elsewhere, and another lane's loop change landed since the branch left main, are no change of the loop (P54)", () => {
  const t = gitTree('paths-generated')
  // The declaration's table, regenerated by a product story: archcheck keeps it fresh, the loop's tests are not run.
  t.commit({ '.claude/skills/pinax/loop/declaration.json': '{"contexts": []}\n', 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): a context')
  const generated = t.check()
  assert.equal(generated.status, 0, generated.all)
  assert.deepEqual(generated.ran, [], generated.all)
  assert.match(generated.all, /touches none of the loop's paths/)
  // Another lane lands a loop change on main; this branch, which left main before it, touches none.
  const other = path.join(t.dir, 'other')
  t.sh(['git', 'clone', '-q', path.join(t.dir, 'remote.git'), other], t.dir)
  fs.writeFileSync(path.join(other, '.claude/skills/pinax/test/two.test.mjs'), passing('two'))
  t.sh(['git', 'add', '.'], other)
  t.sh(['git', 'commit', '-q', '-m', 'test(build): another lane'], other)
  t.sh(['git', 'push', '-q', 'origin', 'main'], other)
  t.sh(['git', 'fetch', '-q', 'origin'])
  const lane = t.check()
  assert.equal(lane.status, 0, lane.all)
  assert.deepEqual(lane.ran, [], lane.all)
  assert.match(lane.all, /from where HEAD left origin\/main/)
})

test("the risk table's loop row raises nothing for a file generated from elsewhere, as the check runs nothing for it (P54)", async () => {
  const { configOf, riskOf } = await import(path.join(LOOP, 'lib.mjs'))
  const cfg = configOf(JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8')))
  const loopRow = cfg.risk.find((r) => r.from === 'loopPaths')
  assert.ok(loopRow, 'a risk row reads the loop paths')
  const generated = riskOf(cfg, ['.claude/skills/pinax/loop/declaration.json'])
  assert.ok(!generated.triggers.some((t) => t.trigger === loopRow.trigger), JSON.stringify(generated))
  const loop = riskOf(cfg, ['.claude/skills/pinax/loop/brief.mjs'])
  assert.ok(loop.triggers.some((t) => t.trigger === loopRow.trigger), JSON.stringify(loop))
})

test("ac97c: the documents are declared once beside loopPaths and hold no loop path, no file the loop or its tests read, and no path of a context but the documentation's", async () => {
  const { isDocument } = await import(path.join(LOOP, 'lib.mjs'))
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  const keys = Object.keys(cfg)
  assert.ok(Array.isArray(cfg.documents) && cfg.documents.length, 'the config declares the documents, a list of globs')
  assert.equal(keys.indexOf('documents'), keys.indexOf('loopPaths') + 1, 'beside loopPaths')
  const toRe = (g) => new RegExp(`^${g.replace(/[.+^${}()|[\]\\]/g, '\\$&').replace(/\*\*\/?/g, '\u0000').replace(/\*/g, '[^/]*').replace(/\u0000/g, '.*')}$`)
  const inGlobs = (globs, p) => globs.some((g) => toRe(g).test(p))
  const files = spawnSync('git', ['ls-files', '-z'], { cwd: CHECKOUT, encoding: 'utf8' }).stdout.split('\0').filter(Boolean)
  const documents = files.filter((f) => isDocument(cfg, f))
  // What the class is for: the specs' epics, the decision records.
  assert.ok(documents.some((f) => /^docs\/design\/epics\/ep0\d-[^/]+\.md$/.test(f)), `an epic is a document: ${documents}`)
  assert.ok(documents.some((f) => /^docs\/design\/decisions\/d-\d+-[^/]+\.md$/.test(f)), `a decision record is a document: ${documents}`)

  // No path of loopPaths, whether the checkout holds it or not.
  for (const f of documents) assert.ok(!inGlobs(cfg.loopPaths, f), `${f} is one of the loop's paths`)
  for (const p of cfg.loopPaths.filter((g) => !g.includes('*'))) assert.equal(isDocument(cfg, p), false, `${p}, a loop path, is no document`)
  // No file the loop or its tests read: the epics' index and template, the proposals, each file a loop test reads by name
  // (the decision records they cite among them).
  const read = [`${cfg.epics}/index.md`, `${cfg.epics}/_template.md`, cfg.proposals, ...readByTests()]
  assert.ok(read.some((f) => /^docs\/design\/decisions\//.test(f)), `the decision records the loop's tests cite: ${read}`)
  for (const f of read) assert.equal(isDocument(cfg, f), false, `${f}, which the loop or its tests read, is no document`)
  // No path of a context the declaration names but the documentation's own, and neither the declaration, its glossary
  // nor a file a published part names.
  const table = JSON.parse(fs.readFileSync(path.join(LOOP, 'declaration.json'), 'utf8'))
  assert.ok(table.contexts.some((c) => c.id === 'docs'), "the declaration's documentation context")
  for (const c of table.contexts.filter((c) => c.id !== 'docs')) {
    for (const f of documents) assert.ok(!inGlobs(c.paths, f), `${f} is a path of the ${c.id} context`)
  }
  const named = [table.declaration, table.glossary, ...table.contexts.flatMap((c) => (c.published || []).flatMap((p) => p.paths))]
  for (const f of named) assert.ok(!isDocument(cfg, f) && !documents.some((d) => toRe(f).test(d)), `${f}, which the declaration names, is no document`)
})

test("ac108a: the loop's own files are declared once beside the documents, and the class never takes a file a Rust phase or a test reads", async () => {
  const { isLoopOwn, isDocument, matches } = await import(path.join(LOOP, 'lib.mjs'))
  const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
  const keys = Object.keys(cfg)
  assert.ok(Array.isArray(cfg.loopOwn) && cfg.loopOwn.length, "the config declares the loop's own files, a list of globs")
  assert.equal(keys.indexOf('loopOwn'), keys.indexOf('documents') + 1, 'beside the documents')
  // What the class is for: the loop's scripts, tests, skills and agent, the rules, the epics' index, the loop's epic and
  // the decision records the loop reads.
  const own = [
    '.claude/skills/pinax/loop/gate.mjs',
    '.claude/skills/pinax/loop/config.json',
    '.claude/skills/pinax/test/paths.test.mjs',
    '.claude/skills/pinax/README.md',
    '.claude/skills/pinax/skills/feat/SKILL.md',
    '.claude/agents/pinax-reader.md',
    'AGENTS.md',
    `${cfg.epics}/index.md`,
    `${cfg.epics}/ep16-build-loop.md`,
    cfg.proposals,
    ...cfg.loopPaths.filter((p) => /^docs\/design\/decisions\//.test(p)),
  ]
  for (const f of own) assert.equal(isLoopOwn(cfg, f), true, `${f} is one of the loop's own files`)
  // Never a file a Rust phase reads, whether the checkout holds it or not: the scripts, CI's workflows and actions,
  // Cargo's manifests and lock, the product's crates, the black-box tests, the epic reader, the tools, the Nix files and
  // the flake, the skill the CLI embeds, the declaration and its glossary.
  const never = [
    'scripts/dev',
    'scripts/conformance',
    'scripts/nextest.toml',
    'scripts/check.d/loop',
    'scripts/check.d/prose',
    'scripts/check.d/archcheck',
    'scripts/check.d/tools',
    '.github/workflows/ci.yml',
    '.github/actions/node/action.yml',
    '.github/tools.env',
    'Cargo.toml',
    'Cargo.lock',
    'rust-toolchain.toml',
    'rustfmt.toml',
    '.rustfmt.toml',
    'clippy.toml',
    '.cargo/config.toml',
    '.envrc',
    'crates/pinax-cli/Cargo.toml',
    'crates/pinax-cli/src/main.rs',
    'crates/pinax-lifecycle/templates/AGENTS.md',
    'tests/Cargo.toml',
    'tests/src/lib.rs',
    'tests/tests/prose.rs',
    'tests/fixtures/archcheck/a/AGENTS.md',
    'xtask/src/main.rs',
    'tools/archcheck/src/main.rs',
    'nix/package.nix',
    'flake.nix',
    'flake.lock',
    'skills/pinax/SKILL.md',
    'docs/design/architecture/architecture.toml',
    'docs/design/architecture/glossary.md',
  ]
  const tracked = spawnSync('git', ['ls-files', '-z'], { cwd: CHECKOUT, encoding: 'utf8' }).stdout.split('\0').filter(Boolean)
  const roots = /^(scripts|\.github|\.cargo|crates|tests|xtask|tools|nix|skills)\/|^(Cargo\.(toml|lock)|flake\.(nix|lock)|rust-toolchain(\.toml)?|\.?rustfmt\.toml|clippy\.toml|\.envrc)$/
  // And no file generated from the declaration, which a Rust phase or a test reads: the loop's table, each clippy.toml.
  const generated = [...cfg.generated.filter((g) => !g.includes('*')), 'crates/pinax-cli/clippy.toml', ...tracked.filter((f) => matches(cfg.generated, f))]
  assert.ok(generated.includes('.claude/skills/pinax/loop/declaration.json'), `the loop's table is generated: ${generated}`)
  // Nor any file the declaration names: its glossary and the files its published parts name.
  const table = JSON.parse(fs.readFileSync(path.join(LOOP, 'declaration.json'), 'utf8'))
  const named = [table.declaration, table.glossary, ...table.contexts.flatMap((c) => (c.published || []).flatMap((p) => p.paths))]
  const namedFiles = tracked.filter((f) => matches(named, f))
  for (const f of [...never, ...tracked.filter((f) => roots.test(f)), ...generated, ...named.filter((p) => !p.includes('*')), ...namedFiles]) {
    assert.equal(isLoopOwn(cfg, f), false, `${f}, which a Rust phase or a test reads, is none of the loop's own files`)
  }
  // Each of the loop's own files is one of the loop's paths (so its tests run on it), and none is a document: but the
  // proposals list, which no loop test reads, is no loop path, so a decision on a proposal runs none of the loop's tests.
  for (const f of tracked.filter((f) => isLoopOwn(cfg, f))) {
    if (f === cfg.proposals) assert.equal(matches(cfg.loopPaths, f), false, `${f}, which no loop test reads, is no loop path`)
    else assert.ok(matches(cfg.loopPaths, f), `${f} is one of the loop's paths`)
    assert.equal(isDocument(cfg, f), false, `${f} is no document`)
  }
})
