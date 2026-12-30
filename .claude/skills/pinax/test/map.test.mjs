// The build loop's offline tests of the loop's map (ST105): generated from the loop's code (loop/map.mjs), each file
// with what it does and its exported functions with their line ranges, named by the brief of a story that changes the
// loop, and checked for freshness. `scripts/dev test .claude/skills/pinax/test/map.test.mjs`, and every file of the
// folder in scripts/check.d/loop.
import { spawnSync } from 'node:child_process'
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT, LOOP, world } from './harness.mjs'

const MAP = '.claude/skills/pinax/loop/map.md'
const mapIn = (root, ...args) => spawnSync(process.execPath, [path.join(root, '.claude/skills/pinax/loop/map.mjs'), ...args], { cwd: root, encoding: 'utf8' })

test("ac105e: the brief of a story that changes the loop names the loop's map, generated from its code", () => {
  // The planted epic is one of the loop's own files: its stories change the loop.
  const w = world('ac105e-brief', { config: (c) => c.loopPaths.push('docs/design/epics/ep01-a.md') })
  const done = w.loop('brief', 'EP1', 'ST01')
  assert.equal(done.status, 0, done.err)
  assert.match(done.out, new RegExp(`map: ${MAP.replaceAll('.', '\\.')}`), done.out)
  const said = JSON.parse(fs.readFileSync(path.join(w.records, 'brief.json'), 'utf8'))
  assert.equal(said.map, MAP)
  // A story that does not change the loop is told of no map.
  const other = world('ac105e-other')
  const plain = other.loop('brief', 'EP1', 'ST01')
  assert.equal(plain.status, 0, plain.err)
  assert.doesNotMatch(plain.out, /map: /)
})

