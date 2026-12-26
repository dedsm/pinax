// The build loop's offline test of `scripts/dev draw`: what it builds and runs, and that it runs in the sandbox, driven
// with a stand-in cargo, bwrap and drawing program in a planted tree (what that program draws is tests/tests/web_pictures.rs's).
// `scripts/dev test .claude/skills/pinax/test/dev-draw.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'
import { envOf, FAKE_TINI, lines, plantDriver } from './harness-check.mjs'

// Each logs its call. The sandbox runs what follows its own options, as bwrap does; cargo's build makes the drawing
// program, which lists a picture and fails when $D/fails is there.
const FAKES = {
  tini: FAKE_TINI,
  bwrap: `#!/usr/bin/env bash
echo bwrap >> "$D/calls"
while (($#)) && [[ $1 != */scripts/dev ]]; do shift; done
(($#)) || exit 0
exec env INSIDE=1 "$@"
`,
  cargo: `#!/usr/bin/env bash
echo "cargo $* inside=\${INSIDE-0}" >> "$D/calls"
[[ $1 == build ]] || exit 0
mkdir -p target/debug
cat > target/debug/pinax-pictures <<'PROGRAM'
#!/usr/bin/env bash
echo "draws $* inside=\${INSIDE-0} with \${PINAX_BIN-no binary}" >> "$D/calls"
if [[ -e $D/fails ]]; then echo "the screen harbour declares no state" >&2; exit 1; fi
echo day-busy-light-wide.png
PROGRAM
chmod +x target/debug/pinax-pictures
`,
}
// The web app's build, which the binary holds: the planted app is newer than none built.
const VITE = `#!/usr/bin/env bash
echo "vite $* inside=\${INSIDE-0}" >> "$D/calls"
mkdir -p dist && echo built > dist/index.html
`

test('ac127b: scripts/dev draw builds the app and draws its screens from it in the sandbox, into the folder given, and lists them', () => {
  const dir = path.join(BASE, 'draw')
  fs.rmSync(dir, { recursive: true, force: true })
  for (const d of ['scripts', 'bin']) fs.mkdirSync(path.join(dir, d), { recursive: true })
  for (const e of fs.readdirSync(path.join(CHECKOUT, 'scripts'), { withFileTypes: true })) if (e.isFile()) fs.copyFileSync(path.join(CHECKOUT, 'scripts', e.name), path.join(dir, 'scripts', e.name))
  plantDriver(dir)
  for (const [name, text] of Object.entries(FAKES)) fs.writeFileSync(path.join(dir, 'bin', name), text, { mode: 0o755 })
  for (const d of ['web/src', 'web/node_modules/.bin']) fs.mkdirSync(path.join(dir, d), { recursive: true })
  for (const f of ['index.html', 'package.json', 'package-lock.json', 'vite.config.ts', 'tsconfig.json', 'node_modules/.installed-lock.json']) fs.writeFileSync(path.join(dir, 'web', f), '{}\n')
  fs.writeFileSync(path.join(dir, 'web/node_modules/.bin/vite'), VITE, { mode: 0o755 })
  fs.writeFileSync(path.join(dir, 'bin/uname'), '#!/bin/sh\necho Linux\n', { mode: 0o755 })
  const env = envOf(dir, { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CARGO_HOME: path.join(dir, 'cargo-home') })
  delete env.CI
  const draw = (...args) => {
    fs.rmSync(path.join(dir, 'calls'), { force: true })
    const done = spawnSync('scripts/dev', ['draw', ...args], { cwd: dir, env, encoding: 'utf8', timeout: 60000 })
    return { ...done, calls: fs.existsSync(path.join(dir, 'calls')) ? lines(dir, 'calls') : [] }
  }

  const drawn = draw('tmp/pictures', 'day')
  assert.equal(drawn.status, 0, drawn.stdout + drawn.stderr)
  assert.equal(drawn.stdout, 'day-busy-light-wide.png\n', 'the list, and nothing beside it')
  assert.doesNotMatch(drawn.stderr, /No such file/, 'every script it runs is planted')
  assert.ok(drawn.calls.includes('bwrap'), `in the sandbox: ${drawn.calls}`)
  const draws = drawn.calls.filter((c) => c.startsWith('draws '))
  assert.equal(draws.length, 1, drawn.calls.join('\n'))
  assert.match(draws[0], /^draws (\S*\/)?tmp\/pictures day inside=1 with \S+\/target\/debug\/pinax$/, 'the folder, the screen and the built binary')
  const builds = drawn.calls.filter((c) => /^cargo build\b/.test(c))
  assert.ok(builds.length > 0 && builds.every((c) => c.endsWith('inside=1') && c.includes('--offline')), `built in the sandbox: ${drawn.calls}`)
  assert.match(builds.join('\n'), /pinax-cli/, 'the binary the pictures are drawn from')

  const [app, binary] = [/^vite build .*inside=1$/, /^cargo build .*pinax-cli/].map((of) => drawn.calls.findIndex((c) => of.test(c)))
  assert.ok(app >= 0 && app < binary, `the app is built before the binary that holds it: ${drawn.calls}`)
  // The list alone, and another tree of screens to read them from, are the command's own options.
  const listed = draw('--screens', 'tmp/screens', '--list', 'day')
  assert.equal(listed.status, 0, listed.stdout + listed.stderr)
  assert.match(listed.calls.find((c) => c.startsWith('draws ')), /--screens \S*tmp\/screens --list day inside=1/)

  // Its failure is the command's, with its reason.
  fs.writeFileSync(path.join(dir, 'fails'), '')
  const failed = draw('tmp/pictures')
  assert.equal(failed.status, 1, failed.stdout + failed.stderr)
  assert.match(failed.stderr, /the screen harbour declares no state/)

  // No folder: the usage; a folder outside the checkout, which the sandbox could not write: refused, named.
  assert.equal(draw().status, 2)
  const outside = draw('/elsewhere/pictures')
  assert.equal(outside.status, 2)
  assert.match(outside.stderr, /\/elsewhere\/pictures/)
  assert.deepEqual(outside.calls.filter((c) => c.startsWith('draws ')), [])
})
