// The build loop's offline tests of what `scripts/dev check` runs: its Rust phases in shares, the time it writes of
// each, and the checks it runs for what a change touches (documents alone, a doc example or none), driven with a
// stand-in cargo in planted trees, as CI runs it. `scripts/dev test .claude/skills/pinax/test/dev-check.test.mjs`, and
// every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'
import { envOf, passing, BLACK_BOX, FAKE_CARGO, lines, changeTree, EXAMPLE, everyCheck, plantSandbox, plantScan, RUN_BROWSER } from './harness-check.mjs'

const RUNNER = path.join(CHECKOUT, 'scripts/conformance')

// A planted tree: scripts/check.d/<name> for each check ({ body, exec }), and other files as given. The harness, at
// the brief's per-file bound, has no room for the helpers this file shares with check.test.mjs.
const tree = (name, checks, files = {}) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(dir, 'scripts/check.d'), { recursive: true })
  for (const [check, { body, exec = true }] of Object.entries(checks)) {
    const text = `#!/usr/bin/env bash\n# A planted check.\nset -uo pipefail\n${body}\n`
    fs.writeFileSync(path.join(dir, 'scripts/check.d', check), text, { mode: exec ? 0o755 : 0o644 })
  }
  for (const [rel, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true })
    fs.writeFileSync(path.join(dir, rel), text, { mode: rel.endsWith('.mjs') ? 0o644 : 0o755 })
  }
  return dir
}
// The runner, or a check, on a planted tree; a run past 60 s is ended (its status null), so a runner that waits for a
// planted check that never ends fails here rather than hanging the loop's tests.
const run = (dir, argv, extra = {}) => {
  const done = spawnSync(argv[0], argv.slice(1), { cwd: dir, env: envOf(dir, extra), encoding: 'utf8', timeout: 60000 })
  const out = done.stdout || ''
  const err = `${done.stderr || ''}${done.error ? `${done.error}\n` : ''}`
  return { status: done.status, out, err, all: out + err }
}


