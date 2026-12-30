// The build loop's offline test of `scripts/dev compile`: what it compiles, set against the full check and a drawing, driven
// with a stand-in cargo in a planted tree. `scripts/dev test .claude/skills/pinax/test/dev-compile.test.mjs`, and every file
// of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { changeTree, envOf, lines } from './harness-check.mjs'

test("ac158h, ac232a: scripts/dev compile compiles what the full check does, clippy's part and the tests', and what draw needs, and runs no test and no check", () => {
  const t = changeTree('compile')
  // The web app, its packages installed and its build made by stand-ins that note when.
  for (const rel of ['src/main.ts', 'index.html', 'package.json', 'package-lock.json', 'vite.config.ts', 'tsconfig.json']) t.write(`web/${rel}`, `${rel}\n`)
  t.write('bin/npm', '#!/usr/bin/env bash\necho "npm $1" >> "$D/cargo-calls"\nmkdir -p web/node_modules/.bin\nprintf \'#!/usr/bin/env bash\\necho vite >> "$D/cargo-calls"\\nmkdir -p dist && echo app > dist/index.html\\n\' > web/node_modules/.bin/vite\nchmod +x web/node_modules/.bin/vite\n', 0o755)
  const run = (...args) => {
    fs.rmSync(path.join(t.dir, 'cargo-calls'), { force: true })
    const env = envOf(t.dir, { PATH: `${path.join(t.work, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1', CI: 'true' })
    const done = spawnSync('scripts/dev', args.length ? args : ['compile'], { cwd: t.work, env, encoding: 'utf8', timeout: 60000 })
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
  // `draw` builds by choices of packages compiled here, since cargo compiles the dependencies again for another (ac232a): the
  // tree a base's screens are drawn in starts as a copy of this. The black-box tests' build makes their crate's programs too.
  const drawing = plain(run('draw', 'tmp/drawn').cargo)
  const choice = (c) => c.match(/-p \S+/g)?.join(' ')
  assert.deepEqual(drawing.map(choice), [choice(plain(done.cargo).at(-1)), '-p pinax-spec'], String(drawing))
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