test("ac105e: the map gives each of the loop's files what it does and its exported functions with their line ranges", () => {
  const fresh = mapIn(CHECKOUT, '--check')
  assert.equal(fresh.status, 0, `the checkout's map is fresh: ${fresh.stdout}${fresh.stderr}`)
  const text = fs.readFileSync(path.join(CHECKOUT, MAP), 'utf8')
  const files = fs.readdirSync(LOOP).filter((n) => n.endsWith('.mjs'))
  for (const name of files) {
    const source = fs.readFileSync(path.join(LOOP, name), 'utf8').split('\n')
    const at = text.indexOf(`## ${name}\n`)
    assert.ok(at >= 0, `the map has ${name}`)
    const section = text.slice(at).split(/\n## /)[0]
    // What it does: a line of prose under its heading.
    assert.match(section.split('\n')[1] || '', /\w/, `${name} says what it does`)
    const exported = source.flatMap((l) => /^export (?:const|async function|function\*?|class) (\w+)/.exec(l)?.[1] || [])
    for (const fn of exported) {
      const line = new RegExp(`^- \`${fn}\` (\\d+)–(\\d+)$`, 'm').exec(section)
      assert.ok(line, `${name}'s ${fn} with its lines: ${section.slice(0, 400)}`)
      const [from, to] = [Number(line[1]), Number(line[2])]
      assert.match(source[from - 1], new RegExp(`^export (?:const|async function|function\\*?|class) ${fn}\\b`), `${name}:${from} starts ${fn}`)
      assert.ok(to >= from && to <= source.length, `${name}'s ${fn} ends within the file`)
    }
  }
})

test('ac105e: a stale map fails the check, and --write makes it fresh', () => {
  const w = world('ac105e-stale')
  const lib = path.join(w.work, '.claude/skills/pinax/loop/lib.mjs')
  fs.writeFileSync(lib, `export const added = () => 1\n${fs.readFileSync(lib, 'utf8')}`)
  const stale = mapIn(w.work, '--check')
  assert.equal(stale.status, 1, stale.stdout + stale.stderr)
  assert.match(stale.stdout + stale.stderr, /map\.md/)
  assert.equal(mapIn(w.work, '--write').status, 0)
  assert.equal(mapIn(w.work, '--check').status, 0)
  assert.match(fs.readFileSync(path.join(w.work, MAP), 'utf8'), /^- `added` 1–1$/m)
})

test('ac105e: a record reverses D-024 for the loop\'s own stories, taking its Reversal section as the measure', () => {
  const dir = path.join(CHECKOUT, 'docs/design/decisions')
  const texts = fs.readdirSync(dir).filter((n) => /^d-\d{3}-.*\.md$/.test(n) && !n.startsWith('d-024-')).map((n) => fs.readFileSync(path.join(dir, n), 'utf8'))
  const found = texts.find((t) => /Revers\w* D-024/i.test(t) && /map/.test(t))
  assert.ok(found, 'a record that names D-024 and the map')
  assert.match(found, /revers/i)
  assert.match(found, /Reversal/)
  assert.match(found, /reading before the first write/)
  assert.match(found, /dollars/)
  assert.match(found, /general reviewer's findings/)
})

test("ac105e: each range ends at its function's last line, and the brief's map is what the code gives", () => {
  const w = world('ac105e-ranges', { config: (c) => c.loopPaths.push('docs/design/epics/ep01-a.md') })
  const planted = path.join(w.work, '.claude/skills/pinax/loop/planted.mjs')
  fs.writeFileSync(
    planted,
    [
      '// planted.mjs: a planted part of the loop, its ranges known.',
      "import fs from 'node:fs'",
      '',
      '// One over three lines.',
      'export const one = (x) => {',
      '  return x + 1',
      '}',
      '',
      'const hidden = 2',
      '',
      'export function two() {',
      '  const a = `',
      'const not = 3',
      '`',
      '  return a',
      '}',
      '// trailing',
      '',
    ].join('\n'),
  )
  assert.equal(mapIn(w.work, '--write').status, 0)
  const text = fs.readFileSync(path.join(w.work, MAP), 'utf8')
  const section = text.slice(text.indexOf('## planted.mjs\n')).split(/\n## /)[0]
  assert.match(section, /^a planted part of the loop, its ranges known\.$/m, 'what it does, its header comment\'s sentence')
  assert.match(section, /^- `one` 5–7$/m)
  assert.match(section, /^- `two` 11–16$/m)
  // A map left stale in the world is not what the brief hands the builder: the brief names it only when fresh.
  fs.appendFileSync(planted, 'export const three = () => 3\n')
  const stale = w.loop('brief', 'EP1', 'ST01')
  assert.equal(stale.status, 0, stale.err)
  assert.match(stale.out, /map: [^\n]*stale/, 'the brief says the map is stale')
})

test("ac105e: the loop's check fails on a stale map", () => {
  const dir = path.join(BASE, 'ac105e-check')
  fs.rmSync(dir, { recursive: true, force: true })
  const files = {
    'scripts/check.d/loop': fs.readFileSync(path.join(CHECKOUT, 'scripts/check.d/loop'), 'utf8'),
    '.claude/skills/pinax/loop/map.mjs': fs.existsSync(path.join(LOOP, 'map.mjs')) ? fs.readFileSync(path.join(LOOP, 'map.mjs'), 'utf8') : '',
    '.claude/skills/pinax/loop/a.mjs': '// a.mjs: a planted part of the loop.\nexport const a = () => 1\n',
    '.claude/skills/pinax/loop/map.md': 'stale\n',
    '.claude/skills/pinax/test/one.test.mjs': "import { test } from 'node:test'\ntest('one', () => {})\n",
  }
  for (const [rel, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(dir, rel)), { recursive: true })
    fs.writeFileSync(path.join(dir, rel), text, { mode: rel.startsWith('scripts/') ? 0o755 : 0o644 })
  }
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(NODE_TEST|CHECK_|LOOP_|PINAX_)/.test(k)) delete env[k]
  const done = spawnSync('scripts/check.d/loop', ['.claude/skills/pinax/test/one.test.mjs'], { cwd: dir, env, encoding: 'utf8', timeout: 60000 })
  assert.equal(done.status, 1, done.stdout + done.stderr)
  assert.match(done.stdout + done.stderr, /map\.md/)
})
