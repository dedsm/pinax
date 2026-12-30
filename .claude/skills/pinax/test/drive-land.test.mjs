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
// turn, the last line kept, and each step it ran noted in $D/steps, with HEAD in $D/heads. `next` with no such file names
// what HEAD still lacks of what the steps that passed did at it, as the loop's own does. What is in $D/during-<step> is
// run once, while that step does.
const LOOP = `#!/usr/bin/env node
const fs = require('node:fs')
const d = process.env.D
const step = process.argv[2]
const at = require('node:child_process').execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim()
const file = (name) => d + '/' + name
const done = fs.existsSync(file('done')) ? JSON.parse(fs.readFileSync(file('done'), 'utf8')) : {}
if (step === 'next' && !fs.existsSync(file('next'))) {
  const lacks = (name) => done[name] !== at
  const said = lacks('gate') ? ['gate', 'no gate record for HEAD', 'gate']
    : fs.existsSync(file('findings')) && done.sent ? ['fix', 'findings open: ' + fs.readFileSync(file('findings'), 'utf8').trim() + ': fix each in a commit or answer it in writing', 'review answer <id>']
      : fs.existsSync(file('taken-up')) && done.sent ? ['fix', 'CI failed a job: fix it in a commit, or send again', 'git commit', true]
        : ['review', 'no review yet by spec', 'send']
  if (process.argv.includes('--json')) console.log(JSON.stringify({ story: 'spec-1', step: said[0], why: said[1], run: 'node loop.mjs ' + said[2], ...(said[3] ? { taken_up: true } : {}) }))
  else console.log('spec-1: ' + said[0] + ': ' + said[1])
  process.exit(0)
}
fs.appendFileSync(d + '/steps', step + '\\n')
fs.appendFileSync(d + '/heads', step + ' ' + at + '\\n')
if (fs.existsSync(file('during-' + step))) {
  const text = fs.readFileSync(file('during-' + step), 'utf8')
  fs.rmSync(file('during-' + step))
  require('node:child_process').execFileSync('bash', ['-c', text])
}
const lines = fs.readFileSync(d + '/' + step, 'utf8').trim().split('\\n')
const n = fs.readFileSync(d + '/steps', 'utf8').split('\\n').filter((s) => s === step).length
const [, exit, words] = /^(\\d+) (.*)$/.exec(lines[Math.min(n, lines.length) - 1])
if (step === 'send') done.sent = true
if (exit === '0' || step === 'send') {
  done[step] = at
  fs.writeFileSync(file('done'), JSON.stringify(done))
}
if (step === 'next' && process.argv.includes('--json')) {
  const [, story, name, why] = /^([^:]+): ([^:]+): (.*)$/.exec(words)
  console.log(JSON.stringify({ story, step: name, why, run: 'node loop.mjs ' + name }))
} else console.log(words.replaceAll('|', '\\n'))
process.exitCode = Number(exit)
`
// What each step answers in a landing that goes well.
const WELL = {
  gate: '0 spec-1: review: no review yet by spec',
  send: '0 the spec reviewer found nothing|CI passed at abc|merged pull request #9 as 0123456789ab',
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
  fs.writeFileSync(path.join(specs, '.claude/skills/pinax/loop/loop.mjs'), LOOP.replace("const fs = require('node:fs')", "import fs from 'node:fs'\nimport { createRequire } from 'node:module'\nconst require = createRequire(import.meta.url)"))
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
  // What is in $D/look-<n> is run at the n-th wait.
  bin('sleep', 'echo "$1" >> "$D/slept"; f=$D/look-$(wc -l < "$D/slept" | tr -d " "); [[ ! -f $f ]] || bash "$f"')
  bin('date', 'if [[ ${1-} == +%s ]]; then t=0; while read -r s; do t=$((t + s)); done < <(cat "$D/slept" 2>/dev/null); echo "$t"; else exec env -i PATH="${PATH#*:}" date "$@"; fi')
  bin('hc', `echo "$*" >> "$D/hc"; case $1 in get) cat "$D/session" 2>/dev/null || exit 1 ;; read) echo "its last screen" ;; esac`)
  const run = (script, ...args) => {
    const done = spawnSync('bash', [path.join(drive, script), ...args], { cwd: specs, encoding: 'utf8', timeout: 60000, env: { ...process.env, D: d, PATH: `${path.join(d, 'bin')}:${process.env.PATH}`, GIT_CONFIG_GLOBAL: '/dev/null' } })
    const out = `${done.stdout}${done.stderr}`
    const steps = fs.existsSync(path.join(d, 'steps')) ? fs.readFileSync(path.join(d, 'steps'), 'utf8').split('\n').filter(Boolean) : []
    return { status: done.status, out, last: done.stdout.trim().split('\n').pop(), steps }
  }
  return { d, specs, run, sh }
}
const STORY = [{ number: 7, headRefName: 'story/ST155', title: 'feat(x): a thing' }]

