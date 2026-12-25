// The build loop's offline tests of the worktree `drive/start` makes for a build, and of `main` kept compiled, which it
// starts as a copy of: `scripts/dev test .claude/skills/pinax/test/drive-worktree.test.mjs`, and every file of the folder
// in scripts/check.d/loop. The machine each test builds is harness-worktrees.mjs's.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { compiled, machine, started, until } from './harness-worktrees.mjs'

const read = (file) => fs.readFileSync(file, 'utf8')
const mtime = (file) => fs.statSync(file).mtimeMs

test("ac158a: drive/start makes a worktree named after the story at origin/main, with main's own Claude Code settings, and starts the build there", async () => {
  const m = machine('ac158a')
  // main is behind origin: the worktree is at origin's.
  const tip = m.land({ 'src/c.txt': 'c\n' })
  started(m)
  assert.deepEqual(m.trees().filter((t) => t !== 'repo.git').sort(), ['main', 'specs', 'st01'])
  assert.equal(m.sh(['git', 'rev-parse', 'HEAD'], m.at('st01')), tip)
  assert.equal(m.sh(['git', 'status', '--porcelain'], m.at('st01')), '')
  assert.equal(read(m.at('st01', '.claude/settings.local.json')), read(m.at('main', '.claude/settings.local.json')))
  const ran = m.asked('hc').find((l) => l.startsWith('run '))
  assert.ok(ran.includes(`--cwd ${m.at('st01')} `) && ran.includes('--name st01 '), ran)
  assert.ok(m.asked('hc').some((l) => l.startsWith('send st01 /pinax:feat EP1 ST01')))
  await until('its own compile', () => m.asked('compiles').includes('end st01'))
})

test('ac158a: a worktree already there is refused, saying how to go on with its build or remove it, and is left as it is', async () => {
  const m = machine('ac158a-there')
  started(m)
  await until('its own compile', () => m.asked('compiles').includes('end st01'))
  m.put(m.at('st01', 'tmp/loop/ST01/brief.json'), '{}')
  const asked = m.asked('hc').length
  const again = m.run('start', 'EP1', 'ST01')
  assert.equal(again.status, 1, again.out)
  assert.match(again.out, /\/pinax:feat EP1 ST01/)
  assert.match(again.out, /drive\/remove ST01/)
  assert.ok(again.out.includes(m.at('st01')), again.out)
  assert.ok(fs.existsSync(m.at('st01', 'tmp/loop/ST01/brief.json')))
  assert.equal(m.asked('hc').length, asked, 'no session started')
})

test('ac158a: a start the loop refuses leaves no worktree', () => {
  const m = machine('ac158a-refused')
  m.answer('refused', 'ST01: it depends on ST00, which is open')
  const done = m.run('start', 'EP1', 'ST01')
  assert.equal(done.status, 1, done.out)
  assert.match(done.out, /it depends on ST00, which is open/)
  assert.ok(!fs.existsSync(m.at('st01')) && !m.trees().includes('st01'), String(m.trees()))
})

test("ac158b: the new worktree holds main's compiled files, its web packages and its sources' times, and compiles nothing itself", () => {
  const m = machine('ac158b')
  compiled(m)
  started(m)
  for (const rel of ['target/debug/app', 'web/node_modules/primer/index.js', 'web/dist/index.html']) {
    assert.equal(read(m.at('st01', rel)), read(m.at('main', rel)), rel)
    assert.equal(mtime(m.at('st01', rel)), mtime(m.at('main', rel)), rel)
  }
  for (const rel of m.sh(['git', 'ls-files'], m.at('main')).split('\n')) assert.equal(mtime(m.at('st01', rel)), mtime(m.at('main', rel)), rel)
  assert.equal(m.sh(['git', 'status', '--porcelain'], m.at('st01')), '')
  assert.deepEqual(m.asked('compiles'), ['begin main', 'end main'])
})

// Why a worktree starts compiling itself, each planted once main is compiled.
for (const [why, plant] of [
  ['the file system cannot share a copy', (m) => m.answer('no-reflink')],
  ["main is not compiled at origin's commit", (m) => m.land({ 'src/c.txt': 'c\n' })],
  ['main holds a change', (m) => m.put(m.at('main', 'src/a.txt'), 'changed\n')],
  ['main failed to compile where it stands', (m) => {
    m.land({ 'src/c.txt': 'c\n' })
    m.answer('compile-fails')
    assert.notEqual(m.run('compile-main').status, 0)
    m.unanswer('compile-fails')
  }],
]) {
  test(`ac158b: where ${why}, it starts compiling at once while the session reads`, async () => {
    const m = machine(`ac158b-${why.replace(/\W+/g, '-')}`)
    compiled(m)
    plant(m)
    m.answer('hold-st01')
    started(m)
    // The start is over and the session has its prompt; the compile goes on, nothing of main's in its way.
    assert.ok(m.asked('hc').some((l) => l.startsWith('send st01 ')))
    await until('its own compile', () => m.asked('compiles').includes('begin st01'))
    assert.ok(!fs.existsSync(m.at('st01', 'target/debug/app')), "none of main's compiled files")
    m.unanswer('hold-st01')
    await until('its own compile', () => m.asked('compiles').includes('end st01'))
    assert.match(read(m.at('st01', 'target/debug/app')), /^st01 /)
  })
}

