// The build loop's offline tests of the formatting `scripts/dev` checks and writes: `scripts/dev test
// .claude/skills/pinax/test/format.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { FAKE_CARGO, GIT_ENV, changeTree, envOf } from './harness-check.mjs'

const ILL = 'fn  ill() {}\n'
const WELL = 'fn ill() {}\n'
// rustfmt as far as the black-box tests go, whoever calls it.
const RUSTFMT = `#!/usr/bin/env bash
check=0 bad=0
for f in "$@"; do
  [[ $f != --check ]] || check=1
  [[ $f == *.rs ]] || continue
  if grep -q 'fn  ' "$f"; then if ((check)); then echo "Diff in $PWD/$f:1:"; bad=1; else sed -i 's/fn  /fn /' "$f"; fi; fi
done
exit "$bad"
`
// cargo fmt, which knows of none of those files and hands rustfmt what stands after its \`--\`.
const FMT = `#!/usr/bin/env bash
[[ $1 != --offline ]] || shift
if [[ $1 == fmt ]]; then
  check=()
  while (($#)); do
    [[ $1 != --check ]] || check=(--check)
    [[ $1 != -- ]] || { shift; exec "$(dirname "$0")/rustfmt" "\${check[@]}" "$@"; }
    shift
  done
  exit 0
fi
exec "$(dirname "$0")/cargo-rest" "$@"
`
const tree = (name) => {
  const t = changeTree(name)
  t.commit({ 'tests/tests/ill.rs': ILL, 'tests/tests/well.rs': 'fn well() {}\n' }, 'test(kernel): two files')
  t.write('bin/cargo-rest', FAKE_CARGO, 0o755)
  t.write('bin/cargo', FMT, 0o755)
  t.write('bin/rustfmt', RUSTFMT, 0o755)
  return t
}

test('ac205e: the check fails on a black-box test file the formatter would change, and names it', () => {
  const t = tree('ac205e-check')
  const bad = t.check()
  assert.notEqual(bad.status, 0, bad.all)
  assert.match(bad.all, /Diff in \S*tests\/tests\/ill\.rs/)
  assert.doesNotMatch(bad.all, /Diff in \S*well\.rs/)
  t.write('tests/tests/ill.rs', WELL)
  const good = t.check()
  assert.equal(good.status, 0, good.all)
})

test('ac205e: the command that formats the workspace formats the black-box tests too', () => {
  const t = tree('ac205e-write')
  const done = spawnSync('scripts/dev', ['cargo', 'fmt', '--all'], {
    cwd: t.work,
    env: envOf(t.dir, { ...GIT_ENV, PATH: `${path.join(t.work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' }),
    encoding: 'utf8',
  })
  assert.equal(done.status, 0, done.stdout + done.stderr)
  assert.equal(fs.readFileSync(path.join(t.work, 'tests/tests/ill.rs'), 'utf8'), WELL)
})
