// The build loop's offline tests of what `scripts/dev check` runs: its Rust phases in shares, the time it writes of
// each, and the checks it runs for what a change touches (documents alone, a doc example or none), driven with a
// stand-in cargo in planted trees, as CI runs it. `scripts/dev test .claude/skills/pinax/test/dev-check.test.mjs`, and
// every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT, LOOP } from './harness.mjs'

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
// The environment a planted run sees: none of this run's own test runner's or check's variables (a nested node --test
// would otherwise report to this run, and a report or a phase's time would land in the real check's folder).
const envOf = (dir, extra = {}) => {
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(NODE_TEST|CHECK_|LOOP_|PINAX_)/.test(k)) delete env[k]
  return { ...env, D: dir, ...extra }
}
// The runner, or a check, on a planted tree; a run past 60 s is ended (its status null), so a runner that waits for a
// planted check that never ends fails here rather than hanging the loop's tests.
const run = (dir, argv, extra = {}) => {
  const done = spawnSync(argv[0], argv.slice(1), { cwd: dir, env: envOf(dir, extra), encoding: 'utf8', timeout: 60000 })
  const out = done.stdout || ''
  const err = `${done.stderr || ''}${done.error ? `${done.error}\n` : ''}`
  return { status: done.status, out, err, all: out + err }
}
const passing = (name) =>
  `import fs from 'node:fs'\nimport { test } from 'node:test'\ntest('${name} passes', () => { fs.appendFileSync(process.env.D + '/ran', '${name}\\n') })\n`


// A stand-in for cargo, logged a call a line in $D/cargo-calls: `nextest run` runs the planted tests ($D/tests, a name a
// line) as nextest's `--partition count:<i>/<n>` assigns them, round-robin (the k-th test, from 0, to share k mod n + 1),
// each test it runs appended to $D/ran; `clippy` and `build` asked for JSON messages print, as cargo does, a fresh
// dependency and a fresh workspace crate, as many workspace crates compiled as $D/crates says and as many dependencies
// compiled as $D/compiled says (none without them); `test --doc` fails while $D/doctests-fail is there, as a failing doc
// example fails it; every other command does nothing.
const FAKE_CARGO = `#!/usr/bin/env bash
echo "$*" >> "$D/cargo-calls"
if [[ $1 == test && " $* " == *" --doc "* && -e $D/doctests-fail ]]; then
  echo "---- crates/pinax-kernel/src/example.rs - one (line 3) stdout ----"
  echo "test result: FAILED. 0 passed; 1 failed"
  exit 101
fi
if [[ $1 == clippy || $1 == build ]] && [[ " $* " == *" --message-format=json-render-diagnostics "* ]]; then
  echo '{"reason":"compiler-artifact","package_id":"registry+https://github.com/rust-lang/crates.io-index#fresh@1.0.0","fresh":true}'
  echo '{"reason":"compiler-artifact","package_id":"path+file:///w/crates/pinax-fresh#0.1.0","fresh":true}'
  for ((c = 0; c < $(cat "$D/crates" 2>/dev/null || echo 0); c++)); do
    echo '{"reason":"compiler-artifact","package_id":"path+file:///w/crates/pinax-c'$c'#0.1.0","fresh":false}'
  done
  for ((c = 0; c < $(cat "$D/compiled" 2>/dev/null || echo 0); c++)); do
    echo '{"reason":"compiler-artifact","package_id":"registry+https://github.com/rust-lang/crates.io-index#dep'$c'@1.0.0","fresh":false}'
  done
  echo '{"reason":"build-finished","success":true}'
fi
[[ $1 == nextest ]] || exit 0
i=1 n=1 args=("$@")
for ((a = 0; a < \${#args[@]}; a++)); do
  part=
  [[ \${args[a]} == --partition ]] && part=\${args[a + 1]}
  [[ \${args[a]} == --partition=* ]] && part=\${args[a]#--partition=}
  if [[ -n $part ]]; then
    [[ $part =~ ^count:([0-9]+)/([0-9]+)$ ]] || exit 3
    i=\${BASH_REMATCH[1]} n=\${BASH_REMATCH[2]}
  fi
done
k=0
while read -r t; do
  if ((k % n == i - 1)); then echo "$t" >> "$D/ran"; fi
  k=$((k + 1))
done < "$D/tests"
`
// The checkout's scripts/dev and its conformance runner in a planted tree, a repository of its own holding a crate with
// a doc example (so the doctests run), with a planted conformance check and a stand-in cargo, run as CI runs it (no
// sandbox; the dev shell's tools taken as there).
const devTree = (name, tests) => {
  const dir = tree(name, { one: { body: 'echo one >> "$D/checks"' } }, {
    'scripts/dev': fs.readFileSync(path.join(CHECKOUT, 'scripts/dev'), 'utf8'),
    'scripts/conformance': fs.readFileSync(RUNNER, 'utf8'),
    'bin/cargo': FAKE_CARGO,
    'target/debug/pinax-schemas': '#!/usr/bin/env bash\necho {}\n',
  })
  fs.writeFileSync(path.join(dir, 'tests'), tests.map((t) => `${t}\n`).join(''))
  fs.mkdirSync(path.join(dir, 'xtask/src'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'xtask/src/lib.rs'), '/// ```\n/// assert!(true);\n/// ```\npub fn a() {}\n')
  const init = spawnSync('git', ['init', '-q'], { cwd: dir, encoding: 'utf8' })
  if (init.status !== 0) throw new Error(`setting up the test: git init failed: ${init.stderr}`)
  return dir
}
const lines = (dir, file) => (fs.existsSync(path.join(dir, file)) ? fs.readFileSync(path.join(dir, file), 'utf8').split('\n').filter(Boolean) : [])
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

