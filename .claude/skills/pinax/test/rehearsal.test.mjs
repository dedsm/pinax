// The build loop's offline tests of a release's rehearsal (D-077): when one is due, what drive/pulse says of the last, and
// that a change of how a release is made lands only once its own passed:
// `scripts/dev test .claude/skills/pinax/test/rehearsal.test.mjs`, and every file of the folder in scripts/check.d/loop.
// What starts a rehearsal and what it runs are in tests/tests/install.rs.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { world } from './harness.mjs'
import { gateNext } from './harness-next.mjs'
import { LANE, begun, ghCalls, jobOf, pushedOf, remoteRev, reportOf, runOf, running, started } from './harness-ci.mjs'
import { machine } from './harness-worktrees.mjs'

const MAC = 'custom-release-trial / installed and taken off (macOS, aarch64-apple-darwin)'
const FEDORA = 'custom-release-trial / installed and taken off (Fedora, x86_64-unknown-linux-gnu)'
// As GitHub ends a job no machine took.
const untaken = { ...jobOf(MAC, 'cancelled'), steps: [] }
// And one it cut at the job's time limit, its steps run.
const cut = jobOf(FEDORA, 'cancelled')
const ago = (minutes) => new Date(Date.now() - minutes * 60000).toISOString()

// Whether one is due, and the look.
const run = (headSha, conclusion, { id = 1, minutes = 60, status = 'completed' } = {}) => ({ databaseId: id, workflowName: 'release rehearsal', status, conclusion, headSha, createdAt: ago(minutes), url: `https://ci/${id}` })
const begin = (name) => {
  const m = machine(name)
  return { ...m, start: m.sh(['git', 'rev-parse', 'origin/main'], m.at('main')) }
}
const lands = (m, files) => {
  const at = m.land(files)
  m.sh(['git', 'fetch', '-q', 'origin'], m.at('main'))
  return at
}
const due = (m) => {
  const output = path.join(m.dir, 'output')
  fs.writeFileSync(output, '')
  const script = m.at('main', '.claude/skills/pinax/loop/rehearsed.mjs')
  assert.ok(fs.existsSync(script), 'a script says whether a rehearsal is due')
  const done = spawnSync(process.execPath, [script, 'due'], { cwd: m.at('main'), env: { ...m.env, GITHUB_OUTPUT: output }, encoding: 'utf8' })
  assert.equal(done.status, 0, done.stdout + done.stderr)
  return { said: done.stdout, output: fs.readFileSync(output, 'utf8') }
}
const looked = (m) => {
  const done = m.run('pulse')
  assert.equal(done.status, 0, done.out)
  const found = done.out.split('\n').filter((l) => l.startsWith('release rehearsal: '))
  assert.equal(found.length, 1, done.out)
  return found[0]
}

test('ac259c ac259f: none is due while nothing a release holds or is made by changed since the last that passed, and it says so', () => {
  const m = begin('same')
  lands(m, { 'docs/a.md': 'a\n', 'tests/a.rs': 'a\n' })
  m.answer('runs', JSON.stringify([run(m.start, 'success')]))
  const none = due(m)
  assert.equal(none.output, 'due=false\n', none.said)
  assert.ok(none.said.includes(m.start.slice(0, 12)), none.said)
  assert.match(none.said, /not rehearsed.*nothing.*changed since/)
  assert.match(looked(m), new RegExp(`passed at ${m.start.slice(0, 12)}, begun (60|61) min ago: https://ci/1; nothing .*changed since`))
})

test('ac259c ac259f: one is due once what a release holds, is built from or is made by changed, whichever it is', () => {
  const m = begin('changed')
  let from = m.start
  const holds = ['crates/pinax-cli/src/main.rs', 'web/src/app.tsx', 'app/main.js', 'skills/pinax/SKILL.md', 'nix/package.nix']
  const builtFrom = ['Cargo.toml', 'Cargo.lock', 'flake.nix', 'flake.lock']
  const madeBy = ['dist-workspace.toml', 'scripts/release-trial', 'scripts/release-again.mjs', '.github/build-setup.yml', '.github/tools.env', '.github/actions/node/action.yml', ...['release', 'release-trial', 'release-notes', 'release-again', 'release-rehearsal'].map((n) => `.github/workflows/${n}.yml`)]
  for (const file of [...holds, ...builtFrom, ...madeBy]) {
    const to = lands(m, { [file]: 'changed\n' })
    m.answer('runs', JSON.stringify([run(from, 'success')]))
    const it = due(m)
    assert.equal(it.output, 'due=true\n', `${file}: ${it.said}`)
    assert.ok(it.said.includes(file), it.said)
    const line = looked(m)
    assert.ok(line.includes(`passed at ${from.slice(0, 12)}`) && line.includes(file), line)
    assert.doesNotMatch(line, /nothing/)
    from = to
  }
})

