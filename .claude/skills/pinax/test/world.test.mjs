// The build loop's offline tests of the harness's worlds (ST71): every test's world is its own, whatever the harness
// shares between worlds of the same start to build them faster, so one test's change to its world is unseen by the next.
// `scripts/dev test .claude/skills/pinax/test/world.test.mjs`, and every file of the folder in scripts/check.d/loop.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world } from './harness.mjs'

test("one test's change to its world is unseen by the next world of the same start: its commits, its files, its remote, its fakes' answers and its records", () => {
  const a = world('isolated-a')
  a.commit({ 'crates/pinax-kernel/src/a.rs': 'pub fn a() {}\n' }, 'feat(kernel): a')
  a.sh(['git', 'push', '-q', 'origin', 'main'])
  a.write('untracked.txt', 'a\n')
  a.answers({ 'runs.json': [] })
  a.report('ST01', { story: 'ST01' })
  fs.writeFileSync(path.join(a.work, '.claude/skills/pinax/loop/config.json'), '{}\n')

  const b = world('isolated-b')
  const start = b.sh(['git', 'rev-parse', 'HEAD'])
  assert.equal(b.sh(['git', 'log', '--format=%s', 'HEAD']), 'chore: the start', "b's history is the start alone, not a's commit")
  assert.equal(b.sh(['git', 'rev-parse', 'origin/main']), start, "b's origin/main is the start")
  assert.equal(b.sh(['git', 'ls-remote', 'origin', 'main']).split(/\s/)[0], start, "b's remote never received a's push")
  assert.equal(b.sh(['git', 'remote', 'get-url', 'origin']), b.remote, "b's origin is its own remote")
  assert.equal(b.sh(['git', 'status', '--porcelain']), '', "b's tree is clean: a's files and a's change to the loop are not in it")
  assert.ok(!fs.existsSync(path.join(b.work, 'untracked.txt')))
  assert.ok(!fs.existsSync(b.records), "a's records are not b's")
  assert.match(fs.readFileSync(path.join(b.fake, 'runs.json'), 'utf8'), /"databaseId":7/, "b's fakes answer the start's runs")
  // A push from b reaches b's remote alone.
  b.commit({ 'crates/pinax-kernel/src/b.rs': 'pub fn b() {}\n' }, 'feat(kernel): b')
  b.sh(['git', 'push', '-q', 'origin', 'main'])
  assert.notEqual(a.sh(['git', 'ls-remote', 'origin', 'main']).split(/\s/)[0], b.sh(['git', 'rev-parse', 'HEAD']))

  // The same name again is a fresh world, not the one a test left behind.
  const again = world('isolated-a')
  assert.equal(again.sh(['git', 'log', '--format=%s', 'HEAD']), 'chore: the start')
  assert.equal(again.sh(['git', 'ls-remote', 'origin', 'main']).split(/\s/)[0], again.sh(['git', 'rev-parse', 'HEAD']))
  assert.ok(!fs.existsSync(path.join(again.work, 'untracked.txt')))
})

test('worlds of different starts stay apart: a tweaked config and a planted epic are only in the worlds that asked for them', () => {
  const tweaked = world('start-tweaked', { config: (c) => (c.checkTime.threshold = 9), epic: '# EP1: Another\n' })
  const plain = world('start-plain')
  const cfg = (w) => JSON.parse(fs.readFileSync(path.join(w.work, '.claude/skills/pinax/loop/config.json'), 'utf8'))
  assert.equal(cfg(tweaked).checkTime.threshold, 9)
  assert.notEqual(cfg(plain).checkTime.threshold, 9)
  assert.equal(fs.readFileSync(path.join(tweaked.work, 'docs/design/epics/ep01-a.md'), 'utf8'), '# EP1: Another\n')
  assert.match(fs.readFileSync(path.join(plain.work, 'docs/design/epics/ep01-a.md'), 'utf8'), /### ST01: A thing/)
  assert.equal(tweaked.sh(['git', 'status', '--porcelain']), '')
})