test('AC150e: spec-land waits while a story pull request is open, saying which, then lands and says so last', () => {
  const t = planted('ac150e-waits', {}, [STORY, STORY, []])
  const done = t.run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /#7[^\n]*story\/ST155|story\/ST155[^\n]*#7/)
  assert.ok(fs.existsSync(path.join(t.d, 'slept')), 'it waited')
  assert.match(done.last, /^landed\b/)
  assert.ok(done.steps.includes('send') && !done.steps.includes('report'), String(done.steps))
})

const waited = (t) => fs.readFileSync(path.join(t.d, 'slept'), 'utf8').split('\n').reduce((n, s) => n + Number(s || 0), 0)

test('ac233c: spec-land waits as long as a story pull request is open, however long, and says which only when that changes', () => {
  const OTHER = { number: 8, headRefName: 'story/ST156', title: 'feat(y): another' }
  // Ten looks, two days between the first two: one alone, a second beside it, the second alone.
  const t = planted('ac233c-waits', {}, [STORY, STORY, STORY, STORY, [...STORY, OTHER], [...STORY, OTHER], [...STORY, OTHER], [OTHER], [OTHER], [OTHER], []])
  fs.writeFileSync(path.join(t.d, 'look-1'), 'echo 172800 >> "$D/slept"\n')
  const done = t.run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.match(done.last, /^landed\b/)
  assert.ok(waited(t) > 172800, `${waited(t)} s waited`)
  const said = done.out.split('\n').filter((l) => /story\/ST15[56]/.test(l))
  assert.deepEqual(said.map((l) => l.match(/#\d+/g)), [['#7'], ['#7', '#8'], ['#8']], done.out)
})

test('AC150e, ac233c: given minutes, spec-land lands nothing once they ran out, and ends 1 saying so', () => {
  const t = planted('ac150e-out', {}, [STORY])
  const done = t.run('spec-land', '5')
  assert.equal(done.status, 1, done.out)
  assert.match(done.last, /#7/)
  assert.doesNotMatch(done.last, /^landed/)
  assert.deepEqual(done.steps.filter((s) => ['send', 'report'].includes(s)), [], 'nothing landed')
  assert.ok(waited(t) >= 300 && waited(t) <= 420, `${waited(t)} s waited`)
  assert.equal(done.out.match(/^waiting: /gm).length, 1, 'said once, as nothing changed')
  // None to wait: it ends at its first look.
  const none = planted('ac233c-none', {}, [STORY])
  assert.equal(none.run('spec-land', '0').status, 1)
  assert.ok(!fs.existsSync(path.join(none.d, 'slept')))
})

test('AC150e: spec-land takes up a round that has not answered, and says landed only of a merged change', () => {
  const waiting = '0 not answered after 50 minutes: the spec reviewer, CI: send again, which takes the round up where it is'
  const done = planted('ac150e-follows', { send: `${waiting}\n${WELL.send}` }).run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.match(done.last, /^landed\b/)
  assert.deepEqual(went(done), ['gate', 'send', 'send'])
  const never = planted('ac150e-never-ends', { send: waiting }).run('spec-land')
  assert.equal(never.status, 1, never.out)
  assert.match(never.last, /not answered[^\n]*spec reviewer, CI[^\n]*drive\/spec-land again/)
  assert.equal(never.steps.pop(), 'send', 'nothing reported as landed')
})

test('AC150e: a step that refuses ends spec-land there, 1, its last line what stopped it, and a specs pull request is never waited for', () => {
  for (const [step, words] of [
    ['gate', '1 gate at abc: failed'],
    ['send', '1 pull request #9 was not merged'],
  ]) {
    const t = planted(`ac150e-${step}`, { [step]: words, ...(step === 'gate' ? { next: '0 spec-1: gate: no gate at HEAD' } : {}) }, [[{ number: 9, headRefName: 'story/spec-1', title: 'docs: x' }]])
    const done = t.run('spec-land')
    assert.equal(done.status, 1, `${step}: ${done.out}`)
    assert.ok(done.last.includes(words.slice(2)), `${step}: ${done.last}`)
    assert.doesNotMatch(done.last, /^landed/)
    assert.equal(done.steps.filter((s) => s !== 'next').pop(), step, `${step}: nothing after it: ${done.steps}`)
  }
})

// The steps of a landing, but for the asks of what is next.
const went = (done) => done.steps.filter((s) => s !== 'next')
const commitOf = (file) => `echo x > ${file} && git add ${file} && git -c user.name=T -c user.email=t@example.invalid commit -q -m 'docs: ${file}'`

test('ac167c: spec-land takes a committed change the whole way, the review that is due started by it', () => {
  const t = planted('ac167c-whole')
  t.sh(['bash', '-c', commitOf('a.md')])
  const done = t.run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.deepEqual(went(done), ['gate', 'send'])
  assert.match(done.last, /^landed\b/)
})

test('ac167c: spec-land stops at a finding, saying which and how to go on, and nothing lands', () => {
  const t = planted('ac167c-finding', { findings: 'R1, R2', send: `1 to answer, one list:\n${WELL.send}` })
  const done = t.run('spec-land')
  assert.equal(done.status, 1, done.out)
  assert.deepEqual(went(done), ['gate', 'send'])
  for (const said of [/R1, R2/, /drive\/spec review answer/, /--fixed/, /--reject/, /drive\/spec-land/]) assert.match(done.last, said)
  // Answered, the same command goes on from there.
  fs.rmSync(path.join(t.d, 'findings'))
  const again = t.run('spec-land')
  assert.equal(again.status, 0, again.out)
  assert.deepEqual(went(again), ['gate', 'send', 'send'], 'gated once')
})

test("AC179b: spec-land stops at a job the older head's run failed, nothing pushed, and run again asks send to push", () => {
  const t = planted('ac179b-taken-up', { 'taken-up': '', send: `1 nothing is pushed: CI failed a job\n${WELL.send}` })
  const done = t.run('spec-land')
  assert.equal(done.status, 1, done.out)
  assert.deepEqual(went(done), ['gate', 'send'])
  assert.match(done.last, /^stopped at fix: CI failed a job/)
  const again = t.run('spec-land')
  assert.equal(again.status, 0, again.out)
  assert.deepEqual(went(again), ['gate', 'send', 'send'])
})

test('ac167c: a reviewer that gives no answer ends spec-land there, saying so', () => {
  const done = planted('ac167c-no-answer', { send: '1 spec reviewer: no answer, nothing recorded' }).run('spec-land')
  assert.equal(done.status, 1, done.out)
  assert.deepEqual(went(done), ['gate', 'send'])
  assert.match(done.last, /spec reviewer: no answer/)
})

test('ac167c: spec-land stops at a rebase with a conflict, naming the file and how to go on, and nothing is gated', () => {
  const t = planted('ac167c-conflict')
  t.sh(['bash', '-c', 'echo theirs > a.md && git add a.md && git commit -q -m theirs && git push -q origin HEAD:main && git reset -q --hard HEAD~1'])
  t.sh(['bash', '-c', commitOf('a.md')])
  const done = t.run('spec-land')
  assert.equal(done.status, 1, done.out)
  assert.deepEqual(went(done), [])
  for (const said of [/rebase/, /\ba\.md\b/, /git rebase --continue/, /drive\/spec-land/]) assert.match(done.last, said)
  // As it says to: the rebase it left goes on, and the same command lands the change.
  t.sh(['bash', '-c', 'echo both > a.md && git add a.md && GIT_EDITOR=true git rebase --continue'])
  const again = t.run('spec-land')
  assert.equal(again.status, 0, again.out)
  assert.match(again.last, /^landed\b/)
})

test('ac167c: of two reviewers, the last line names the one that gave no answer, and how to go on', () => {
  const done = planted('ac167c-two', { send: '1 spec reviewer s1:|  no findings|architecture reviewer: no answer, nothing recorded: it failed' }).run('spec-land')
  assert.equal(done.status, 1, done.out)
  assert.match(done.last, /architecture reviewer: no answer/)
  assert.match(done.last, /drive\/spec-land/)
})

test('ac253b: spec-land asks the gate again when no turn was free, and lands', () => {
  const t = planted('ac253b-no-turn', { gate: `2 the check waits for a turn, 5 minutes at most: turn 1: another|gate at abc: not run: no turn was free in 300 s: ask the gate again\n${WELL.gate}` })
  const done = t.run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.match(done.out, /no turn was free/)
  assert.deepEqual(went(done), ['gate', 'gate', 'send'])
})

test('ac253b: a gate that waited for its turn and then failed is what spec-land says stopped it', () => {
  const t = planted('ac253b-failed', { gate: '1 the check waits for a turn, 5 minutes at most: turn 1: another|gate at abc: failed|  - prose' })
  const done = t.run('spec-land')
  assert.equal(done.status, 1, done.out)
  assert.match(done.last, /gate at abc: failed: prose/)
})

test('ac167c: a gate that failed and a red CI run say how each is asked again', () => {
  for (const [name, steps] of [
    ['gate', { gate: '1 gate at abc: failed' }],
    ['gate-again', { next: '0 spec-1: fix: the gate failed at HEAD: archcheck' }],
    ['ci', { next: '0 spec-1: fix: CI failed at abc: prose: fix it in a commit of its own; then gate, and send' }],
    ['ci-again', { next: '0 spec-1: stop: CI failed at abc: prose: fix it in a commit of its own' }],
  ]) {
    const done = planted(`ac167c-again-${name}`, steps).run('spec-land')
    assert.equal(done.status, 1, done.out)
    assert.ok(done.last.includes(`drive/spec ${name.split('-')[0]}`), `${name}: ${done.last}`)
    assert.match(done.last, /commit.*drive\/spec-land/)
  }
})

test('ac167c: a commit made while the change merges, which the landing takes off the branch, is named', () => {
  const t = planted('ac167c-during-land', { 'during-send': `${commitOf('late.md')} && git rev-parse HEAD > "$D/late" && git reset -q --keep HEAD~1` })
  t.sh(['bash', '-c', commitOf('a.md')])
  const done = t.run('spec-land')
  assert.equal(done.status, 0, done.out)
  const late = fs.readFileSync(path.join(t.d, 'late'), 'utf8').trim()
  assert.match(done.out, new RegExp(`not in it.*git cherry-pick.*${late.slice(0, 12)}`))
  assert.match(done.last, /^landed\b/)
})

for (const step of ['gate', 'send']) {
  test(`ac167c: a commit made during ${step} is gated and read before anything lands`, () => {
    const t = planted(`ac167c-during-${step}`, { [`during-${step}`]: commitOf('late.md'), ...(step === 'send' ? { send: `1 HEAD moved while it was being read: gate it, then send again\n${WELL.send}` } : {}) })
    t.sh(['bash', '-c', commitOf('a.md')])
    const done = t.run('spec-land')
    assert.equal(done.status, 0, done.out)
    const heads = fs.readFileSync(path.join(t.d, 'heads'), 'utf8').trim().split('\n').map((l) => l.split(' '))
    const landed = heads.filter(([s]) => s === 'send').pop()[1]
    assert.ok(heads.some(([x, at]) => x === 'gate' && at === landed), `gated at the head that landed: ${JSON.stringify(heads)}`)
    assert.ok(heads.some(([, at]) => at !== landed), 'the commit was made meanwhile')
    assert.ok(fs.existsSync(path.join(t.specs, 'late.md')))
  })
}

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

test("ac205b: watch leaves a session open while send still writes the report, and until it has said its last", () => {
  const says = (state) => `echo '${JSON.stringify({ state: 'live', status: { state } })}' > "$D/session"`
  const t = planted('ac205b-watch')
  const reports = path.join(t.specs, '.git/pinax-loop/reports')
  fs.mkdirSync(reports, { recursive: true })
  fs.writeFileSync(path.join(reports, 'ST155--s.json'), '{}')
  // The session waits on send, which has kept the report and shares it still; then it wakes, speaks and ends its turn.
  const records = path.join(path.dirname(t.specs), 'main', '..', 'st155/tmp/loop/ST155')
  fs.mkdirSync(records, { recursive: true })
  fs.writeFileSync(path.join(records, 'reporting'), '')
  const at = (n, text) => fs.writeFileSync(path.join(t.d, `look-${n}`), text)
  t.sh(['bash', '-c', says('idle').replaceAll('$D', t.d)])
  at(3, `rm '${records}/reporting'`)
  at(4, says('working'))
  at(6, says('idle'))
  const done = t.run('watch', 'st155', 'ST155')
  assert.equal(done.status, 0, done.out)
  assert.ok(fs.readFileSync(path.join(t.d, 'slept'), 'utf8').trim().split('\n').length >= 7, 'watched to its last word')
  assert.match(fs.readFileSync(path.join(t.d, 'hc'), 'utf8'), /^kill st155/m)
  // What send left when it was killed holds no session for good.
  fs.writeFileSync(path.join(records, 'reporting'), '')
  fs.utimesSync(path.join(records, 'reporting'), 1, 1)
  assert.equal(t.run('watch', 'st155', 'ST155').status, 0)
})

test('ac167c: a base that moves between the gate and send is followed by the same run: rebased, gated again and sent', () => {
  const steps = {
    next: '0 spec-1: gate: no gate record\n0 spec-1: review: no review yet by spec\n0 spec-1: rebase: the base moved\n0 spec-1: gate: no gate record\n0 spec-1: review: no review yet by spec',
    send: `1 nothing is sent: the next step is rebase: the base moved\n${WELL.send}`,
  }
  const done = planted('ac167c-base-moves', steps).run('spec-land')
  assert.equal(done.status, 0, done.out)
  assert.deepEqual(went(done), ['gate', 'send', 'gate', 'send'])
})

test("ac167c: a finding's words that say merged are no merge", () => {
  for (const [exit, last] of [[1, 'to answer, one list:'], [0, 'not answered after 50 minutes: CI: send again']]) {
    const said = `${exit} the spec reviewer found 1:|  R1 (low) an odd word: it says|merged twice in the text|${last}`
    const done = planted(`ac167c-says-merged-${exit}`, { findings: 'R1', send: said }).run('spec-land')
    assert.equal(done.status, 1, done.out)
    assert.doesNotMatch(done.last, /^landed/)
    assert.ok(!went(done).includes('report'), String(went(done)))
  }
})
