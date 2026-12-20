// The build loop's offline tests of red: `scripts/dev test .claude/skills/pinax/test/red.test.mjs`, and every
// file of the folder in scripts/check.d/loop. The world each test builds is harness.mjs's.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { junit, world, nodeJunit } from './harness.mjs'

test('tests that do not build are not red, a verdict and never the loop fault', () => {
  const w = world('no-build')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() { pinax_new::new() }\n' }, 'test(new): the thing works')
  w.answers({ 'test.exit': '101' })
  const red = w.loop('red')
  assert.equal(red.status, 1, red.out + red.err)
  assert.match(red.out, /not red: 1 errored: the build/)
})

test('a harness that cannot find its binary is not red', () => {
  const w = world('harness')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() {}\n' }, 'test(kernel): the thing works')
  w.answers({ 'junit.xml': junit([['works', "expected tools/archcheck's binary at /x"]]), 'test.exit': '100' })
  const red = w.loop('red')
  assert.equal(red.status, 1)
  assert.match(red.out, /not red: 1 failed in its setup/)
  assert.match(red.out, /failed in its setup \(the binary\): \S*works/)
})

test("the loop's own node tests are red on a failed assertion", () => {
  const w = world('node-red')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ '.claude/skills/pinax/test/x.test.mjs': "import test from 'node:test'\n" }, 'test(build): the loop does the thing')
  w.answers({ 'junit.xml': nodeJunit('AC1: does the thing', 'AssertionError [ERR_ASSERTION]'), 'test.exit': '1' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
  assert.match(fs.readFileSync(path.join(w.fake, 'calls'), 'utf8'), /\.claude\/skills\/pinax\/test\/x\.test\.mjs/)
})

test("a loop test that throws a plain error is not red", () => {
  const w = world('node-error')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ '.claude/skills/pinax/test/x.test.mjs': "import test from 'node:test'\n" }, 'test(build): the loop does the thing')
  w.answers({ 'junit.xml': nodeJunit('does the thing', 'Error'), 'test.exit': '1' })
  const red = w.loop('red')
  assert.equal(red.status, 1)
  assert.match(red.out, /none failed on an assertion/)
})

test('a tests commit holding code is refused', () => {
  const w = world('strays')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() {}\n', 'crates/pinax-new/src/lib.rs': 'pub fn new() {}\n' }, 'test(new): the thing')
  const red = w.loop('red')
  assert.equal(red.status, 2)
  assert.match(red.err, /holds paths that are not tests: crates\/pinax-new\/src\/lib\.rs/)
})

test('a failure raised while a test was set up is not red, and is named', () => {
  for (const [name, message, what] of [
    ['sandbox', 'a temporary directory: Os { code: 28, kind: StorageFull }', 'the sandbox'],
    ['identity', 'a git configuration: Os { code: 13, kind: PermissionDenied }', 'the git identity'],
    ['gnupg', 'gnupg mode: Os { code: 1, kind: PermissionDenied }', 'the GnuPG home'],
    ['binary', 'pinax runs (is PINAX_BIN built?): Os { code: 2, kind: NotFound }', 'the binary'],
    ['world', 'setting up the test: git ["mv", "a.md", "archive/a.md"] exited 128\nstderr:\nfatal: destination directory does not exist', "the test's world"],
  ]) {
    const w = world(`setup-${name}`)
    assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
    w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() {}\n#[test]\nfn other() {}\n' }, 'test(kernel): the thing works')
    w.answers({ 'junit.xml': junit([['works', message], ['other', 'assertion `left == right` failed']]), 'test.exit': '100' })
    const red = w.loop('red')
    assert.equal(red.status, 1, red.out + red.err)
    assert.match(red.out, /not red: 1 failed in its setup/)
    assert.match(red.out, new RegExp(`failed in its setup \\(${what}\\): \\S*works`))
  }
})

test("red runs only the loop's test files its tests commit changes", () => {
  const w = world('red-changed-only')
  const kept = { '.claude/skills/pinax/test/kept.test.mjs': "import { test } from 'node:test'\ntest('kept', () => {})\n" }
  for (const [rel, text] of Object.entries(kept)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(kept)])
  w.sh(['git', 'commit', '-q', '-m', 'test(build): a test the base holds'])
  w.sh(['git', 'push', '-q', 'origin', 'main'])
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ '.claude/skills/pinax/test/x.test.mjs': "import { test } from 'node:test'\ntest('x', () => {})\n" }, 'test(build): the loop does the thing')
  w.answers({ 'junit.xml': nodeJunit('AC1: does the thing', 'AssertionError [ERR_ASSERTION]'), 'test.exit': '1' })
  fs.rmSync(path.join(w.fake, 'calls'), { force: true })
  assert.equal(w.loop('red').status, 0)
  const ran = fs.readFileSync(path.join(w.fake, 'calls'), 'utf8').split('\n').filter((c) => c.startsWith('test '))
  assert.deepEqual(ran, ['test --junit tmp/red/junit.xml .claude/skills/pinax/test/x.test.mjs'])
})

test("a failure on an assertion past the test's setup is still red", () => {
  const w = world('past-setup')
  assert.equal(w.loop('brief', 'EP1', 'ST01').status, 0)
  w.commit({ 'tests/tests/a.rs': '#[test]\nfn works() {}\n' }, 'test(kernel): the thing works')
  // Run::ok's own assertion on a run of the binary under test, after the world was built.
  w.answers({ 'junit.xml': junit([['ac1_works', 'assertion `left == right` failed: expected exit 0\nstdout:\n\nstderr:\nno such page']]), 'test.exit': '100' })
  const red = w.loop('red')
  assert.equal(red.status, 0, red.out + red.err)
})
