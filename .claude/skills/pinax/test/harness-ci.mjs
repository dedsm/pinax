// The harness's helpers for a story's CI run and its pull request, shared by the test files of ci's fix and of push
// and land, and the stand-in for gh the harness plants (not a test file itself); beside harness.mjs, which holds the
// brief's per-file bound.
import assert from 'node:assert/strict'
import { spawn } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'

export const fast = { config: (c) => Object.assign(c.ci, { timeout: 2, poll: 1 }) }
export const runOf = (id, conclusion) => [{ databaseId: id, name: 'CI', status: 'completed', conclusion, url: `https://ci/${id}` }]
export const headOf = (w) => w.sh(['git', 'rev-parse', 'HEAD'])
export const ciOf = (w) => JSON.parse(fs.readFileSync(path.join(w.records, 'ci.json'), 'utf8'))
// A commit of the story's with the trailers given: a fix of its own landed code carries Fixes-story: beside Story:.
export const commitWith = (w, files, subject, trailers) => {
  for (const [rel, text] of Object.entries(files)) w.write(rel, text)
  w.sh(['git', 'add', ...Object.keys(files)])
  w.sh(['git', 'commit', '-q', '-m', subject, '-m', 'Why.', '-m', trailers])
  return headOf(w)
}
export const FIXED = { 'crates/pinax-new/src/lib.rs': 'pub fn new() -> u8 {\n    1\n}\n' }
export const remoteRev = (w, rev) => w.sh(['git', 'rev-parse', rev], w.remote)
export const FAKE_GH = `#!/usr/bin/env bash
# A stand-in for gh, each call logged in $FAKE_DIR/gh-calls: run list answers runs-<commit>.json for the commit it names
# when there is one, else runs.json; run view <id> answers jobs-<id>.json (else no jobs); run download <id> --dir <dir>
# copies the artifacts of artifacts-<id>/ (a folder each) into <dir> (none: it fails, as gh does), or with --name the
# files of that one alone; run rerun and watch end at once. After each run list, the first file of runs-next/ (when
# there is one) takes the place of runs.json: what GitHub answers the next time it is asked.
echo "$*" >> "$FAKE_DIR/gh-calls"
F=$FAKE_DIR; code() { cat "$F/$1.exit" 2>/dev/null || echo 0; }
n=$(cat "$F/pr-number" 2>/dev/null || echo 5); url=https://github.test/o/r/pull/$n
# GitHub's rebase answered late (pr-update-late, a count): update-branch makes it aside, and the branch shows it once
# pr view has been asked that many times since; a count of 1 shows it at the next view.
late() {
  [[ -f $F/pr-late-head ]] || return 0
  k=$(cat "$F/pr-update-late")
  if (( k <= 1 )); then
    git -C "$(cat "$F/remote")" update-ref "refs/heads/$(cat "$F/pr-branch")" "$(cat "$F/pr-late-head")"; rm -f "$F/pr-late-head" "$F/pr-update-late"
  else echo $((k - 1)) > "$F/pr-update-late"; fi
}
pr() {
  r=$(cat "$F/remote") b=$(cat "$F/pr-branch"); head=$(git -C "$r" rev-parse "refs/heads/$b") main=$(git -C "$r" rev-parse main)
  status=CLEAN; git -C "$r" merge-base --is-ancestor "$main" "$head" || status=BEHIND
}
case "$1 $2" in
  "run list")
    runs=$FAKE_DIR/runs.json
    for a in "$@"; do if [[ -f $FAKE_DIR/runs-$a.json ]]; then runs=$FAKE_DIR/runs-$a.json; fi; done
    # As gh narrows them: to CI's workflow when --workflow names its file (every run here but the Mac package's), then
    # to the first --limit.
    node -e 'const [file, ...args] = process.argv.slice(1)
      const after = (flag) => args.includes(flag) ? args[args.indexOf(flag) + 1] : undefined
      let runs = JSON.parse(require("node:fs").readFileSync(file, "utf8"))
      if (after("--workflow") === "ci.yml") runs = runs.filter((r) => r.name !== "mac package")
      process.stdout.write(JSON.stringify(runs.slice(0, Number(after("--limit") || 20))))' "$runs" "$@"
    for next in "$F"/runs-next/*; do if [[ -f $next ]]; then mv "$next" "$F/runs.json"; fi; break; done ;;
  "run view") if [[ -f $FAKE_DIR/jobs-$3.json ]]; then cat "$FAKE_DIR/jobs-$3.json"; else echo '{"jobs":[]}'; fi ;;
  "run download")
    id=$3 d= one=; while [[ $# -gt 0 ]]; do case $1 in --dir | -D) d=$2 ;; --name | -n) one=/$2 ;; esac; shift; done
    [[ -d $FAKE_DIR/artifacts-$id$one && -n $d ]] || { echo 'no valid artifacts found to download' >&2; exit 1; }
    mkdir -p "$d"; cp -R "$FAKE_DIR/artifacts-$id$one"/. "$d"/ ;;
  "run rerun") exit 0 ;;
  "run watch") exit 0 ;;
  # One pull request on the world's bare remote (number pr-number, else 5): merge refused while behind main (as main's
  # ruleset makes GitHub refuse it) or by pr-merge.exit; update-branch rebases it as GitHub does, unless pr-update.exit,
  # late when pr-update-late says so.
  "pr list") if [[ -f $F/pr-branch && ! -f $F/pr-merged ]]; then [[ -f $F/pr-draft ]] && draft=true || draft=false; echo "[{\\"number\\":$n,\\"url\\":\\"$url\\",\\"isDraft\\":$draft}]"; else echo '[]'; fi ;;
  "pr create")
    [[ $(code pr-create) == 0 ]] || { echo 'create failed' >&2; exit 1; }
    while [[ $# -gt 0 ]]; do [[ $1 == --head ]] && echo "$2" > "$F/pr-branch"; [[ $1 == --draft ]] && touch "$F/pr-draft"; shift; done
    cat > "$F/pr-body"; echo "$url" ;;
  "pr edit") cat > "$F/pr-body" ;;
  "pr ready") if [[ " $* " == *" --undo "* ]]; then touch "$F/pr-draft"; else rm -f "$F/pr-draft"; fi ;;
  "pr view")
    late; pr; m=null s=OPEN
    [[ -f $F/pr-merged ]] && m="{\\"oid\\":\\"$(cat "$F/pr-merged")\\"}" s=MERGED
    [[ -f $F/pr-draft ]] && draft=true || draft=false
    echo "{\\"number\\":$n,\\"url\\":\\"$url\\",\\"isDraft\\":$draft,\\"state\\":\\"$s\\",\\"headRefOid\\":\\"$head\\",\\"mergeCommit\\":$m,\\"mergeStateStatus\\":\\"$status\\"}" ;;
  "pr merge")
    [[ ! -f $F/pr-draft ]] || { echo 'X Pull request is still a draft' >&2; exit 1; }
    pr; [[ $(code pr-merge) == 0 && $status == CLEAN ]] || { echo 'X Pull request is not mergeable: the head branch is not up to date' >&2; exit 1; }
    while [[ $# -gt 0 ]]; do case $1 in --subject) sub=$2 ;; --body) body=$2 ;; esac; shift; done
    m=$(git -C "$r" commit-tree "$head^{tree}" -p "$main" -p "$head" -m "$sub" -m "$body")
    git -C "$r" update-ref refs/heads/main "$m"; echo "$m" > "$F/pr-merged" ;;
  "pr update-branch")
    pr; [[ $(code pr-update) == 0 ]] || { echo 'X Cannot update PR branch due to conflicts' >&2; exit 1; }
    rm -rf "$F/up"; git clone -q "$r" "$F/up"; git -C "$F/up" checkout -q "$b"
    # GitHub commits its rebase as itself: never the commit a rebase here makes.
    GIT_COMMITTER_NAME=GitHub GIT_COMMITTER_EMAIL=noreply@github.invalid git -C "$F/up" rebase -q origin/main || exit 1
    # pr-update-head: another hand's commit lands on the branch instead, GitHub's rebase never shown.
    if [[ -f $F/pr-update-head ]]; then git -C "$r" update-ref "refs/heads/$b" "$(cat "$F/pr-update-head")"; exit 0; fi
    if [[ -f $F/pr-update-late ]]; then git -C "$F/up" push -q origin "HEAD:refs/late/$b"; git -C "$F/up" rev-parse HEAD > "$F/pr-late-head"
    else git -C "$F/up" push -q -f origin "$b"; fi ;;
  *) exit 2 ;;
esac
`
// The landing tests' helpers: what push recorded, the report, the gate's record of HEAD (by its tree), another lane's
// change, a rebase here onto the moved main, and a commit pushed to the story's branch by other hands from a clone of
// its own (`change` edits it; amending the branch's head when asked): its sha.
export const pushedOf = (w) => JSON.parse(fs.readFileSync(path.join(w.records, 'push.json'), 'utf8'))
export const reportOf = (w) => JSON.parse(fs.readFileSync(path.join(w.records, 'report.json'), 'utf8'))
export const gateAt = (w) => JSON.parse(fs.readFileSync(path.join(w.records, `gate-${w.sh(['git', 'rev-parse', 'HEAD^{tree}'])}.json`), 'utf8'))
export const LANE = { 'crates/pinax-kernel/src/lane.rs': 'pub fn lane() {}\n' }
export const rebaseHere = (w) => {
  w.sh(['git', 'fetch', '-q', 'origin'])
  w.sh(['git', 'rebase', '-q', 'origin/main'])
}
export const byOtherHands = (w, name, change, { amend = false } = {}) => {
  const other = path.join(path.dirname(w.work), name)
  w.sh(['git', 'clone', '-q', '-b', 'story/ST01', w.remote, other], path.dirname(w.work))
  change(other)
  w.sh(['git', 'commit', '-q', '-a', ...(amend ? ['--amend', '--no-edit'] : ['-m', 'fix(new): pushed by hand'])], other)
  w.sh(['git', 'push', '-q', '-f', 'origin', 'story/ST01'], other)
  return remoteRev(w, 'refs/heads/story/ST01')
}
export const otherCode = (value) => (other) => fs.writeFileSync(path.join(other, 'crates/pinax-new/src/lib.rs'), `pub fn new() -> u8 {\n    ${value}\n}\n`)