test('ac158h: compile-main brings main to origin/main, compiles it there and says when it is done, and does nothing twice', () => {
  const m = machine('ac158h')
  const tip = m.land({ 'src/c.txt': 'c\n' })
  const done = compiled(m)
  assert.equal(m.sh(['git', 'rev-parse', 'main'], m.repo), tip)
  assert.equal(read(m.at('main', 'target/debug/app')), `main ${tip}\n`)
  assert.match(done.last, /compiled/)
  assert.ok(done.last.includes(tip.slice(0, 12)), done.last)
  compiled(m)
  assert.deepEqual(m.asked('compiles'), ['begin main', 'end main'])
})

test('ac158h: a main that holds changes, or a commit of its own, is left as it is, and that is said', () => {
  for (const [name, plant] of [
    ['changes', (m) => m.put(m.at('main', 'src/a.txt'), 'changed\n')],
    ['commits', (m) => m.commitIn(m.at('main'), { 'src/d.txt': 'd\n' }, 'feat: not landed')],
  ]) {
    const m = machine(`ac158h-${name}`)
    plant(m)
    const was = m.sh(['git', 'rev-parse', 'HEAD'], m.at('main'))
    m.land({ 'src/c.txt': 'c\n' })
    const done = m.run('compile-main')
    assert.match(done.out, /main is left as it is/, name)
    if (name === 'changes') assert.equal(read(m.at('main', 'src/a.txt')), 'changed\n')
    assert.match(done.out, name === 'changes' ? /src\/a\.txt/ : /not landed/, name)
    assert.equal(m.sh(['git', 'rev-parse', 'HEAD'], m.at('main')), was, name)
    assert.deepEqual(m.asked('compiles'), [], name)
  }
})

test('ac158h: past 30 GB the compiled files of main are emptied before it compiles', () => {
  for (const [gb, kept] of [['30', true], ['31', false]]) {
    const m = machine(`ac158h-${gb}`)
    compiled(m)
    m.put(m.at('main', 'target/debug/old'), 'old\n')
    m.answer('size', gb)
    m.land({ 'src/c.txt': 'c\n' })
    compiled(m)
    assert.equal(fs.existsSync(m.at('main', 'target/debug/old')), kept, `${gb} GB`)
    assert.ok(fs.existsSync(m.at('main', 'target/debug/app')))
  }
})

test('ac158h: main is not compiled while a copy of it is taken', async () => {
  const m = machine('ac158h-copying')
  compiled(m)
  m.answer('hold-cp')
  const start = m.beside('start', 'EP1', 'ST01')
  await until('the copy', () => m.asked('copies').length > 0)
  m.land({ 'src/c.txt': 'c\n' })
  const compile = m.beside('compile-main')
  // The run beside it has asked git where main stands, or waits: it gets as long as a whole run takes.
  await new Promise((r) => setTimeout(r, 1000))
  assert.deepEqual(m.asked('compiles'), ['begin main', 'end main'], 'nothing compiled under the copy')
  m.unanswer('hold-cp')
  for (const done of await Promise.all([start, compile])) assert.equal(done.status, 0, done.out)
  assert.deepEqual(m.asked('compiles'), ['begin main', 'end main', 'begin main', 'end main'])
  assert.notEqual(read(m.at('st01', 'target/debug/app')), read(m.at('main', 'target/debug/app')), 'the copy is of main as it was')
})

test('ac158h: one such run at a time, each landing compiled, and no copy is taken while it runs', async () => {
  const m = machine('ac158h-one')
  compiled(m)
  m.land({ 'src/c.txt': 'c\n' })
  m.answer('hold-main')
  const first = m.beside('compile-main')
  await until('the first run', () => m.asked('compiles').filter((l) => l === 'begin main').length === 2)
  const second = m.beside('compile-main')
  started(m)
  assert.ok(!fs.existsSync(m.at('st01', 'target/debug/app')) || /^st01 /.test(read(m.at('st01', 'target/debug/app'))), 'nothing copied of a main being compiled')
  await until('its own compile', () => m.asked('compiles').includes('end st01'))
  // Another landing while the first run compiles: the second run is its.
  const tip = m.land({ 'src/d.txt': 'd\n' })
  assert.equal(m.asked('compiles').filter((l) => l === 'begin main').length, 2, 'the second run waits')
  m.unanswer('hold-main')
  for (const done of await Promise.all([first, second])) assert.equal(done.status, 0, done.out)
  assert.deepEqual(m.asked('compiles').filter((l) => l.endsWith(' main')), ['begin main', 'end main', 'begin main', 'end main', 'begin main', 'end main'])
  assert.equal(read(m.at('main', 'target/debug/app')), `main ${tip}\n`)
})