// The checkout's scripts/dev and its conformance runner in a planted tree, a repository of its own holding a crate with
// a doc example (so the doctests run), with a planted conformance check and a stand-in cargo, run as CI runs it (the
// sandbox a stand-in, the dev shell's tools taken as there).
// What scripts/dev reads a JUnit report with.
const READS_REPORTS = ['.claude/skills/pinax/loop/lib.mjs', '.claude/skills/pinax/loop/vendor/sax.cjs']
const devTree = (name, tests) => {
  const dir = tree(name, { one: { body: 'echo one >> "$D/checks"' } }, {
    'scripts/dev': fs.readFileSync(path.join(CHECKOUT, 'scripts/dev'), 'utf8'),
    'scripts/conformance': fs.readFileSync(RUNNER, 'utf8'),
    'scripts/shares.mjs': fs.readFileSync(path.join(CHECKOUT, 'scripts/shares.mjs'), 'utf8'),
    ...Object.fromEntries([...RUN_BROWSER, ...READS_REPORTS].map((rel) => [rel, fs.readFileSync(path.join(CHECKOUT, rel), 'utf8')])),
    'bin/cargo': FAKE_CARGO,
    'tests/Cargo.toml': BLACK_BOX,
    'target/debug/pinax-schemas': '#!/usr/bin/env bash\necho {}\n',
  })
  plantScan(dir)
  plantSandbox(path.join(dir, 'bin'))
  fs.writeFileSync(path.join(dir, 'listed'), tests.map((t) => `${t}\n`).join(''))
  fs.mkdirSync(path.join(dir, 'xtask/src'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'xtask/src/lib.rs'), '/// ```\n/// assert!(true);\n/// ```\npub fn a() {}\n')
  const init = spawnSync('git', ['init', '-q'], { cwd: dir, encoding: 'utf8' })
  if (init.status !== 0) throw new Error(`setting up the test: git init failed: ${init.stderr}`)
  return dir
}
const dev = (dir, args) => {
  for (const f of ['ran', 'cargo-calls', 'checks']) fs.rmSync(path.join(dir, f), { force: true })
  return run(dir, ['scripts/dev', 'check', ...args], { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
}

test("scripts/dev check --tests-share <i>/<n> runs the i-th of n shares of the workspace's tests, every test in exactly one share", () => {
  const tests = ['a::one', 'a::two', 'b::three', 'b::four', 'c::five']
  const dir = devTree('tests-share', tests)
  const ran = []
  const calls = {}
  for (const share of ['1/2', '2/2']) {
    const done = dev(dir, ['--tests-share', share])
    assert.equal(done.status, 0, done.all)
    assert.doesNotMatch(done.all, /No such file/, 'every script it runs is planted')
    const these = lines(dir, 'ran')
    assert.ok(these.length > 0 && these.length < tests.length, `share ${share} runs some of the tests, not all: ${these}`)
    ran.push(...these)
    calls[share] = { cargo: lines(dir, 'cargo-calls').join('\n'), checks: lines(dir, 'checks') }
  }
  assert.deepEqual([...ran].sort(), [...tests].sort(), 'the shares together run every test once')
  // The build and its share of the tests in each; formatting, clippy and the conformance checks in the first share, the
  // doctests in the last, so no share pays for them twice.
  for (const share of ['1/2', '2/2']) assert.match(calls[share].cargo, /^build /m, `share ${share} builds`)
  assert.match(calls['1/2'].cargo, /^fmt --all --check$/m)
  assert.match(calls['1/2'].cargo, /^clippy /m)
  assert.deepEqual(calls['1/2'].checks, ['one'])
  assert.doesNotMatch(calls['1/2'].cargo, /--doc/)
  assert.match(calls['2/2'].cargo, /^test .*--doc/m)
  assert.doesNotMatch(calls['2/2'].cargo, /^fmt |^clippy /m)
  assert.deepEqual(calls['2/2'].checks, [])

  // With no share, every test and every phase.
  const whole = dev(dir, [])
  assert.equal(whole.status, 0, whole.all)
  assert.deepEqual(lines(dir, 'ran').sort(), [...tests].sort())
  assert.match(lines(dir, 'cargo-calls').join('\n'), /^clippy [\s\S]*^test .*--doc/m)
  assert.deepEqual(lines(dir, 'checks'), ['one'])

  for (const wrong of ['3/2', '0/2', 'x', '1/0']) {
    const refused = dev(dir, ['--tests-share', wrong])
    assert.equal(refused.status, 2, `--tests-share ${JSON.stringify(wrong)}: ${refused.all}`)
  }
})

test("scripts/dev check --junit writes each phase's and each check's own CPU, and the dependencies and the workspace's crates clippy and the build compiled", () => {
  const dir = devTree('phases-written', ['a::one'])
  const rowsOf = () =>
    Object.fromEntries(
      lines(dir, 'junit/phases.tsv')
        .map((l) => l.split('\t'))
        .map(([name, ...rest]) => [name, rest]),
    )
  fs.writeFileSync(path.join(dir, 'compiled'), '3')
  fs.writeFileSync(path.join(dir, 'crates'), '2')
  const cold = dev(dir, ['--junit', 'junit'])
  assert.equal(cold.status, 0, cold.all)
  const rows = rowsOf()
  assert.deepEqual(Object.keys(rows).sort(), ['build', 'clippy', 'doctests', 'formatting', 'scripts/check.d/one', 'tests'])
  for (const [name, [start, end, cpu]] of Object.entries(rows)) {
    assert.ok(Number(end) >= Number(start), `${name}: ${rows[name]}`)
    assert.match(cpu, /^\d+\.\d{3}$/, `${name} has its own CPU in seconds: ${rows[name]}`)
  }
  // Three dependencies and two of the workspace's crates compiled in each of clippy and the build, the fresh ones not
  // counted; no count for a phase that compiles nothing it says.
  assert.deepEqual(rows.clippy.slice(3, 5), ['3', '2'])
  assert.deepEqual(rows.build.slice(3, 5), ['3', '2'])
  for (const name of ['formatting', 'tests', 'doctests', 'scripts/check.d/one']) assert.deepEqual(rows[name].slice(3, 5), ['', ''], `${name}: ${rows[name]}`)
  // Every row ends with the load at its start and its end.
  for (const [name, row] of Object.entries(rows)) assert.equal(row.length, 7, `${name}: ${row}`)

  fs.writeFileSync(path.join(dir, 'compiled'), '0')
  fs.writeFileSync(path.join(dir, 'crates'), '0')
  assert.equal(dev(dir, ['--junit', 'junit']).status, 0)
  assert.deepEqual(rowsOf().build.slice(3, 5), ['0', '0'], 'a warm build that found every crate fresh compiled none')
})

test("ac97a: scripts/dev check on a change of documents alone runs prose and archcheck and no Rust phase, saying what it left out and why", () => {
  const t = changeTree('documents-alone')
  t.commit({ 'docs/design/epics/ep03-a.md': '# EP03: A\n\nA story.\n', 'docs/design/decisions/d-099-a-product-choice.md': '# D-099: A product choice, kept\n', 'README.md': '# Pinax, again\n' }, 'docs: three documents')
  const documentsOnly = (done, why) => {
    assert.equal(done.status, 0, `${why}: ${done.all}`)
    // Nothing of cargo's but what yields archcheck, which its check runs: no formatting, clippy, workspace build or test.
    for (const c of done.cargo) {
      assert.match(c, /^(build|run)\b.*-p archcheck\b/, `${why}: cargo yields archcheck alone: ${done.cargo}`)
      assert.doesNotMatch(c, /pinax-cli|--workspace/, `${why}: ${c}`)
    }
    assert.deepEqual(done.tests, [], `${why}: no test of the workspace`)
    assert.deepEqual(done.loop, [], `${why}: no loop test`)
    assert.deepEqual(done.checks, ['archcheck'], `${why}: archcheck runs, tools does not`)
    assert.match(done.all, /== scripts\/check\.d\/prose$/m, `${why}: prose runs`)
    for (const p of ['formatting', 'clippy', 'tests', 'doctests']) assert.ok(!done.phases.includes(p), `${why}: no ${p} phase: ${done.phases}`)
    // What it left out, each on a line that says why: the change touches documents alone.
    const said = done.all.split('\n').filter((l) => /left out/.test(l) && /documents alone/.test(l)).join('\n')
    for (const what of ['formatting', 'clippy', 'build', 'tests', 'doctests', 'check.d/tools', 'check.d/loop']) {
      assert.ok(said.includes(what), `${why}: says it left out ${what} because the change touches documents alone: ${done.all}`)
    }
  }
  documentsOnly(t.check(), 'against where HEAD left origin/main')
  // CI's form: the range a push made.
  documentsOnly(t.check('--since', 'HEAD~1'), 'the range since HEAD~1')
  // Documents changed in the working tree alone, tracked or not.
  t.write('docs/design/epics/ep03-a.md', '# EP03: A\n\nA story, edited.\n')
  t.write('docs/design/decisions/d-100-another-choice.md', '# D-100: Another choice\n')
  documentsOnly(t.check(), "documents in the working tree")
  // The documents' checks decide its status: a failing prose or archcheck fails it.
  t.write('docs/design/architecture/notes.md', 'Notes, after ST12.\n')
  const prose = t.check()
  assert.notEqual(prose.status, 0, `prose's failure fails the check: ${prose.all}`)
  assert.match(prose.all, /prose: a story id in a living document/)
  fs.rmSync(path.join(t.work, 'docs/design/architecture/notes.md'))
  fs.writeFileSync(path.join(t.dir, 'archcheck-fails'), '')
  const arch = t.check()
  assert.notEqual(arch.status, 0, `archcheck's failure fails the check: ${arch.all}`)
  assert.match(arch.all, /archcheck: A1 crossed/)
})

test("ac97a: the documents are the loop config's: the check follows the list it declares", () => {
  const t = changeTree('documents-declared', (cfg) => Object.assign(cfg, { documents: ['notes/*.md'] }))
  t.commit({ 'notes/a.md': 'A note.\n' }, 'docs: a note')
  const note = t.check()
  assert.equal(note.status, 0, note.all)
  assert.match(note.all, /documents alone/)
  assert.deepEqual(note.tests, [], 'no test runs for a document the config names')
  t.commit({ 'docs/design/epics/ep03-a.md': '# EP03: A\n\nA story.\n' }, 'docs: an epic')
  everyCheck(t.check(), 'an epic the config no longer names')
})

test('ac97b: a change that touches any file outside the documents runs every check', () => {
  // Whole checks show scripts/dev runs every check on the verdict to run; the other edges are the verdict itself.
  const t = changeTree('every-check')
  const runs = (why, ...args) => assert.match(t.touches(...args), /^all: /, why)
  everyCheck(t.check(), 'a change of nothing')
  t.commit({ 'docs/design/epics/ep03-a.md': '# EP03: A\n\nA story.\n' }, 'docs: an epic')
  // A file outside the class in the working tree, tracked or not, beside committed documents; with --since too.
  t.write('crates/pinax-kernel/src/new.rs', 'pub fn new() {}\n')
  everyCheck(t.check(), 'an untracked crate file beside a document')
  fs.rmSync(path.join(t.work, 'crates/pinax-kernel/src/new.rs'))
  t.write('crates/pinax-kernel/src/lib.rs', 'pub fn kernel() { }\n')
  runs('a crate file changed in the working tree')
  runs('a crate file changed in the working tree, beside the range since HEAD~1 of a document', '--since', 'HEAD~1')
  t.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): a change')
  runs('a crate file committed beside a document')
  // The range is the one given, not origin/main's: a crate commit pushed to origin, then a document committed.
  t.sh(['git', 'push', '-q', 'origin', 'HEAD:main'])
  t.commit({ 'README.md': '# Pinax, again\n' }, 'docs: the readme')
  assert.match(t.touches(), /^documents: /, 'against origin/main, documents alone')
  everyCheck(t.check('--since', 'HEAD~2'), 'the range since HEAD~2, the pushed crate commit within it')
  // A crate file moved to a document's path is a change of the crate.
  t.sh(['git', 'mv', 'crates/pinax-kernel/src/lib.rs', 'docs/design/decisions/d-101-moved.md'])
  t.commit({}, 'docs: a crate file moved')
  runs('a crate file moved to a document', '--since', 'HEAD~1')
  runs('a crate file moved to a document, against origin/main')
  // The loop's own epic is no document: it is one of the loop's own files.
  t.commit({ 'docs/design/epics/ep16-build-loop.md': '# EP16: The build loop\n\nA story.\n' }, 'docs(build): a loop story')
  assert.match(t.touches('--since', 'HEAD~1'), /^loop: /, "the loop's epic")
  // Where it cannot tell what the change touches, every check runs.
  runs('a base it cannot read', '--since', '0123456789abcdef0123456789abcdef01234567')
  t.sh(['git', 'update-ref', '-d', 'refs/remotes/origin/main'])
  runs('no origin/main')
})

// The doctests' phase, from the cargo calls and the phases timed.
const doctestsRan = (done) => done.cargo.some((c) => /^test .*--doc/.test(c)) && done.phases.includes('doctests')
const doctestsLeftOut = (done, why) => {
  assert.ok(!done.cargo.some((c) => /--doc\b/.test(c)), `${why}: no doctest built or run: ${done.cargo}`)
  assert.ok(!done.phases.includes('doctests'), `${why}: no doctests phase: ${done.phases}`)
  assert.ok(
    done.all.split('\n').some((l) => /doctests/.test(l) && /left out/.test(l) && /no crate holds a doc example/.test(l)),
    `${why}: says it left the doctests out because no crate holds a doc example: ${done.all}`,
  )
}

test('ac99a: scripts/dev check on a workspace whose crates hold no doc example runs no doctests and builds none, saying so and why', () => {
  const t = changeTree('no-doc-example')
  t.sh(['git', 'rm', '-q', 'crates/pinax-kernel/src/example.rs'])
  // Doc comments without a code block, a fence in an ordinary comment and in a string, and examples where no crate
  // reads them: an ignored folder's Rust and a Markdown file no crate includes.
  t.commit(
    {
      'crates/pinax-kernel/src/lib.rs': '//! The kernel.\n\n/// Text, and `inline code`.\n///\n/// - a list item\npub fn kernel() {}\n',
      'crates/pinax-pages/src/lib.rs': '// ```\n// not a doc comment\n// ```\npub const FENCE: &str = "```";\n#[doc(hidden)]\npub fn hidden() {}\n',
      'crates/pinax-pages/README.md': '# Pages\n\n```rust\nassert!(true);\n```\n',
    },
    'feat(kernel): docs without examples',
  )
  t.write('tmp/scratch/planted.rs', '/// ```\n/// assert!(true);\n/// ```\npub fn planted() {}\n')
  const whole = t.check()
  assert.equal(whole.status, 0, whole.all)
  assert.match(whole.cargo.join('\n'), /^nextest run /m, 'the tests run')
  doctestsLeftOut(whole, 'the whole check')
  // CI's last share, where the doctests ran.
  const last = t.check('--tests-share', '2/2')
  assert.equal(last.status, 0, last.all)
  doctestsLeftOut(last, 'the last share')
})

test('ac99b: a crate that holds a doc example has it run by scripts/dev check, and a failing example fails the check', () => {
  const t = changeTree('doc-example')
  everyCheck(t.check(), 'a doc example in a fenced block of a /// comment')
  assert.ok(doctestsRan(t.check('--tests-share', '2/2')), 'the last share runs the doctests')
  t.sh(['git', 'rm', '-q', 'crates/pinax-kernel/src/example.rs'])
  t.commit({}, 'refactor(kernel): no example')
  doctestsLeftOut(t.check(), 'no example left')
  // Each way rustdoc finds an example, in any of the workspace's crates. Whole checks of one form show scripts/dev acts
  // on the scan's verdict; every form, committed and not, is the verdict itself.
  assert.equal(t.mayHoldExample(), false, 'no example left')
  const checkedWhole = "a tilde fence in a crate's //! comment"
  const forms = {
    "a tilde fence in a crate's //! comment": ['tools/archcheck/src/lib.rs', '//! The check.\n//!\n//! ~~~rust\n//! assert!(true);\n//! ~~~\n'],
    'an indented fence': ['crates/pinax-kernel/src/lib.rs', 'pub struct K;\nimpl K {\n    /// One.\n    ///\n    ///   ```\n    ///   assert!(true);\n    ///   ```\n    pub fn one() {}\n}\n'],
    'an indented code block': ['tests/src/lib.rs', '/// The harness.\n///\n///     let x = 1;\n///     assert_eq!(x, 1);\npub fn harness() {}\n'],
    'a block doc comment': ['xtask/src/lib.rs', '/**\n * Epics.\n *\n * ```\n * assert!(true);\n * ```\n */\npub fn epics() {}\n'],
    'a doc attribute that includes a file': ['crates/pinax-pages/src/lib.rs', '#![doc = include_str!("../README.md")]\n'],
    'a doc attribute': ['crates/pinax-pages/src/lib.rs', '#[doc = "```\\nassert!(true);\\n```"]\npub fn pages() {}\n'],
    'a fence that opens a list item': ['crates/pinax-kernel/src/lib.rs', '/// Steps:\n///\n/// - ```\n///   assert!(true);\n///   ```\npub fn one() {}\n'],
    'a fence in a blockquote': ['crates/pinax-kernel/src/lib.rs', '/// Quoted:\n///\n/// > ```\n/// > assert!(true);\n/// > ```\npub fn one() {}\n'],
    'a doc attribute rustfmt split over lines': [
      'crates/pinax-pages/src/lib.rs',
      '#![cfg_attr(\n    feature = "a-long-feature-name",\n    doc = include_str!("../README.md")\n)]\n',
    ],
  }
  // A fence whose info string marks an example rustdoc still compiles or runs.
  for (const info of ['no_run', 'should_panic', 'compile_fail', 'rust,ignore', 'edition2021']) {
    forms[`a fence marked ${info}`] = ['crates/pinax-kernel/src/lib.rs', `/// One.\n///\n/// \`\`\`${info}\n/// panic!();\n/// \`\`\`\npub fn one() {}\n`]
  }
  for (const [form, [rel, text]] of Object.entries(forms)) {
    const had = fs.existsSync(path.join(t.work, rel)) ? fs.readFileSync(path.join(t.work, rel), 'utf8') : null
    t.write(rel, text)
    assert.ok(t.mayHoldExample(), `${form} (${rel}, not yet committed): the scan finds it`)
    if (form === checkedWhole) {
      const pending = t.check()
      assert.equal(pending.status, 0, `${form}: ${pending.all}`)
      assert.ok(doctestsRan(pending), `${form} (${rel}, not yet committed): the doctests run: ${pending.cargo}`)
    }
    // Committed, in a clean tree, as CI checks a pull request: its last share, over the range the push made.
    t.commit({ [rel]: text }, `feat: ${form}`)
    assert.ok(t.mayHoldExample(), `${form} (${rel}, committed): the scan finds it`)
    if (form === checkedWhole) {
      const committed = t.check('--since', 'HEAD~1', '--tests-share', '2/2')
      assert.equal(committed.status, 0, `${form}: ${committed.all}`)
      assert.ok(doctestsRan(committed), `${form} (${rel}, committed): CI's last share runs the doctests: ${committed.cargo}`)
    }
    if (had === null) t.sh(['git', 'rm', '-q', rel])
    else t.write(rel, had)
    t.commit(had === null ? {} : { [rel]: had }, `revert: ${form}`)
    // Each form is found by itself: with it taken out again, none is.
    assert.equal(t.mayHoldExample(), false, `${form} taken out again`)
  }
  // scripts/dev asks the scan and keeps none of its own: a scan that answers none leaves the doctests out, whatever a
  // crate holds.
  const scan = path.join(t.work, 'scripts/doc-examples')
  const real = fs.readFileSync(scan, 'utf8')
  t.write('crates/pinax-kernel/src/example.rs', EXAMPLE)
  fs.writeFileSync(scan, '#!/usr/bin/env bash\nexit 1\n')
  doctestsLeftOut(t.check(), 'a scan that answers none')
  fs.writeFileSync(scan, real)
  // A failing example fails the check, its failure printed.
  t.commit({ 'crates/pinax-kernel/src/example.rs': EXAMPLE }, 'feat(kernel): an example')
  fs.writeFileSync(path.join(t.dir, 'doctests-fail'), '')
  for (const args of [[], ['--tests-share', '2/2']]) {
    const failed = t.check(...args)
    assert.notEqual(failed.status, 0, `a failing example fails the check (${args}): ${failed.all}`)
    assert.match(failed.all, /test result: FAILED/)
  }
})

test('AC150b: a change to the specs alone that adds a picture or changes the guide runs the documents checks and no test, and one with code beside it runs every check', () => {
  const t = changeTree('documents-pictures')
  t.commit({ 'docs/design/web-app/day-light.png': 'pixels', 'docs/design/web-app/guide.md': '# The guide\n', 'docs/design/epics/ep03-a.md': '# EP03: A\n\nA story.\n' }, 'docs(web): a picture')
  assert.match(t.touches(), /^documents: /)
  // CI's form: the range a pull request made.
  assert.match(t.touches('--since', 'HEAD~1'), /^documents: /)
  const done = t.check()
  assert.equal(done.status, 0, done.all)
  assert.deepEqual([done.tests, done.loop, done.checks], [[], [], ['archcheck']], done.all)
  t.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() { }\n' }, 'feat(kernel): a change')
  assert.match(t.touches(), /^all: /)
})

test("ac158h: scripts/dev compile compiles what the full check does, clippy's part and the tests', and runs no test and no check", () => {
  const t = changeTree('compile')
  // The web app, its packages installed and its build made by stand-ins that note when.
  for (const rel of ['src/main.ts', 'index.html', 'package.json', 'package-lock.json', 'vite.config.ts', 'tsconfig.json']) t.write(`web/${rel}`, `${rel}\n`)
  t.write('bin/npm', '#!/usr/bin/env bash\necho "npm $1" >> "$D/cargo-calls"\nmkdir -p web/node_modules/.bin\nprintf \'#!/usr/bin/env bash\\necho vite >> "$D/cargo-calls"\\nmkdir -p dist && echo app > dist/index.html\\n\' > web/node_modules/.bin/vite\nchmod +x web/node_modules/.bin/vite\n', 0o755)
  const run = () => {
    fs.rmSync(path.join(t.dir, 'cargo-calls'), { force: true })
    const env = envOf(t.dir, { PATH: `${path.join(t.work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
    const done = spawnSync('scripts/dev', ['compile'], { cwd: t.work, env, encoding: 'utf8', timeout: 60000 })
    return { status: done.status, all: `${done.stdout}${done.stderr}`, cargo: lines(t.dir, 'cargo-calls').filter((c) => !/^fetch\b/.test(c)) }
  }
  // Each call the full check compiles by, its JSON messages' format aside.
  const plain = (calls) => calls.map((c) => c.replace('--message-format=json-render-diagnostics ', '')).filter((c) => /^(clippy|build) /.test(c))
  const whole = t.check()
  assert.equal(whole.status, 0, whole.all)
  for (const made of ['dist', 'node_modules']) fs.rmSync(path.join(t.work, 'web', made), { recursive: true })
  const done = run()
  assert.equal(done.status, 0, done.all)
  assert.deepEqual(plain(done.cargo), plain(whole.cargo))
  // The app is built before what holds it is compiled.
  assert.deepEqual(done.cargo.slice(0, 2), ['npm ci', 'vite'])
  const tests = done.cargo.filter((c) => c.startsWith('nextest '))
  // The tests as the check runs them, and the black-box ones as `test` runs them alone, whose dependencies cargo compiles
  // apart: the first thing a build runs.
  assert.deepEqual(tests.map((c) => /^nextest run .*--offline (.*) --no-run$/.exec(c)?.[1]), ['--workspace', '-p pinax-spec'], String(done.cargo))
  assert.ok(!done.cargo.some((c) => /^(fmt|test) /.test(c)), String(done.cargo))
  assert.deepEqual(lines(t.dir, 'checks').length, 2, "none but the full check's")
  // One that does not compile fails.
  fs.writeFileSync(path.join(t.dir, 'clippy-fails'), '')
  assert.notEqual(run().status, 0)
})

test('ac203b: scripts/dev check fails when an action is named by anything but a full commit, with the file and the line the linter names', () => {
  const t = changeTree('an-action-not-pinned')
  const check = path.join(CHECKOUT, 'scripts/check.d/actions')
  assert.ok(fs.existsSync(check), 'the check is one of those scripts/dev check runs')
  t.write('scripts/check.d/actions', fs.readFileSync(check, 'utf8'), 0o755)
  // A stand-in for the linter, which CI's loop job has not: tests/tests/action_pins.rs holds the check to the real one.
  t.write('bin/pinact', `#!/usr/bin/env bash
found=$(grep -rnE 'uses: [^.]' .github/workflows | grep -vE '@[0-9a-f]{40}( |$)') || exit 0
echo "ERROR action can't be pinned: $found" >&2
exit 2
`, 0o755)
  const uses = (ref) => ({ '.github/workflows/a.yml': `on: push\njobs:\n  one:\n    steps:\n      - uses: actions/checkout@${ref}\n` })
  t.commit(uses('11d5960a326750d5838078e36cf38b85af677262 # v4'), 'ci: an action, pinned')
  everyCheck(t.check(), 'each action pinned')
  t.commit(uses('v4'), 'ci: an action, by its version')
  const done = t.check()
  assert.notEqual(done.status, 0, done.all)
  assert.match(done.all, /== scripts\/check\.d\/actions$/m)
  assert.match(done.all, /\.github\/workflows\/a\.yml:5\b/)
})

test('ac200f: scripts/dev test --repeat <n> runs each test n times, says of each that failed how often it did, and fails when one did', () => {
  const dir = devTree('repeated', ['web::steady', 'web::hasty', 'web::never', 'web::other'])
  fs.mkdirSync(path.join(dir, 'tests/tests'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'tests/tests/web.rs'), '')
  const repeated = (...args) => {
    fs.rmSync(path.join(dir, 'ran'), { force: true })
    return run(dir, ['scripts/dev', 'test', ...args], { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
  }
  const times = () => lines(dir, 'ran').reduce((ran, t) => ({ ...ran, [t]: (ran[t] ?? 0) + 1 }), {})
  // The runs a planted test fails in: a name, then the number of each.
  fs.writeFileSync(path.join(dir, 'fails-in'), 'web::hasty 2 5\nweb::never 1 2 3 4 5 6\n')
  const failed = repeated('--repeat', '6', 'tests/tests/web.rs')
  assert.notEqual(failed.status, 0, failed.all)
  assert.deepEqual(times(), { 'web::steady': 6, 'web::hasty': 6, 'web::never': 6, 'web::other': 6 })
  const said = failed.all.split('\n')
  assert.ok(said.some((l) => /web::hasty/.test(l) && /\b2 of 6\b/.test(l)), `how often it failed: ${failed.all}`)
  assert.ok(said.some((l) => /web::never/.test(l) && /\b6 of 6\b/.test(l)), `how often it failed: ${failed.all}`)
  assert.ok(!said.some((l) => /web::(steady|other)/.test(l) && /\bof 6\b/.test(l)), `none that passed is named: ${failed.all}`)

  // Those named alone, and a run in which none failed.
  const passed = repeated('--repeat', '3', 'tests/tests/web.rs::steady', 'tests/tests/web.rs::other')
  assert.equal(passed.status, 0, passed.all)
  assert.deepEqual(times(), { 'web::steady': 3, 'web::other': 3 })
  // One that fails in none of its runs.
  assert.equal(repeated('--repeat', '1', 'tests/tests/web.rs::hasty').status, 0)

  for (const wrong of ['0', 'x', '-1', '1.5']) {
    const refused = repeated('--repeat', wrong, 'tests/tests/web.rs')
    assert.equal(refused.status, 2, `--repeat ${wrong}: ${refused.all}`)
    assert.deepEqual(times(), {}, `--repeat ${wrong} runs nothing`)
  }
})

test("ac200f: the loop's own tests are repeated as the others are", () => {
  const dir = devTree('repeated-loop', ['a::one'])
  fs.mkdirSync(path.join(dir, '.claude/skills/pinax/test'), { recursive: true })
  const file = '.claude/skills/pinax/test/some.test.mjs'
  const once = "fs.readFileSync(process.env.D + '/ran', 'utf8').split('hasty').length === 3"
  fs.writeFileSync(
    path.join(dir, file),
    `${passing('steady')}test('hasty passes but once', () => { fs.appendFileSync(process.env.D + '/ran', 'hasty\\n'); if (${once}) throw new Error('too soon') })\n`,
  )
  const done = run(dir, ['scripts/dev', 'test', '--repeat', '4', file], { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
  assert.notEqual(done.status, 0, done.all)
  assert.equal(lines(dir, 'ran').filter((t) => t === 'steady').length, 4, done.all)
  assert.ok(done.all.split('\n').some((l) => /hasty passes but once/.test(l) && /\b1 of 4\b/.test(l)), done.all)
  assert.ok(!done.all.split('\n').some((l) => /steady/.test(l) && /\bof 4\b/.test(l)), done.all)
})

test('ac200f: both kinds of test are repeated in one call, each failure counted, beside a JUnit report of the run', () => {
  const dir = devTree('repeated-both', ['web::hasty', 'web::steady'])
  fs.mkdirSync(path.join(dir, 'tests/tests'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'tests/tests/web.rs'), '')
  fs.mkdirSync(path.join(dir, '.claude/skills/pinax/test'), { recursive: true })
  const file = '.claude/skills/pinax/test/some.test.mjs'
  const both = (loop, rust) => {
    fs.rmSync(path.join(dir, 'ran'), { force: true })
    fs.writeFileSync(path.join(dir, file), loop === 'fails' ? "import { test } from 'node:test'\ntest('slips', () => { throw new Error('too soon') })\n" : passing('slips'))
    fs.writeFileSync(path.join(dir, 'fails-in'), rust === 'fails' ? 'web::hasty 3\n' : '')
    const done = run(dir, ['scripts/dev', 'test', '--junit', 'junit.xml', '--repeat', '3', file, 'tests/tests/web.rs'], { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
    return { ...done, ran: lines(dir, 'ran'), report: fs.readFileSync(path.join(dir, 'junit.xml'), 'utf8') }
  }
  const counted = (done, name, times) => done.all.split('\n').some((l) => l.includes(name) && l.includes(`${times} of 3`))
  for (const [loop, rust] of [['fails', 'passes'], ['passes', 'fails'], ['passes', 'passes']]) {
    const done = both(loop, rust)
    const why = `the loop's ${loop}, the other ${rust}: ${done.all}`
    assert.equal(done.status !== 0, loop === 'fails' || rust === 'fails', why)
    assert.deepEqual([counted(done, 'slips', 3), counted(done, 'web::hasty', 1)], [loop === 'fails', rust === 'fails'], why)
    assert.equal(done.ran.filter((t) => t === 'web::steady').length, 3, why)
    for (const name of ['slips', 'web::hasty', 'web::steady']) assert.equal(done.report.split(`<testcase name="${name}`).length - 1, 3, `${name} in the report: ${why}`)
  }
})

test("ac200f: when the others do not build, the report asked for has the loop's tests that ran, and none is left beside it", () => {
  const dir = devTree('repeated-unbuilt', ['web::steady'])
  fs.mkdirSync(path.join(dir, 'tests/tests'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'tests/tests/web.rs'), '')
  fs.writeFileSync(path.join(dir, 'build-fails'), '')
  const file = '.claude/skills/pinax/test/some.test.mjs'
  fs.mkdirSync(path.join(dir, path.dirname(file)), { recursive: true })
  fs.writeFileSync(path.join(dir, file), passing('slips'))
  const done = run(dir, ['scripts/dev', 'test', '--junit', 'out/junit.xml', '--repeat', '2', file, 'tests/tests/web.rs'], { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
  assert.equal(done.status, 101, done.all)
  assert.doesNotMatch(done.all, /No test failed/)
  assert.deepEqual(fs.readdirSync(path.join(dir, 'out')), ['junit.xml'])
  assert.equal(fs.readFileSync(path.join(dir, 'out/junit.xml'), 'utf8').split('<testcase name="slips').length - 1, 2)
})

test('ac200f: two tests of one name in two files are counted each by itself', () => {
  const dir = devTree('repeated-namesakes', ['a::one'])
  const folder = '.claude/skills/pinax/test'
  fs.mkdirSync(path.join(dir, folder), { recursive: true })
  for (const name of ['one', 'two']) fs.writeFileSync(path.join(dir, folder, `${name}.test.mjs`), "import { test } from 'node:test'\ntest('a > b', () => { throw new Error('too soon') })\n")
  const done = run(dir, ['scripts/dev', 'test', '--repeat', '2', folder], { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
  const said = done.all.split('\n').filter((l) => l.includes('2 of 2'))
  for (const name of ['one', 'two']) assert.equal(said.filter((l) => l.includes(`${name}.test.mjs`) && l.includes('a > b')).length, 1, done.all)
})

test("ac200f: AGENTS.md's line for the command has it", () => {
  const said = fs.readFileSync(path.join(CHECKOUT, 'AGENTS.md'), 'utf8').split('\n- ').find((l) => l.startsWith('`scripts/dev test '))
  assert.match(said, /^`scripts\/dev test [^`]*--repeat <n>[^`]*<path>…`/)
})