// A CI run and its jobs as GitHub gives them, and a job's artifact: the JUnit reports of the tests it ran, by suite.
export const CHECK = 'check (linux, 1/4)'
export const jobOf = (name, conclusion = 'success', { seconds = 60, status = conclusion ? 'completed' : 'in_progress' } = {}) => ({
  name,
  status,
  conclusion,
  startedAt: '2026-12-26T10:00:00Z',
  completedAt: status === 'completed' ? new Date(Date.parse('2026-12-26T10:00:00Z') + seconds * 1000).toISOString() : null,
  steps: [{ name: 'the check', number: 1, status, conclusion }],
})
export const running = (id) => [{ databaseId: id, name: 'CI', status: 'in_progress', conclusion: '', url: `https://ci/${id}` }]
export const artifact = (w, run, job, files) => {
  const dir = path.join(w.fake, `artifacts-${run}`, `junit-${job.replace(/[^A-Za-z0-9]+/g, '-').replace(/-$/, '')}`)
  fs.mkdirSync(dir, { recursive: true })
  for (const [name, text] of Object.entries(files)) fs.writeFileSync(path.join(dir, name), text)
}
// What GitHub answers the next times its runs are asked for, one after another.
export const thenRuns = (w, ...answers) => {
  fs.mkdirSync(path.join(w.fake, 'runs-next'), { recursive: true })
  answers.forEach((runs, i) => fs.writeFileSync(path.join(w.fake, 'runs-next', `${i}.json`), JSON.stringify(runs)))
}
export const ghCalls = (w) => {
  const file = path.join(w.fake, 'gh-calls')
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter(Boolean) : []
}
// The reviewers the loop started, one for each start, however its run ended.
export const started = (w) => {
  const file = path.join(w.fake, 'began')
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').split('\n').filter(Boolean) : []
}
// A step of the loop begun and not waited for: what it has said so far, `until` something holds (15 s at most, looked at
// every 20 ms, saying what it waited for and what the step said), and its end.
export const begun = (w, ...args) => {
  const child = spawn(process.execPath, [path.join(w.work, '.claude/skills/pinax/loop/loop.mjs'), ...args], { cwd: w.work, env: w.env })
  let said = ''
  for (const stream of [child.stdout, child.stderr]) stream.on('data', (data) => (said += data))
  let over = false
  const ended = new Promise((resolve) => child.on('close', (status) => resolve({ status, out: said }, (over = true))))
  const until = async (holds, what) => {
    for (const end = Date.now() + 15000; !holds(); ) {
      if (over || Date.now() > end) throw new assert.AssertionError({ message: `never: ${what}: ${said}` })
      await new Promise((resolve) => setTimeout(resolve, 20))
    }
  }
  return { said: () => said, until, ended }
}
