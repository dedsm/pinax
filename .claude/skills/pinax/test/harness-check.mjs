// The harness's helpers for what `scripts/dev check` runs, shared by the test files of its Rust phases and of the
// classes of change it checks (not a test file itself), beside harness.mjs.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { BASE, CHECKOUT, LOOP } from './harness.mjs'

// The environment a planted run sees: none of this run's own test runner's or check's variables (a nested node --test
// would otherwise report to this run, and a report or a phase's time would land in the real check's folder).
export const envOf = (dir, extra = {}) => {
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(NODE_TEST|CHECK_|LOOP_|PINAX_)/.test(k)) delete env[k]
  return { ...env, D: dir, ...extra }
}
export const passing = (name) =>
  `import fs from 'node:fs'\nimport { test } from 'node:test'\ntest('${name} passes', () => { fs.appendFileSync(process.env.D + '/ran', '${name}\\n') })\n`

// A stand-in for cargo, logged a call a line in $D/cargo-calls: `nextest list` prints the planted tests ($D/listed, a name
// a line) as nextest's oneline format does, each under the black-box binary, `pinax-spec::spec`, but one of a module `unit`, a unit test of
// `pinax-fake`, `unit_file`, a test of that crate's own test file (`pinax-fake::file`), or `unit_spec`, one beside the black-box program in its
// crate (`pinax-spec`), which a call that names a test target (`--test`) neither lists nor runs; and `nextest run` runs them as nextest's
// `--partition count:<i>/<n>` assigns them, round-robin (the k-th test, from 0, to share k mod n + 1), and of those
// only the ones its `-E` filter names when it has one (`package(…)`, every test; `test(=<name>)`, `test(/^(r#)?<file>::<test>$/)`, or
// `test(/^(r#)?<file>::[^:]+$/)` for each test of a file; `not (… test(/<pattern>/))`, every test but those it matches),
// each test it runs appended to $D/ran, through nextest's wrapper where the tree holds it, and failed in those of its runs $D/fails-in gives it (its name, then
// their numbers), all of them run `--stress-count` times and their JUnit report written with the profile that asks for one; `--no-run` runs none; `clippy`, `build` and nextest's build asked for JSON messages print, as cargo does, a fresh
// dependency and a fresh workspace crate, as many workspace crates compiled as $D/crates says and as many dependencies
// compiled as $D/compiled says (none without them); `test --doc` fails while $D/doctests-fail is there, as a failing doc
// example fails it; every other command does nothing.
export const FAKE_CARGO = `#!/usr/bin/env bash
echo "$*" >> "$D/cargo-calls"
if [[ "$1 $2" == "nextest run" ]]; then echo "browser: \${PINAX_RUN_BROWSER:+shared}, refused: \${PINAX_NO_BROWSER:-no}" >> "$D/browsers"; fi
if [[ $1 == clippy && -e $D/clippy-fails ]]; then echo "error: a lint" >&2; exit 101; fi
if [[ $1 == build && -e $D/build-fails ]]; then echo "error: could not compile" >&2; exit 101; fi
if [[ $1 == test && " $* " == *" --doc "* && -e $D/doctests-fail ]]; then
  echo "---- crates/pinax-kernel/src/example.rs - one (line 3) stdout ----"
  echo "test result: FAILED. 0 passed; 1 failed"
  exit 101
fi
if [[ $1 == @(clippy|build|nextest) && " $* " == *" --"@(cargo-|)"message-format=json-render-diagnostics "* ]]; then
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
[[ $1 == nextest && " $* " != *" --no-run "* ]] || exit 0
i=1 n=1 args=("$@") expr= rounds=1 junit=
for ((a = 0; a < \${#args[@]}; a++)); do
  part=
  [[ \${args[a]} != --stress-count ]] || rounds=\${args[a + 1]}
  [[ \${args[a]} != --stress-count=* ]] || rounds=\${args[a]#--stress-count=}
  [[ "\${args[a]} \${args[a + 1]-}" != "--profile junit" ]] || junit=1
  [[ \${args[a]} == -E ]] && expr+=" \${args[a + 1]}"
  [[ \${args[a]} == --partition ]] && part=\${args[a + 1]}
  [[ \${args[a]} == --partition=* ]] && part=\${args[a]#--partition=}
  if [[ -n $part ]]; then
    [[ $part =~ ^count:([0-9]+)/([0-9]+)$ ]] || exit 3
    i=\${BASH_REMATCH[1]} n=\${BASH_REMATCH[2]}
  fi
done
report=
for ((round = 1; round <= rounds; round++)); do
k=0
suite=
while read -r t; do
  binary=pinax-spec::spec
  if [[ $t == unit* ]]; then
    [[ " $* " != *" --test "* ]] || continue
    binary=pinax-fake
    [[ $t != unit_file::* ]] || binary=pinax-fake::file
    [[ $t != unit_spec::* ]] || binary=pinax-spec
  fi
  named=1
  if [[ $expr == *"not ("*"test(/"* ]]; then
    re=\${expr#*"test(/"} re=\${re%%"/)"*}
    [[ ! $t =~ $re ]] || named=0
  elif [[ -n $expr ]]; then
    named=0
    [[ $expr == *"test(=$t)"* || $expr == *"test(/^(r#)?\${t%%::*}::[^:]+\\$/)"* || $expr == *"test(/^(r#)?$t\\$/)"* || $expr == *"package("* ]] && named=1
  fi
  if ((named && k % n == i - 1)) && [[ $2 == list ]]; then echo "$binary $t"
  elif ((named && k % n == i - 1)); then
    echo "$t" >> "$D/ran"
    [[ ! -e scripts/nextest-timed ]] || NEXTEST_ATTEMPT_ID="run-1:$binary\\$$t" scripts/nextest-timed true || failed=100
    if grep -qE "^$t( [0-9]+)* $(grep -cxF "$t" "$D/ran")( |\\$)" "$D/fails-in" 2>/dev/null; then
      echo "        FAIL [   0.001s] $binary $t"
      failed=100
      suite+="<testcase name=\\"$t\\" classname=\\"$binary\\"><failure type=\\"test failure with exit code 101\\">too soon</failure></testcase>"
    else
      suite+="<testcase name=\\"$t\\" classname=\\"$binary\\"/>"
    fi
  fi
  k=$((k + 1))
done < "$D/listed"
name=pinax-spec::spec
((rounds == 1)) || name+=@stress-$((round - 1))
report+="<testsuite name=\\"$name\\">$suite</testsuite>"
done
if [[ -n $junit && $2 == run ]]; then
  mkdir -p target/nextest/junit
  echo "<?xml version=\\"1.0\\" encoding=\\"UTF-8\\"?><testsuites name=\\"nextest-run\\">$report</testsuites>" > target/nextest/junit/junit.xml
fi
exit "\${failed:-0}"
`
// The black-box tests' crate, whose one program scripts/dev reads from its manifest.
export const BLACK_BOX = '[package]\nname = "pinax-spec"\nautotests = false\n\n[[test]]\nname = "spec"\npath = "spec.rs"\n'
// A stand-in for bwrap, for a machine or a sandbox that starts none: it runs what follows its own options, as bwrap does,
// each call's options a line in $D/bwrap-calls and what it runs told it is inside (INSIDE). With $D/bwrap-fails there it
// starts nothing and says why, as bwrap does where the system forbids it.
export const FAKE_BWRAP = `#!/usr/bin/env bash
echo "$*" >> "$D/bwrap-calls"
if [[ -e $D/bwrap-fails ]]; then echo "bwrap: setting up uid map: Permission denied" >&2; exit 1; fi
while (($#)) && [[ $1 != */scripts/dev ]]; do shift; done
(($#)) || exit 0
INSIDE=1 exec "$@"
`
// What the browsers' server runs under on Linux (scripts/with-browser), which CI's loop job has not: the command alone.
export const FAKE_TINI = `#!/usr/bin/env bash
while [[ $1 != -- ]]; do shift; done
shift
exec "$@"
`
// They and a Linux to run on, in a planted tree's bin.
export const plantSandbox = (bin) => {
  fs.mkdirSync(bin, { recursive: true })
  fs.writeFileSync(path.join(bin, 'bwrap'), FAKE_BWRAP, { mode: 0o755 })
  fs.writeFileSync(path.join(bin, 'tini'), FAKE_TINI, { mode: 0o755 })
  fs.writeFileSync(path.join(bin, 'uname'), '#!/bin/sh\necho Linux\n', { mode: 0o755 })
}
// What scripts/dev runs the tests beside: the browser they share.
export const RUN_BROWSER = ['scripts/with-browser', 'scripts/run-browser.mjs', 'tests/driver/node', 'tests/driver/browser.json']
// What scripts/dev reads the names of the browser's files from.
export const NAMES_THE_BROWSER_S = '.claude/skills/pinax/loop/config.json'
// The part of it outside scripts/, and the black-box tests' crate, for a tree that copies every script.
export const plantDriver = (dir) => {
  fs.mkdirSync(path.join(dir, 'tests/driver'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'tests/Cargo.toml'), BLACK_BOX)
  for (const rel of RUN_BROWSER.filter((r) => r.startsWith('tests/'))) fs.copyFileSync(path.join(CHECKOUT, rel), path.join(dir, rel))
  fs.mkdirSync(path.join(dir, path.dirname(NAMES_THE_BROWSER_S)), { recursive: true })
  fs.copyFileSync(path.join(CHECKOUT, NAMES_THE_BROWSER_S), path.join(dir, NAMES_THE_BROWSER_S))
}
export const lines = (dir, file) => (fs.existsSync(path.join(dir, file)) ? fs.readFileSync(path.join(dir, file), 'utf8').split('\n').filter(Boolean) : [])