// A clone whose origin's main holds the checkout's scripts/dev, its runner, its conformance checks (tools a stand-in,
// since the real one reads the dev shell's pins) and its loop, beside a crate file, the documents of each kind and the
// loop's epic; with a stand-in cargo, an archcheck that notes it ran, and one loop test. Its check runs as CI runs it.
const GIT_ENV = {
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_AUTHOR_NAME: 'Test',
  GIT_AUTHOR_EMAIL: 'test@example.invalid',
  GIT_COMMITTER_NAME: 'Test',
  GIT_COMMITTER_EMAIL: 'test@example.invalid',
}
const changeTree = (name, tweak = null) => {
  const dir = path.join(BASE, name)
  const work = path.join(dir, 'work')
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(dir, { recursive: true })
  const sh = (argv, cwd = work) => {
    const done = spawnSync(argv[0], argv.slice(1), { cwd, env: envOf(dir, GIT_ENV), encoding: 'utf8' })
    if (done.status !== 0) throw new Error(`setting up the test: ${argv.join(' ')} failed: ${done.stderr}`)
    return done.stdout.trim()
  }
  const write = (rel, text, mode = 0o644) => {
    fs.mkdirSync(path.dirname(path.join(work, rel)), { recursive: true })
    fs.writeFileSync(path.join(work, rel), text, { mode })
  }
  sh(['git', 'init', '-q', '--bare', '-b', 'main', path.join(dir, 'remote.git')], dir)
  sh(['git', 'clone', '-q', path.join(dir, 'remote.git'), work], dir)
  fs.cpSync(LOOP, path.join(work, '.claude/skills/pinax/loop'), { recursive: true })
  if (tweak) {
    const cfg = JSON.parse(fs.readFileSync(path.join(LOOP, 'config.json'), 'utf8'))
    tweak(cfg)
    write('.claude/skills/pinax/loop/config.json', JSON.stringify(cfg, null, 2))
  }
  for (const rel of ['scripts/dev', 'scripts/conformance', 'scripts/check.d/prose', 'scripts/check.d/archcheck', 'scripts/check.d/loop']) {
    write(rel, fs.readFileSync(path.join(CHECKOUT, rel), 'utf8'), 0o755)
  }
  write('scripts/check.d/tools', '#!/usr/bin/env bash\necho tools >> "$D/checks"\n', 0o755)
  write('.claude/skills/pinax/test/one.test.mjs', passing('one'))
  write('crates/pinax-kernel/src/lib.rs', 'pub fn kernel() {}\n')
  // A crate that holds a doc example, which the doctests run.
  write('crates/pinax-kernel/src/example.rs', EXAMPLE)
  write('docs/design/epics/ep03-a.md', '# EP03: A\n')
  write('docs/design/epics/ep16-build-loop.md', '# EP16: The build loop\n')
  write('docs/design/decisions/d-099-a-product-choice.md', '# D-099: A product choice\n')
  write('README.md', '# Pinax\n')
  write('.gitignore', 'tmp/\ntarget/\nbin/\njunit/\n')
  sh(['git', 'add', '.'])
  sh(['git', 'commit', '-q', '-m', 'chore: the start'])
  sh(['git', 'push', '-q', 'origin', 'main'])
  write('bin/cargo', FAKE_CARGO, 0o755)
  write('target/debug/pinax-schemas', '#!/usr/bin/env bash\necho {}\n', 0o755)
  // archcheck notes it ran, and fails while $D/archcheck-fails is there.
  write('target/debug/archcheck', '#!/usr/bin/env bash\necho archcheck >> "$D/checks"\n[[ ! -e "$D/archcheck-fails" ]] || { echo "archcheck: A1 crossed"; exit 1; }\n', 0o755)
  fs.writeFileSync(path.join(dir, 'tests'), 'a::one\n')
  const commit = (files, subject) => {
    for (const [rel, text] of Object.entries(files)) write(rel, text)
    if (Object.keys(files).length) sh(['git', 'add', ...Object.keys(files)])
    sh(['git', 'commit', '-q', '-m', subject])
  }
  // scripts/dev check: its status and output, cargo's calls, the conformance checks that noted they ran, which loop
  // tests ran, and the phases it timed.
  const check = (...args) => {
    for (const f of ['ran', 'cargo-calls', 'checks']) fs.rmSync(path.join(dir, f), { force: true })
    fs.rmSync(path.join(work, 'junit'), { recursive: true, force: true })
    const done = spawnSync('scripts/dev', ['check', '--junit', 'junit', ...args], {
      cwd: work,
      env: envOf(dir, { ...GIT_ENV, PATH: `${path.join(work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' }),
      encoding: 'utf8',
      timeout: 60000,
    })
    const out = `${done.stdout || ''}${done.stderr || ''}${done.error ? `${done.error}\n` : ''}`
    const ran = lines(dir, 'ran')
    return {
      status: done.status,
      all: out,
      cargo: lines(dir, 'cargo-calls').filter((c) => !/^fetch\b/.test(c)),
      checks: lines(dir, 'checks').sort(),
      tests: ran.filter((t) => t.includes('::')),
      loop: ran.filter((t) => !t.includes('::')),
      phases: lines(work, 'junit/phases.tsv').map((l) => l.split('\t')[0]),
    }
  }
  // What touches.mjs --documents answers here, the verdict scripts/dev check acts on: its first line.
  const touches = (...args) =>
    spawnSync('node', ['.claude/skills/pinax/loop/touches.mjs', '--documents', ...args], { cwd: work, env: envOf(dir, GIT_ENV), encoding: 'utf8' }).stdout.split('\n')[0]
  return { dir, work, sh, write, commit, check, touches }
}
const EXAMPLE = '/// One.\n///\n/// ```\n/// assert_eq!(pinax_kernel::one(), 1);\n/// ```\npub fn one() -> u8 {\n    1\n}\n'
const RUST_PHASES = ['formatting', 'clippy', 'build', 'tests', 'doctests']
// Every check ran: each Rust phase, every test, every conformance check (the loop's tests by what the change touches).
const everyCheck = (done, why) => {
  assert.equal(done.status, 0, `${why}: ${done.all}`)
  assert.match(done.cargo.join('\n'), /^fmt --all --check$/m, `${why}: formatting`)
  assert.match(done.cargo.join('\n'), /^clippy /m, `${why}: clippy`)
  assert.match(done.cargo.join('\n'), /^build .*-p pinax-cli/m, `${why}: the build`)
  assert.match(done.cargo.join('\n'), /^nextest run /m, `${why}: the tests`)
  assert.match(done.cargo.join('\n'), /^test .*--doc/m, `${why}: the doctests`)
  assert.deepEqual(done.tests, ['a::one'], `${why}: every test`)
  assert.deepEqual(done.checks, ['archcheck', 'tools'], `${why}: every conformance check`)
  assert.match(done.all, /== scripts\/check\.d\/prose$/m, `${why}: prose`)
  for (const p of RUST_PHASES) assert.ok(done.phases.includes(p), `${why}: ${p} timed: ${done.phases}`)
  assert.doesNotMatch(done.all, /documents alone/, `${why}: never the documents' check`)
}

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
  const runs = (why, ...args) => assert.match(t.touches(...args), /^run: /, why)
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
  assert.match(t.touches(), /^skip: /, 'against origin/main, documents alone')
  everyCheck(t.check('--since', 'HEAD~2'), 'the range since HEAD~2, the pushed crate commit within it')
  // A crate file moved to a document's path is a change of the crate.
  t.sh(['git', 'mv', 'crates/pinax-kernel/src/lib.rs', 'docs/design/decisions/d-101-moved.md'])
  t.commit({}, 'docs: a crate file moved')
  runs('a crate file moved to a document', '--since', 'HEAD~1')
  runs('a crate file moved to a document, against origin/main')
  // The loop's own epic is no document.
  t.commit({ 'docs/design/epics/ep16-build-loop.md': '# EP16: The build loop\n\nA story.\n' }, 'docs(build): a loop story')
  runs("the loop's epic", '--since', 'HEAD~1')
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
  // Each way rustdoc finds an example, in any of the workspace's crates, not yet committed: the doctests run.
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
    const pending = t.check()
    assert.equal(pending.status, 0, `${form}: ${pending.all}`)
    assert.ok(doctestsRan(pending), `${form} (${rel}, not yet committed): the doctests run: ${pending.cargo}`)
    // Committed, in a clean tree, as CI checks a pull request: its last share, over the range the push made.
    t.commit({ [rel]: text }, `feat: ${form}`)
    const committed = t.check('--since', 'HEAD~1', '--tests-share', '2/2')
    assert.equal(committed.status, 0, `${form}: ${committed.all}`)
    assert.ok(doctestsRan(committed), `${form} (${rel}, committed): CI's last share runs the doctests: ${committed.cargo}`)
    if (had === null) t.sh(['git', 'rm', '-q', rel])
    else t.write(rel, had)
    t.commit(had === null ? {} : { [rel]: had }, `revert: ${form}`)
  }
  doctestsLeftOut(t.check(), 'every form taken out again')
  // A failing example fails the check, its failure printed.
  t.commit({ 'crates/pinax-kernel/src/example.rs': EXAMPLE }, 'feat(kernel): an example')
  fs.writeFileSync(path.join(t.dir, 'doctests-fail'), '')
  for (const args of [[], ['--tests-share', '2/2']]) {
    const failed = t.check(...args)
    assert.notEqual(failed.status, 0, `a failing example fails the check (${args}): ${failed.all}`)
    assert.match(failed.all, /test result: FAILED/)
  }
})