test("ac158h: after the specs' landing spec-land compiles main, its last line still what landed", () => {
  const m = machine('ac158h-specs')
  const tip = m.land({ 'src/c.txt': 'c\n' })
  const done = m.run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.match(done.last, /^landed\b/)
  assert.ok(m.asked('compiles').includes('end main'), done.out)
  assert.equal(read(m.at('main', 'target/debug/app')), `main ${tip}\n`)
  // A main that cannot be compiled is said, and is no failure of the landing.
  m.put(m.at('main', 'src/a.txt'), 'changed\n')
  const left = m.run('spec-land')
  assert.equal(left.status, 0, left.out)
  assert.match(left.out, /main is left as it is/)
  assert.match(left.last, /^landed\b/)
})

// Crates that reach their checkout in each way the real tree does: by the folder they were compiled in, at run time (the
// tests' fixtures and the program they drive) and in what a build script writes (the list of the test files); and an app
// built into the program. `other` reaches it in none.
const CRATES = {
  'Cargo.toml': '[workspace]\nmembers = ["here", "app", "other"]\nresolver = "3"\n',
  'here/Cargo.toml': '[package]\nname = "here"\nversion = "0.1.0"\nedition = "2024"\n',
  'here/build.rs': `fn main() {
    println!("cargo::rerun-if-changed={}/listed.txt", env!("CARGO_MANIFEST_DIR"));
    let out = std::path::Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("listed.rs");
    std::fs::write(out, format!("const LISTED: &str = {:?};", concat!(env!("CARGO_MANIFEST_DIR"), "/listed.txt"))).expect("written");
}
`,
  'here/src/main.rs': `include!(concat!(env!("OUT_DIR"), "/listed.rs"));
fn main() {
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let app = std::process::Command::new(here.join("../target/debug/app-of-it")).output().expect("the program");
    for text in [std::fs::read(here.join("fixture.txt")).expect("the fixture"), std::fs::read(LISTED).expect("the listed file"), app.stdout] {
        print!("{}", String::from_utf8(text).expect("text"));
    }
}
`,
  'here/fixture.txt': "main's fixture\n",
  'here/listed.txt': "main's list\n",
  'app/Cargo.toml': '[package]\nname = "app-of-it"\nversion = "0.1.0"\nedition = "2024"\n',
  'app/src/main.rs': 'fn main() {\n    print!("{}", include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/dist/index.html")));\n}\n',
  'other/Cargo.toml': '[package]\nname = "other"\nversion = "0.1.0"\nedition = "2024"\n',
  'other/src/lib.rs': 'pub fn other() {}\n',
  'Cargo.lock': `# This file is automatically @generated by Cargo.\n# It is not intended for manual editing.\nversion = 4\n${['app-of-it', 'here', 'other'].map((n) => `\n[[package]]\nname = "${n}"\nversion = "0.1.0"\n`).join('')}`,
}
test("ac158i: a copy's programs find its own program, fixtures and web app, never those of the checkout it was copied from, and only they compile again", () => {
  const m = machine('ac158i', CRATES)
  compiled(m)
  started(m)
  assert.deepEqual(m.asked('compiles'), ['begin main', 'end main'], 'it starts as a copy')
  for (const [rel, text] of [['here/fixture.txt', "the copy's fixture\n"], ['here/listed.txt', "the copy's list\n"], ['web/dist/index.html', "the copy's app\n"]]) fs.writeFileSync(m.at('st01', rel), text)
  const cargo = (...args) => spawnSync('cargo', args, { cwd: m.at('st01'), encoding: 'utf8', env: { ...process.env, CARGO_TARGET_DIR: m.at('st01', 'target') } })
  const all = "the copy's fixture\nthe copy's list\nthe copy's app\n"
  // Beside main, whose files a program could still find; then with main out of its sight.
  for (const sight of ['in sight', 'out of sight']) {
    if (sight === 'out of sight') fs.renameSync(m.at('main'), path.join(m.dir, 'elsewhere'))
    const built = cargo('build', '--offline', '--workspace', '-v')
    assert.equal(built.status, 0, built.stderr)
    assert.match(built.stderr, /Fresh other /, built.stderr)
    const ran = cargo('run', '--offline', '-q', '-p', 'here')
    assert.equal(ran.stdout, all, `main ${sight}: ${ran.stderr}`)
  }
})
