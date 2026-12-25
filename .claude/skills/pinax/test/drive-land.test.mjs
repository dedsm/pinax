// The build loop's offline tests of `drive/spec-land` and `drive/watch`, which end with what happened: `scripts/dev test
// .claude/skills/pinax/test/drive-land.test.mjs`, and every file of the folder in scripts/check.d/loop. The scripts run
// from a planted checkout, their loop, GitHub and herdr stand-ins.
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { test } from 'node:test'
import { BASE, CHECKOUT } from './harness.mjs'

// A stand-in for the loop's script: each step's answer from $D/<step>, `<exit> <words>` a line for each ask in its
// turn, the last line kept, and each step it ran noted in $D/steps.
const LOOP = `#!/usr/bin/env node
const fs = require('node:fs')
const d = process.env.D
const step = process.argv[2]
fs.appendFileSync(d + '/steps', step + '\\n')
const lines = fs.readFileSync(d + '/' + step, 'utf8').trim().split('\\n')
const n = fs.readFileSync(d + '/steps', 'utf8').split('\\n').filter((s) => s === step).length
const [, exit, words] = /^(\\d+) (.*)$/.exec(lines[Math.min(n, lines.length) - 1])
console.log(words)
process.exitCode = Number(exit)
`
// What each step answers in a landing that goes well.
const WELL = {
  gate: '0 spec-1: ready: gated and reviewed: run ready, then push',
  next: '0 spec-1: push: gated and reviewed: run ready, then push',
  ready: '0 ready',
  push: '0 pushed abc to story/spec-1: pull request #9 https://pr/9',
  ci: '0 CI passed at abc: land',
  land: '0 merged pull request #9 as 0123456789ab',
  report: '0 specs spec-1 landed: $1.00',
}
const planted = (name, steps = {}, open = []) => {
  const dir = path.join(BASE, name)
  fs.rmSync(dir, { recursive: true, force: true })
  const drive = path.join(dir, 'main/.claude/skills/pinax/drive')
  fs.cpSync(path.join(CHECKOUT, '.claude/skills/pinax/drive'), drive, { recursive: true })
  const specs = path.join(dir, 'specs')
  const sh = (argv, cwd = specs) => {
    const done = spawnSync(argv[0], argv.slice(1), { cwd, encoding: 'utf8', env: { ...process.env, GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_SYSTEM: '/dev/null', GIT_AUTHOR_NAME: 'T', GIT_AUTHOR_EMAIL: 't@example.invalid', GIT_COMMITTER_NAME: 'T', GIT_COMMITTER_EMAIL: 't@example.invalid' } })
    if (done.status !== 0) throw new Error(`setting up the test: ${argv.join(' ')} failed: ${done.stderr}`)
  }
  sh(['git', 'init', '-q', '--bare', '-b', 'main', path.join(dir, 'remote.git')], dir)
  sh(['git', 'clone', '-q', path.join(dir, 'remote.git'), specs], dir)
  fs.mkdirSync(path.join(specs, '.claude/skills/pinax/loop'), { recursive: true })
  fs.writeFileSync(path.join(specs, '.claude/skills/pinax/loop/loop.mjs'), LOOP.replace("const fs = require('node:fs')", "import fs from 'node:fs'"))
  sh(['git', 'add', '.'])
  sh(['git', 'commit', '-q', '-m', 'chore: the start'])
  sh(['git', 'push', '-q', 'origin', 'main'])
  const d = path.join(dir, 'd')
  fs.mkdirSync(path.join(d, 'bin'), { recursive: true })
  for (const [step, answer] of Object.entries({ ...WELL, ...steps })) fs.writeFileSync(path.join(d, step), `${answer}\n`)
  // The open pull requests at each ask, the last kept; a wait slept is noted, never slept.
  open.forEach((prs, i) => fs.writeFileSync(path.join(d, `open-${i + 1}`), JSON.stringify(prs)))
  const bin = (tool, text) => fs.writeFileSync(path.join(d, 'bin', tool), `#!/usr/bin/env bash\n${text}\n`, { mode: 0o755 })
  bin('gh', `[[ "$1 $2" == "pr list" ]] || exit 0
n=$(($(cat "$D/asked" 2>/dev/null || echo 0) + 1)); echo "$n" > "$D/asked"
while ((n > 0)) && [[ ! -f $D/open-$n ]]; do n=$((n - 1)); done
answer='[]'; ((n == 0)) || answer=$(cat "$D/open-$n")
q=; while (($#)); do case $1 in --jq | -q) q=$2; shift 2 ;; *) shift ;; esac; done
if [[ -n $q ]]; then jq -r "$q" <<<"$answer"; else echo "$answer"; fi`)
  bin('sleep', 'echo "$1" >> "$D/slept"')
  bin('date', 'if [[ ${1-} == +%s ]]; then t=0; while read -r s; do t=$((t + s)); done < <(cat "$D/slept" 2>/dev/null); echo "$t"; else exec env -i PATH="${PATH#*:}" date "$@"; fi')
  bin('hc', `echo "$*" >> "$D/hc"; case $1 in get) cat "$D/session" 2>/dev/null || exit 1 ;; read) echo "its last screen" ;; esac`)
  const run = (script, ...args) => {
    const done = spawnSync('bash', [path.join(drive, script), ...args], { cwd: specs, encoding: 'utf8', timeout: 60000, env: { ...process.env, D: d, PATH: `${path.join(d, 'bin')}:${process.env.PATH}`, GIT_CONFIG_GLOBAL: '/dev/null' } })
    const out = `${done.stdout}${done.stderr}`
    const steps = fs.existsSync(path.join(d, 'steps')) ? fs.readFileSync(path.join(d, 'steps'), 'utf8').split('\n').filter(Boolean) : []
    return { status: done.status, out, last: done.stdout.trim().split('\n').pop(), steps }
  }
  return { d, specs, run }
}
const STORY = [{ number: 7, headRefName: 'story/ST155', title: 'feat(x): a thing' }]

