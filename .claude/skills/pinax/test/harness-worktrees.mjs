// The harness of the drive scripts that make a build's worktree, keep `main` compiled and remove the worktree (not a test
// file itself): a bare clone with its worktrees side by side under work/, as a build machine holds them (`main`, `specs`),
// an origin beside it, and stand-ins for herdr, GitHub, the loop's script and scripts/dev, whose `compile` leaves what it
// compiled. What each stand-in was asked is in $D.
import assert from 'node:assert/strict'
import { spawn, spawnSync } from 'node:child_process'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { after } from 'node:test'
import { BASE, CHECKOUT, LOOP } from './harness.mjs'

const DRIVE = '.claude/skills/pinax/drive'
// Each step of a landing answered as in one that goes well, `next` naming a gated change to send; `start` the command line a session is started by, or what $D/refused holds; `health` what
// $D/health does with --json, a line of text without, or a failure with $D/health-fails there
// (`report` too, with $D/report-fails; one of a story is written in its records, landed where
// $D/merged says it is). What it was asked is in $D/loop.
const FAKE_LOOP = `import fs from 'node:fs'
fs.appendFileSync(process.env.D + '/loop', process.argv.slice(2).join(' ') + '\\n')
if (process.argv[2] === 'report' && fs.existsSync(process.env.D + '/report-fails')) process.exit(2)
if (process.argv[2] === 'report' && process.argv.includes('--story')) fs.writeFileSync('tmp/loop/' + process.argv[process.argv.indexOf('--story') + 1] + '/report.json', JSON.stringify({ status: fs.existsSync(process.env.D + '/merged') ? 'landed' : 'stopped' }))
if (process.argv[2] === 'next' && process.argv.includes('--json')) {
  console.log(JSON.stringify({ story: 'spec-1', step: 'review', why: 'no review yet by spec', run: 'node loop.mjs send' }))
  process.exit(0)
}
if (process.argv[2] === 'health' && fs.existsSync(process.env.D + '/health-fails')) process.exit(3)
if (process.argv[2] === 'health' && fs.existsSync(process.env.D + '/health')) {
  console.log(process.argv.includes('--json') ? fs.readFileSync(process.env.D + '/health', 'utf8') : 'loop health')
  process.exit(0)
}
const said = {
  start: "SKIP_PINAX_HOOK=1 claude --model claude-opus-5-6 --effort medium '/pinax:feat EP1 ST01'",
  next: 'spec-1: review: no review yet by spec',
  send: 'merged pull request #9 as 0123456789ab',
}
const refused = process.env.D + '/refused'
if (process.argv[2] === 'start' && fs.existsSync(refused)) {
  console.log(fs.readFileSync(refused, 'utf8'))
  process.exitCode = 1
} else console.log(said[process.argv[2]] || process.argv[2] + ': done')
`
// What it compiles is named after the checkout and the commit; it waits while $D/hold-<checkout> is there. With a crate
// in the tree, cargo builds it, as the real one does. Its epic reader answers what $D/stories (every epic's stories,
// those of one checkout in $D/stories-<checkout>) and $D/story (the one asked for) hold: with neither, no story, and one a person said to build.
const FAKE_DEV = `#!/usr/bin/env bash
set -euo pipefail
at=$(basename "$PWD")
echo "$at $*" >> "$D/dev"
if [[ $1 == epic ]]; then
  if [[ $2 == stories ]]; then cat "$D/stories-$at" 2>/dev/null || cat "$D/stories" 2>/dev/null || echo '{"epics":[]}'; else cat "$D/story" 2>/dev/null || echo '{"story":{"id":"ST01","status":"open","build":"2026-12-30"}}'; fi
  exit 0
fi
[[ $1 == compile ]] || exit 0
echo "begin $at" >> "$D/compiles"
while [[ -e $D/hold-$at ]]; do sleep 0.05; done
if [[ -e $D/compile-fails ]]; then echo "error: it does not compile" >&2; exit 1; fi
mkdir -p target/debug web/node_modules/primer web/dist
echo "$at $(git rev-parse HEAD)" > target/debug/app
echo primer > web/node_modules/primer/index.js
echo app > web/dist/index.html
if [[ -f Cargo.toml ]]; then cargo build --offline --workspace -q; fi
echo "end $at" >> "$D/compiles"
`
// A session it does not know is exit 3, as hc's; with $D/hc-fails there it answers nothing, as with its server gone; what it was asked is noted all the same. A
// session of its own name is $D/session-<name>, any other $D/session; what a session does once it is sent a text is
// $D/on-send, run in the folder it was started in. A session takes up what it is sent, as its transcript tells, after
// as many seconds as $D/late holds, but for $D/deaf: its transcript tells then that the message waits. With $D/leave-watch there, the watch a start goes on as is ended at its first wait.
const HC = `#!/usr/bin/env bash
echo "$*" >> "$D/hc"
if [[ -e $D/hc-fails ]]; then echo 'no answer' >&2; exit 1; fi
case $1 in
  run)
    echo '{"state":"live","status":{"state":"working"},"address":"t1"}' > "$D/session"
    while (($#)); do case $1 in --cwd) cwd=$2 ;; --session-id) id=$2 ;; esac; shift; done
    echo "$HOME/.claude/projects/$(sed 's/[^A-Za-z0-9]/-/g' <<<"$cwd")/$id.jsonl" > "$D/transcript" ;;
  wait)
    if [[ " $* " == *" --timeout 600 "* && -e $D/leave-watch ]]; then mv "$D/leave-watch" "$D/left-watch"; kill -TERM "$PPID"; fi ;;
  get) cat "$D/session-$2" 2>/dev/null || cat "$D/session" 2>/dev/null || exit 3 ;;
  send)
    if [[ -e $D/transcript ]]; then
      transcript=$(cat "$D/transcript")
      mkdir -p "$(dirname "$transcript")"
      jq -nc --arg said "$3" '{type: "queue-operation", operation: "enqueue", content: $said}' >> "$transcript"
      if [[ ! -e $D/deaf ]]; then
        (sleep "$(cat "$D/late" 2>/dev/null || echo 0)"; jq -nc --arg said "<hc from=\\"t0\\">$3</hc>" '{type: "user", message: {role: "user", content: $said}}' >> "$transcript") > /dev/null 2>&1 &
      fi
    fi
    if [[ -e $D/on-send ]]; then bash "$D/on-send"; fi ;;
  read) echo "its last screen" ;;
  kill | rm) rm -f "$D/session" "$D/session-$2" ;;
esac
`
// The real cp, but for sharing the blocks of a copy, which the file system of a test may not do: as one that can, or with
// $D/no-reflink there as one that cannot, or cannot for a copy that holds the folder it names, which it leaves in part and fails. A copy that shares them is noted in $D/copies, and waits while $D/hold-cp is there.
export const CP = `#!/usr/bin/env bash
args=() shares=
for a in "$@"; do if [[ $a == --reflink || $a == --reflink=always ]]; then shares=1; else args+=("$a"); fi; done
if [[ -n $shares ]]; then
  if [[ -e $D/no-reflink && $* == *"$(cat "$D/no-reflink")"* ]]; then
    if [[ -s $D/no-reflink ]]; then echo part >> "$D/copies"; PATH=\${PATH#*:} cp "\${args[@]}"; fi
    echo "cp: failed to clone: Operation not supported" >&2
    exit 1
  fi
  echo begin >> "$D/copies"
  while [[ -e $D/hold-cp ]]; do sleep 0.05; done
fi
PATH=\${PATH#*:} exec cp "\${args[@]}"
`
// The real du, or $D/size GB when it is there, in the unit asked: bytes for -b, else KiB.
const DU = `#!/usr/bin/env bash
if [[ -f $D/size ]]; then
  unit=1; [[ " $* " != *" -"*b* ]] || unit=1024
  echo "$(($(cat "$D/size") * 1024 * 1024 * unit))	target"
else PATH=\${PATH#*:} exec du "$@"; fi
`
// GitHub's answers: the open pull requests of $D/prs and the runs of $D/runs, newest first, those of the workflow asked for,
// by its name or its file's, alone, of the status asked for alone and as many as asked, none when they are not there; a caller that
// has gh filter them (--jq) is given none. A run's jobs are $D/jobs-<its id>, none when it is not there.
const GH = `#!/usr/bin/env bash
if [[ " $* " == *" --jq "* ]]; then exit 0; fi
case "$1 $2" in
  "pr list") cat "$D/prs" 2>/dev/null || echo '[]' ;;
  "run view") cat "$D/jobs-$3" 2>/dev/null || echo '{"jobs":[]}' ;;
  "run list")
    echo "$*" >> "$D/gh"
    workflow= status= limit=20
    while (($#)); do case $1 in --workflow | -w) workflow=\${2%.yml}; shift 2 ;; --limit | -L) limit=$2; shift 2 ;; --status | -s) status=$2; shift 2 ;; *) shift ;; esac; done
    { cat "$D/runs" 2>/dev/null || echo '[]'; } | jq --arg w "$workflow" --arg s "$status" --argjson n "$limit" 'def plain: gsub("-"; " "); [.[] | select($w == "" or (.workflowName | plain) == ($w | plain)) | select($s == "" or .status == $s)][:$n]' ;;
esac
`
// What a test that failed left waiting ends with its file.
const held = []
after(() => {
  for (const d of held) for (const n of fs.readdirSync(d).filter((n) => n.startsWith('hold-'))) fs.rmSync(path.join(d, n))
})

