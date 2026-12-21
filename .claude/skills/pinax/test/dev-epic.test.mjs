// The build loop's offline test of `scripts/dev epic`: it fetches the workspace's crates before it runs the epic reader
// offline, as `test`, `check` and `cargo` do, driven with a stand-in cargo in a planted tree.
// `scripts/dev test .claude/skills/pinax/test/dev-epic.test.mjs`, and every file of the folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'
import { envOf, lines } from './harness-check.mjs'

// A cargo home that holds none of the workspace's crates: `run --offline` fails as cargo does until a `fetch` has
// filled it; every call is logged in $D/cargo-calls.
const COLD_CARGO = `#!/usr/bin/env bash
echo "$*" >> "$D/cargo-calls"
if [[ $1 == fetch ]]; then touch "$D/fetched"; exit 0; fi
if [[ $1 == run && " $* " == *" --offline "* && ! -e $D/fetched ]]; then
  echo "error: no matching package named \`regex\` found" >&2
  exit 101
fi
echo '{"story":{"id":"ST1"}}'
`

test('ac113a: scripts/dev epic fetches the workspace\'s crates before it runs the epic reader, on a cargo home that holds none', () => {
  const dir = path.join(BASE, 'epic-cold-home')
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(dir, 'scripts'), { recursive: true })
  fs.mkdirSync(path.join(dir, 'bin'), { recursive: true })
  fs.writeFileSync(path.join(dir, 'scripts/dev'), fs.readFileSync(path.join(CHECKOUT, 'scripts/dev'), 'utf8'), { mode: 0o755 })
  fs.writeFileSync(path.join(dir, 'bin/cargo'), COLD_CARGO, { mode: 0o755 })
  // A fresh machine's shell has no CI variable, CI's has one: the fetch comes either way.
  for (const ci of [false, true]) {
    const env = envOf(dir, { PATH: `${path.join(dir, 'bin')}:${process.env.PATH}`, PINAX_DEV_SHELL: '1' })
    delete env.CI
    if (ci) env.CI = 'true'
    const epic = (...args) => spawnSync('scripts/dev', ['epic', ...args], { cwd: dir, env, encoding: 'utf8', timeout: 60000 })
    // The first cargo call that is no fetch is the reader's run, however it is run: a fetch came before it.
    const fetchedFirst = (why) => {
      const calls = lines(dir, 'cargo-calls')
      const fetched = calls.findIndex((c) => /^fetch\b/.test(c))
      const other = calls.findIndex((c) => !/^fetch\b/.test(c))
      assert.ok(fetched >= 0 && other > fetched, `${why}: the fetch comes before the reader's run: ${calls}`)
    }
    fs.rmSync(path.join(dir, 'fetched'), { force: true })
    fs.rmSync(path.join(dir, 'cargo-calls'), { force: true })

    const done = epic('next')
    assert.equal(done.status, 0, `CI ${ci}: ${done.stdout}${done.stderr}`)
    assert.equal(done.stdout, '{"story":{"id":"ST1"}}\n', `CI ${ci}: the reader ran and printed the story`)
    fetchedFirst(`CI ${ci}, epic next`)

    // The arguments reach the reader as they were given.
    fs.rmSync(path.join(dir, 'fetched'))
    fs.rmSync(path.join(dir, 'cargo-calls'))
    const named = epic('EP9', '--story', 'ST1', '--at', 'HEAD')
    assert.equal(named.status, 0, `CI ${ci}: ${named.stdout}${named.stderr}`)
    fetchedFirst(`CI ${ci}, epic EP9 --story ST1 --at HEAD`)
    assert.match(lines(dir, 'cargo-calls').join('\n'), /EP9 --story ST1 --at HEAD$/m, 'the arguments are the reader\'s')
  }
})