// A clone whose origin's main holds the checkout's scripts/dev, its runner, its conformance checks (tools a stand-in,
// since the real one reads the dev shell's pins) and its loop, beside a crate file, the documents of each kind and the
// loop's epic; with a stand-in cargo, an archcheck that notes it ran, and one loop test. Its check runs as CI runs it.
export const GIT_ENV = {
  GIT_CONFIG_GLOBAL: '/dev/null',
  GIT_CONFIG_NOSYSTEM: '1',
  GIT_AUTHOR_NAME: 'Test',
  GIT_AUTHOR_EMAIL: 'test@example.invalid',
  GIT_COMMITTER_NAME: 'Test',
  GIT_COMMITTER_EMAIL: 'test@example.invalid',
}
export const changeTree = (name, tweak = null) => {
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
  for (const rel of ['scripts/dev', 'scripts/conformance', 'scripts/shares.mjs', ...RUN_BROWSER, 'scripts/check.d/prose', 'scripts/check.d/archcheck', 'scripts/check.d/loop'].filter((r) => fs.existsSync(path.join(CHECKOUT, r)))) {
    write(rel, fs.readFileSync(path.join(CHECKOUT, rel), 'utf8'), 0o755)
  }
  plantScan(work)
  write('scripts/check.d/tools', '#!/usr/bin/env bash\necho tools >> "$D/checks"\n', 0o755)
  write('.claude/skills/pinax/test/one.test.mjs', passing('one'))
  write('crates/pinax-kernel/src/lib.rs', 'pub fn kernel() {}\n')
  // A crate that holds a doc example, which the doctests run.
  write('crates/pinax-kernel/src/example.rs', EXAMPLE)
  write('docs/design/epics/ep03-a.md', '# EP03: A\n')
  write('docs/design/epics/ep16-build-loop.md', '# EP16: The build loop\n')
  write('docs/design/decisions/d-099-a-product-choice.md', '# D-099: A product choice\n')
  write('README.md', '# Pinax\n')
  write('tests/Cargo.toml', BLACK_BOX)
  write('.gitignore', 'tmp/\ntarget/\nbin/\njunit/\n')
  sh(['git', 'add', '.'])
  sh(['git', 'commit', '-q', '-m', 'chore: the start'])
  sh(['git', 'push', '-q', 'origin', 'main'])
  write('bin/cargo', FAKE_CARGO, 0o755)
  plantSandbox(path.join(work, 'bin'))
  write('target/debug/pinax-schemas', '#!/usr/bin/env bash\necho {}\n', 0o755)
  // archcheck notes it ran, and fails while $D/archcheck-fails is there; prose's question of it, the comments of the
  // Rust code, finds none and is not that check.
  write('target/debug/archcheck', '#!/usr/bin/env bash\n[[ ${1-} != --comments ]] || exit 0\necho archcheck >> "$D/checks"\n[[ ! -e "$D/archcheck-fails" ]] || { echo "archcheck: A1 crossed"; exit 1; }\n', 0o755)
  fs.writeFileSync(path.join(dir, 'listed'), 'a::one\n')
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
  // What touches.mjs --class answers here, the verdict scripts/dev check acts on: its first line.
  const touches = (...args) =>
    spawnSync('node', ['.claude/skills/pinax/loop/touches.mjs', '--class', ...args], { cwd: work, env: envOf(dir, GIT_ENV), encoding: 'utf8' }).stdout.split('\n')[0]
  // What the scan of doc examples answers here, the verdict scripts/dev check acts on: whether a crate may hold one.
  const mayHoldExample = () => {
    const done = spawnSync('scripts/doc-examples', [], { cwd: work, env: envOf(dir, GIT_ENV), encoding: 'utf8' })
    assert.ok([0, 1].includes(done.status), `scripts/doc-examples answers by its status: ${done.status} ${done.error || done.stderr}`)
    return done.status === 0
  }
  return { dir, work, sh, write, commit, check, touches, mayHoldExample }
}
// The scan scripts/dev asks whether a crate may hold a doc example, planted beside it.
export const plantScan = (dir) => {
  const scan = path.join(CHECKOUT, 'scripts/doc-examples')
  if (fs.existsSync(scan)) fs.writeFileSync(path.join(dir, 'scripts/doc-examples'), fs.readFileSync(scan, 'utf8'), { mode: 0o755 })
}
export const EXAMPLE = '/// One.\n///\n/// ```\n/// assert_eq!(pinax_kernel::one(), 1);\n/// ```\npub fn one() -> u8 {\n    1\n}\n'
export const RUST_PHASES = ['formatting', 'clippy', 'build', 'tests', 'doctests']
// Every check ran: each Rust phase, every test, every conformance check (the loop's tests by what the change touches).
export const everyCheck = (done, why) => {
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

