// The harness's helpers for a story's CI run and its pull request, shared by the test files of ci's fix and of push
// and land, and the stand-in for gh the harness plants (not a test file itself); beside harness.mjs, which holds the
// brief's per-file bound.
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
# copies the artifacts of artifacts-<id>/ (a folder each) into <dir> (none: it fails, as gh does); run rerun and watch
# end at once.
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
      process.stdout.write(JSON.stringify(runs.slice(0, Number(after("--limit") || 20))))' "$runs" "$@" ;;
  "run view") if [[ -f $FAKE_DIR/jobs-$3.json ]]; then cat "$FAKE_DIR/jobs-$3.json"; else echo '{"jobs":[]}'; fi ;;
  "run download")
    id=$3 d=; while [[ $# -gt 0 ]]; do [[ $1 == --dir || $1 == -D ]] && d=$2; shift; done
    [[ -d $FAKE_DIR/artifacts-$id && -n $d ]] || { echo 'no valid artifacts found to download' >&2; exit 1; }
    mkdir -p "$d"; cp -R "$FAKE_DIR/artifacts-$id"/. "$d"/ ;;
  "run rerun") exit 0 ;;
  "run watch") exit 0 ;;
  # One pull request on the world's bare remote (number pr-number, else 5): merge refused while behind main (as main's
  # ruleset makes GitHub refuse it) or by pr-merge.exit; update-branch rebases it as GitHub does, unless pr-update.exit,
  # late when pr-update-late says so.
  "pr list") if [[ -f $F/pr-branch && ! -f $F/pr-merged ]]; then echo "[{\\"number\\":$n,\\"url\\":\\"$url\\"}]"; else echo '[]'; fi ;;
  "pr create")
    [[ $(code pr-create) == 0 ]] || { echo 'create failed' >&2; exit 1; }
    while [[ $# -gt 0 ]]; do [[ $1 == --head ]] && echo "$2" > "$F/pr-branch"; shift; done
    cat > "$F/pr-body"; echo "$url" ;;
  "pr edit") cat > "$F/pr-body" ;;
  "pr view")
    late; pr; m=null s=OPEN
    [[ -f $F/pr-merged ]] && m="{\\"oid\\":\\"$(cat "$F/pr-merged")\\"}" s=MERGED
    echo "{\\"number\\":$n,\\"url\\":\\"$url\\",\\"state\\":\\"$s\\",\\"headRefOid\\":\\"$head\\",\\"mergeCommit\\":$m,\\"mergeStateStatus\\":\\"$status\\"}" ;;
  "pr merge")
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
