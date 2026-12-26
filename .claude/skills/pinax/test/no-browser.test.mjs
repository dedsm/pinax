// The build loop's offline tests of `scripts/dev check --no-browser`, what a gate runs of the check: every test but those
// of the files a browser is opened from. `scripts/dev test .claude/skills/pinax/test/no-browser.test.mjs`, and every file
// of the folder in scripts/check.d/loop. The planted tree of the real scripts/dev is harness-check.mjs's.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { GIT_ENV, changeTree, envOf, lines } from './harness-check.mjs'

test('AC159a: scripts/dev check --no-browser runs formatting, clippy, the conformance checks and every test but those of the files a browser is opened from, and starts none', () => {
  const t = changeTree('no-browser')
  const [here, there] = [['a::one', 'asks_inbox::answers', 'day::web_is_named'], ['browser::one', 'site::shows', 'web::shows', 'web_day::shows', 'web_lists::shows']]
  fs.writeFileSync(path.join(t.dir, 'listed'), `${[...here, ...there].sort().join('\n')}\n`)
  t.commit({ 'crates/pinax-kernel/src/lib.rs': 'pub fn kernel() -> u8 {\n    1\n}\n', '.claude/skills/pinax/test/one.test.mjs': "throw new Error('run')\n" }, 'feat(kernel): one')
  const done = t.check('--no-browser')
  assert.equal(done.status, 0, done.all)
  assert.deepEqual([done.tests.sort(), done.loop], [here, []], "none that opens a browser, and none of the loop's suite")
  for (const phase of ['formatting', 'clippy']) assert.ok(done.phases.includes(phase), `${phase}: ${done.phases}`)
  assert.deepEqual(done.checks, ['archcheck', 'tools'])
  assert.ok(done.cargo.some((c) => /--doc\b/.test(c)), `the doctests of a crate that holds an example, which open none: ${done.cargo}`)
  assert.deepEqual(lines(t.dir, 'browsers'), ['browser: , refused: 1'], 'none is started beside them, and one a test asks for is refused')
  assert.match(done.all, /--no-browser/, 'and says what it left out')
})

test('AC159a: scripts/dev mac-paths runs what of `check --nix` CI does not, and ends as it does', () => {
  const t = changeTree('mac-paths')
  for (const status of [0, 1]) {
    t.write('scripts/mac-paths', `#!/usr/bin/env bash\necho asked\nexit ${status}\n`, 0o755)
    const done = spawnSync('scripts/dev', ['mac-paths'], { cwd: t.work, env: envOf(t.dir, { ...GIT_ENV, PATH: `${path.join(t.work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1' }), encoding: 'utf8' })
    assert.deepEqual([done.status, done.stdout], [status, 'asked\n'], done.stderr)
  }
})