test('ac259c ac259f: one that failed is none that passed: the next night has it again, and the look tells it from one no machine was found for', () => {
  const m = begin('failed')
  const at = lands(m, { 'crates/a.rs': 'a\n' })
  const last = (conclusion, ...jobs) => {
    m.answer('runs', JSON.stringify([run(at, conclusion, { id: 2, minutes: 10 }), run(m.start, 'success')]))
    m.answer('jobs-2', JSON.stringify({ jobs }))
    assert.equal(due(m).output, 'due=true\n', conclusion)
    return looked(m)
  }
  const failed = last('failure', jobOf('plan'), jobOf(FEDORA, 'failure'), jobOf(MAC))
  assert.match(failed, new RegExp(`failed at ${at.slice(0, 12)}, .*https://ci/2`))
  assert.ok(failed.includes(FEDORA) && !failed.includes(MAC), failed)
  assert.doesNotMatch(failed, /no machine/)
  const none = last('cancelled', jobOf('plan'), jobOf(FEDORA), untaken)
  assert.match(none, new RegExp(`no machine .*at ${at.slice(0, 12)}, .*https://ci/2`))
  assert.ok(none.includes(MAC) && !none.includes(FEDORA), none)
  assert.doesNotMatch(none, /failed/)
  const late = last('cancelled', jobOf('plan'), cut, jobOf(MAC))
  assert.match(late, /failed at/, 'a machine had it')
  assert.ok(late.includes(FEDORA), late)
  assert.doesNotMatch(late, /no machine/)
  const both = last('failure', jobOf(FEDORA, 'failure'), untaken)
  assert.match(both, /failed at/, 'a failure is never hidden by a machine that was not found')
})

test('ac259c ac259f: with none yet, or none of a commit main holds, one is due and the look says there is none', () => {
  const m = begin('none')
  const none = due(m)
  assert.equal(none.output, 'due=true\n', none.said)
  assert.match(looked(m), /^release rehearsal: none/)
  const elsewhere = m.commitIn(m.at('specs'), { 'crates/b.rs': 'b\n' }, 'feat: never landed')
  m.answer('runs', JSON.stringify([run(elsewhere, 'success'), run(m.start, '', { id: 3, status: 'in_progress' })]))
  assert.equal(due(m).output, 'due=true\n')
  assert.match(looked(m), /^release rehearsal: none/)
})

// A landing that waits for one.
const round = { config: (c) => Object.assign(c.ci, { timeout: 60, poll: 1, appear: 60 }) }
const REHEARSED = { 'dist-workspace.toml': 'another\n' }
const named = (runs) => runs.map((r) => ({ ...r, name: 'release rehearsal' }))
const CI = runOf(8, 'success')
const passed = named(runOf(9, 'success'))
const merged = (w) => fs.existsSync(path.join(w.fake, 'pr-merged'))
const asksForIt = (w) => ghCalls(w).filter((c) => c.startsWith('run list') && c.includes('release-rehearsal.yml')).length
const changing = (name, files = REHEARSED) => {
  const w = world(name, { ...round, at: 'gated' })
  w.commit(files, 'feat(new): one more')
  gateNext(w)
  return w
}
const ALL = { jobs: [jobOf('plan'), jobOf(FEDORA), jobOf(MAC)] }