test('AC150e: spec-land waits while a story pull request is open, saying which, then lands and says so last', () => {
  const t = planted('ac150e-waits', {}, [STORY, STORY, []])
  const done = t.run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /#7[^\n]*story\/ST155|story\/ST155[^\n]*#7/)
  assert.ok(fs.existsSync(path.join(t.d, 'slept')), 'it waited')
  assert.match(done.last, /^landed\b/)
  assert.ok(done.steps.includes('land') && done.steps.includes('report'), String(done.steps))
})

test('AC150e: spec-land lands nothing once its wait runs out, 40 minutes or the time given, and ends 1 saying so', () => {
  for (const [args, least, most] of [[[], 2400, 2520], [['5'], 300, 420]]) {
    const t = planted(`ac150e-out-${args.length}`, {}, [STORY])
    const done = t.run('spec-land', ...args)
    assert.equal(done.status, 1, done.out)
    assert.match(done.last, /#7/)
    assert.doesNotMatch(done.last, /^landed/)
    assert.deepEqual(done.steps.filter((s) => ['push', 'land', 'report'].includes(s)), [], 'nothing landed')
    const slept = fs.readFileSync(path.join(t.d, 'slept'), 'utf8').split('\n').reduce((n, s) => n + Number(s || 0), 0)
    assert.ok(slept >= least && slept <= most, `${slept} s waited`)
  }
})

test('AC150e: spec-land follows CI while it runs and a pull request GitHub rebased, and says landed only of a merged one', () => {
  const running = '0 CI on pull request #9: still running: run ci again'
  const rebased = '0 pull request #9 was behind origin/main: GitHub rebased it, its head now 0123456789ab: run ci, then land again'
  const t = planted('ac150e-follows', { ci: `${running}\n${WELL.ci}`, land: `${rebased}\n${WELL.land}` })
  const done = t.run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.match(done.last, /^landed\b/)
  assert.deepEqual(done.steps.filter((s) => ['ci', 'land', 'report'].includes(s)), ['ci', 'ci', 'land', 'ci', 'land', 'report'])
  for (const [name, steps, last] of [['never-merged', { land: rebased }, 'land'], ['never-ends', { ci: running }, 'ci']]) {
    const never = planted(`ac150e-${name}`, steps).run('spec-land')
    assert.equal(never.status, 1, `${name}: ${never.out}`)
    assert.doesNotMatch(never.last, /^landed/, name)
    assert.equal(never.steps.pop(), last, `${name}: nothing reported as landed`)
  }
})

test('AC150e: a step that refuses ends spec-land there, 1, its last line what stopped it, and a specs pull request is never waited for', () => {
  for (const [step, words] of [
    ['gate', '1 gate at abc: failed'],
    ['ready', '1 no gate at HEAD'],
    ['push', '1 origin/main moved'],
    ['ci', '1 CI failed at abc: land waits for its fix'],
    ['land', '1 pull request #9 was not merged'],
  ]) {
    const t = planted(`ac150e-${step}`, { [step]: words, ...(step === 'gate' ? { next: '0 spec-1: gate: no gate at HEAD' } : {}) }, [[{ number: 9, headRefName: 'story/spec-1', title: 'docs: x' }]])
    const done = t.run('spec-land')
    assert.equal(done.status, 1, `${step}: ${done.out}`)
    assert.ok(done.last.includes(words.slice(2)), `${step}: ${done.last}`)
    assert.doesNotMatch(done.last, /^landed/)
    assert.equal(done.steps.filter((s) => s !== 'next').pop(), step, `${step}: nothing after it: ${done.steps}`)
  }
})

test('AC150f: watch ends 1 for a session that is not there or that ended with no report, and 0 once its report is written', () => {
  const live = (state) => JSON.stringify({ state: 'live', status: { state } })
  const none = planted('ac150f-none').run('watch', 'st155', 'ST155')
  assert.equal(none.status, 1, none.out)
  assert.match(none.out, /st155/)
  const ended = planted('ac150f-ended')
  fs.writeFileSync(path.join(ended.d, 'session'), JSON.stringify({ state: 'exited' }))
  assert.equal(ended.run('watch', 'st155', 'ST155').status, 1)
  const well = planted('ac150f-well')
  const reports = path.join(well.specs, '.git/pinax-loop/reports')
  fs.mkdirSync(reports, { recursive: true })
  fs.writeFileSync(path.join(reports, 'ST155--s.json'), '{}')
  fs.writeFileSync(path.join(well.d, 'session'), live('idle'))
  const done = well.run('watch', 'st155', 'ST155')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /its last screen/)
  // Ended after its report was written: watched to its end.
  fs.writeFileSync(path.join(well.d, 'session'), JSON.stringify({ state: 'exited' }))
  assert.equal(well.run('watch', 'st155', 'ST155').status, 0)
})