export const lines = (file) => (fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter(Boolean) : [])
// Waits for what a process beside this one does, and fails when it does not within 30 s.
export const until = async (what, holds) => {
  for (let i = 0; i < 600; i++) {
    if (holds()) return
    await new Promise((r) => setTimeout(r, 50))
  }
  assert.fail(`${what}: not within 30 s`)
}

// drive/watch's wait between two looks and drive/start's for its session, short here; every other is as long as it says.
const REAL_SLEEP = process.env.PATH.split(path.delimiter).map((d) => path.join(d, 'sleep')).find((f) => fs.existsSync(f))
const SLEEP = `#!/bin/sh\ncase $1 in 30) set -- 0.1 ;; 1) set -- 0.01 ;; esac\nexec '${REAL_SLEEP}' "$@"\n`
// A bare clone with main and specs beside it, and what a test does there.
export const machine = (name, files = {}) => {
  const dir = path.join(BASE, name)
  const d = path.join(dir, 'd')
  const at = (checkout, ...rel) => path.join(dir, 'work', checkout, ...rel)
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(path.join(d, 'bin'), { recursive: true })
  held.push(d)
  const env = { ...process.env }
  for (const k of Object.keys(env)) if (/^(NODE_TEST|CHECK_|LOOP_|PINAX_|GIT_|CLAUDE_|SKIP_)/.test(k)) delete env[k]
  Object.assign(env, { D: d, HOME: path.join(dir, 'home'), XDG_STATE_HOME: path.join(dir, 'home/.local/state'), PINAX_HERDR_SPACE: 's1', GIT_CONFIG_GLOBAL: '/dev/null', GIT_CONFIG_NOSYSTEM: '1' })
  for (const who of ['AUTHOR', 'COMMITTER']) Object.assign(env, { [`GIT_${who}_NAME`]: 'T', [`GIT_${who}_EMAIL`]: 't@example.invalid' })
  // Where a machine has rustup, its cargo finds the toolchain in the person's home.
  env.RUSTUP_HOME ??= path.join(os.homedir(), '.rustup')
  env.PATH = `${path.join(d, 'bin')}:${process.env.PATH}`
  const sh = (argv, cwd = dir) => {
    const done = spawnSync(argv[0], argv.slice(1), { cwd, env, encoding: 'utf8' })
    if (done.status !== 0) throw new Error(`setting up the test: ${argv.join(' ')} failed: ${done.stderr}`)
    return done.stdout.trim()
  }
  const put = (file, text, mode) => {
    fs.mkdirSync(path.dirname(file), { recursive: true })
    fs.writeFileSync(file, text, { mode })
  }
  for (const [tool, text] of Object.entries({ hc: HC, sleep: SLEEP, cp: CP, du: DU, gh: GH, 'herdr-app': "#!/bin/sh\necho '{\"spaces\":[]}'\n" })) put(path.join(d, 'bin', tool), text, 0o755)

  const [origin, seed, repo] = ['origin.git', 'seed', 'repo.git'].map((n) => path.join(dir, n))
  sh(['git', 'init', '-q', '--bare', '-b', 'main', origin])
  sh(['git', 'clone', '-q', origin, seed])
  // What lands on origin's main, from elsewhere.
  const land = (changed, subject = 'feat: a change') => {
    sh(['git', 'pull', '-q', '--ff-only', 'origin', 'main'], seed)
    commitIn(seed, changed, subject)
    sh(['git', 'push', '-q', 'origin', 'HEAD:main'], seed)
    return sh(['git', 'rev-parse', 'HEAD'], seed)
  }
  const commitIn = (tree, changed, subject) => {
    for (const [rel, text] of Object.entries(changed)) put(path.join(tree, rel), text)
    sh(['git', 'add', ...Object.keys(changed)], tree)
    sh(['git', 'commit', '-q', '-m', subject], tree)
    return sh(['git', 'rev-parse', 'HEAD'], tree)
  }
  fs.cpSync(path.join(CHECKOUT, DRIVE), path.join(seed, DRIVE), { recursive: true })
  put(path.join(seed, 'scripts/dev'), FAKE_DEV, 0o755)
  fs.cpSync(LOOP, path.join(seed, '.claude/skills/pinax/loop'), { recursive: true })
  put(path.join(seed, '.claude/skills/pinax/loop/loop.mjs'), FAKE_LOOP)
  put(path.join(seed, '.gitignore'), '/target\n/tmp/\n.claude/settings.local.json\n/web/dist/\n/web/node_modules/\n')
  put(path.join(seed, 'src/a.txt'), 'a\n')
  put(path.join(seed, 'web/index.html'), 'the page\n')
  for (const [rel, text] of Object.entries(files)) put(path.join(seed, rel), text)
  sh(['git', 'add', '.'], seed)
  sh(['git', 'commit', '-q', '-m', 'chore: the start'], seed)
  sh(['git', 'push', '-q', 'origin', 'HEAD:main'], seed)

  sh(['git', 'clone', '-q', '--bare', origin, repo])
  sh(['git', 'config', 'remote.origin.fetch', '+refs/heads/*:refs/remotes/origin/*'], repo)
  sh(['git', 'fetch', '-q', 'origin'], repo)
  sh(['git', 'worktree', 'add', '-q', at('main'), 'main'], repo)
  sh(['git', 'worktree', 'add', '-q', '-b', 'specs', at('specs'), 'origin/main'], repo)
  put(at('main', '.claude/settings.local.json'), '{"env":{"A":"1"}}\n')
  // Sources older than what is compiled of them, as a checkout of some days holds them.
  for (const rel of sh(['git', 'ls-files'], at('main')).split('\n')) fs.utimesSync(at('main', rel), 1.7e9, 1.7e9)

  // Each script by its own first line, as the driver runs it.
  const argvOf = (script, args) => [at('main', DRIVE, script), args, { cwd: at('main'), env }]
  // A start goes on as the watch of its build: here that watch is left once it began, and the start's own part is what is
  // told of, but with $D/follow-watch there.
  const about = (script) => {
    for (const f of ['leave-watch', 'left-watch']) fs.rmSync(path.join(d, f), { force: true })
    if (script === 'start' && !fs.existsSync(path.join(d, 'follow-watch'))) answer('leave-watch')
  }
  const statusOf = (status) => (status === null && fs.existsSync(path.join(d, 'left-watch')) ? 0 : status)
  const run = (script, ...args) => {
    const [file, argv, opts] = argvOf(script, args)
    about(script)
    const done = spawnSync(file, argv, { ...opts, encoding: 'utf8', timeout: 60000 })
    return { status: statusOf(done.status), out: `${done.stdout}${done.stderr}`, last: (done.stdout || '').trim().split('\n').pop() }
  }
  // The script beside this test: what it said and its status, once it ended; its process, which a test looks at meanwhile.
  const beside = (script, ...args) => {
    const [file, argv, opts] = argvOf(script, args)
    if (script === 'start') about(script)
    const child = spawn(file, argv, opts)
    let out = ''
    for (const s of [child.stdout, child.stderr]) s.on('data', (b) => (out += b))
    const over = new Promise((done) => child.on('close', (status) => done({ status: statusOf(status), out })))
    return Object.assign(over, { child, said: () => out })
  }
  const answer = (name, text = '') => put(path.join(d, name), text)
  const unanswer = (name) => fs.rmSync(path.join(d, name))
  const trees = () => sh(['git', 'worktree', 'list', '--porcelain'], repo).split('\n').filter((l) => l.startsWith('worktree ')).map((l) => path.basename(l))
  // A story's report, in its worktree and in the clone as the loop's report step leaves it, and on origin once `shared`.
  const report = ({ story = 'ST01', status = 'landed', shared = true, id = 's1', at: when = '2026-12-26T10:00:00.000Z' } = {}) => {
    const text = JSON.stringify({ story, status, at: when, session: id })
    put(at(story.toLowerCase(), 'tmp/loop', story, 'report.json'), text)
    put(path.join(repo, 'pinax-loop/reports', `${story}--${id}.json`), text)
    if (!shared) return
    const branch = path.join(dir, `records-${id}`)
    sh(['git', 'init', '-q', branch])
    commitIn(branch, { [`reports/${story}--run-${id}.json`]: text }, 'records: one')
    sh(['git', 'push', '-q', '--force', origin, 'HEAD:refs/heads/loop-records'], branch)
  }
  // The story built in its worktree and landed as GitHub lands it: its commit rebased by GitHub, and merged.
  const landStory = (changed = { 'src/b.txt': 'b\n' }) => {
    const mine = commitIn(at('st01'), changed, 'feat: the story')
    land({ 'src/other.txt': 'other\n' }, 'feat: another story')
    sh(['git', 'fetch', '-q', at('st01'), mine], seed)
    sh(['git', 'cherry-pick', mine], seed)
    sh(['git', 'push', '-q', 'origin', 'HEAD:main'], seed)
    return mine
  }
  const asked = (name) => lines(path.join(d, name))
  return { dir, d, env, repo, at, sh, put, land, commitIn, run, beside, answer, unanswer, trees, report, landStory, asked }
}
// `main` compiled where it stands, as a landing leaves it.
export const compiled = (m) => {
  const done = m.run('compile-main')
  assert.equal(done.status, 0, done.out)
  return done
}
export const started = (m) => {
  const done = m.run('start', 'EP1', 'ST01')
  assert.equal(done.status, 0, done.out)
  assert.ok(fs.existsSync(path.join(m.d, 'left-watch')), `the start goes on as the watch: ${done.out}`)
  return done
}