test('ac259e: a change of how a release is made waits for its rehearsal, begun or not, and lands once it passed', async () => {
  const w = changing('waits')
  w.answers({ 'runs.json': CI, 'jobs-8.json': { jobs: [jobOf('package (nix)')] }, 'jobs-9.json': ALL })
  const going = begun(w, 'send')
  const more = async (what) => {
    const before = asksForIt(w)
    await going.until(() => asksForIt(w) > before + 1, what)
    assert.equal(merged(w), false, what)
  }
  await more('looked for before GitHub has begun it')
  w.answers({ 'runs.json': [...CI, ...named(running(9))] })
  await more('waited for while it runs')
  await going.until(() => started(w).includes('closing'), "the closing reviewer, who is given CI's own time, waits for no rehearsal")
  assert.equal(merged(w), false)
  w.answers({ 'runs.json': [...CI, ...passed] })
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  assert.ok(merged(w), out)
  assert.deepEqual(reportOf(w).ci.runs.map((r) => r.name), ['CI'], "its time is none of CI's")
})

test('ac259e: a rehearsal that failed, or was cut at its time limit, stops the landing by the job that failed', () => {
  for (const [name, conclusion, one, file] of [['fails', 'failure', jobOf(FEDORA, 'failure'), 'scripts/release-trial'], ['cut', 'cancelled', cut, '.github/workflows/release-trial.yml']]) {
    const w = changing(name, { [file]: 'another\n' })
    w.answers({ 'runs.json': [...CI, ...named(runOf(9, conclusion))], 'jobs-9.json': { jobs: [jobOf('plan'), one, jobOf(MAC)] } })
    const { status, out } = w.loop('send')
    assert.equal(status, 1, out)
    const list = out.slice(out.indexOf('to answer, one list:'))
    assert.ok(list.includes(FEDORA) && !list.includes(MAC), out)
    assert.match(list, /failed/)
    assert.doesNotMatch(out, /never ran/)
    assert.equal(merged(w), false)
    assert.deepEqual(ghCalls(w).filter((c) => c.startsWith('run rerun')), [], 'a machine had it')
  }
})

test('ac259e: one no machine was found for stops it too, told apart from a failure', async () => {
  const w = changing('no-machine')
  const none = (attempt) => w.answers({ 'runs.json': [...CI, ...named(runOf(9, 'cancelled')).map((r) => ({ ...r, attempt }))], 'jobs-9.json': { jobs: [jobOf('plan'), jobOf(FEDORA), untaken] } })
  none(1)
  const going = begun(w, 'send')
  await going.until(() => ghCalls(w).includes('run rerun 9 --failed'), 'asked for again once, as a job of CI is')
  none(2)
  const { status, out } = await going.ended
  assert.equal(status, 1, out)
  assert.ok(out.includes(MAC), out)
  assert.match(out, /no runner/)
  assert.match(out, /never ran/)
  assert.doesNotMatch(out, /CI failed|\) failed/)
  assert.equal(merged(w), false)
})

test('ac259e: a rehearsal of the head before the one that lands is none of it', async () => {
  const w = changing('rebased')
  w.answers({ 'runs.json': [...CI, ...named(running(9))], 'jobs-9.json': ALL })
  const going = begun(w, 'send')
  await going.until(() => asksForIt(w) > 0, 'the first head followed')
  const first = pushedOf(w).pr_head
  w.land(LANE, 'feat(kernel): another lane')
  w.answers({ [`runs-${first}.json`]: [...CI, ...passed] })
  const moved = () => remoteRev(w, 'refs/heads/story/ST01') !== first
  await going.until(moved, 'rebased by GitHub')
  const before = asksForIt(w)
  await going.until(() => asksForIt(w) > before + 1, "the new head's waited for")
  assert.equal(merged(w), false)
  w.answers({ 'runs.json': [...CI, ...passed] })
  const { status, out } = await going.ended
  assert.equal(status, 0, out)
  assert.ok(merged(w))
})

test('ac259e: no other story waits for one, nor asks for it', () => {
  const w = changing('another', { 'crates/pinax-new/src/more.rs': 'pub fn more() {}\n', 'CHANGELOG.md': 'more\n', 'changelog.d/ST01.new.md': 'more\n' })
  w.answers({ 'runs.json': CI })
  const { status, out, err } = w.loop('send')
  assert.equal(status, 0, out + err)
  assert.ok(merged(w))
  assert.equal(asksForIt(w), 0)
})
