// The harness's stand-ins for scripts/dev and for git (not a test file itself); beside harness.mjs, which plants them in
// each world: scripts/dev in the clone, the logging git first on PATH of a world that logs its git calls.
import fs from 'node:fs'
import path from 'node:path'

export const FAKE_DEV = `#!/usr/bin/env bash
# A stand-in for scripts/dev: each command answers what the files in $FAKE_DIR say, and is logged in $FAKE_DIR/calls.
set -u
code() { cat "$FAKE_DIR/$1.exit" 2>/dev/null || echo 0; }
echo "$*" >> "$FAKE_DIR/calls"
case $1 in
  epic)
    # Every epic's problems: epic-problems-<rev>.json at that revision (--at), else epic-problems-at.json;
    # epic-problems.json in the tree; none planted: none.
    if [[ \${2-} == problems ]]; then
      answer=$FAKE_DIR/epic-problems.json
      if [[ \${3-} == --at ]]; then answer=$FAKE_DIR/epic-problems-$4.json; [[ -f $answer ]] || answer=$FAKE_DIR/epic-problems-at.json; fi
      cat "$answer" 2>/dev/null || echo '{"problems":[]}'
      exit "$(code epic-problems)"
    fi
    # Every epic's stories by their sections, and the criteria above them, as the commit --at names holds them.
    if [[ \${2-} == stories ]]; then
      node -e '
        const git = (...a) => require("child_process").execFileSync("git", a, { encoding: "utf8" })
        const at = process.argv[1]
        const paths = git("ls-tree", "--name-only", at, "docs/design/epics/").split("\\n").filter((p) => /ep[0-9][^/]*[.]md$/.test(p))
        console.log(JSON.stringify({ epics: paths.map((path) => {
          const lines = git("show", at + ":" + path).trimEnd().split("\\n")
          const starts = lines.flatMap((l, i) => (/^### ST/.test(l) ? [i] : []))
          const sections = starts.map((s, n) => ({ s, text: lines.slice(s, starts[n + 1]).join("\\n"), end: lines.slice(0, starts[n + 1] ?? lines.length).findLastIndex((l) => l.trim()) + 1 }))
          const field = (x, name) => (new RegExp("^- [*][*]" + name + "[*][*]: (.*)$", "m").exec(x.text) || [])[1] || ""
          const done = new Set(sections.filter((x) => field(x, "Status") === "done").map((x) => lines[x.s].slice(4).split(":")[0]))
          const waits = (x) => [...(field(x, "Depends on").match(/ST[0-9]+/g) || []).filter((d) => !done.has(d)).map((d) => "waits on " + d), ...(/^(none)?$/.test(field(x, "Open decisions")) ? [] : ["waits on open decisions"])]
          const stories = sections.map((x) => ({ id: lines[x.s].slice(4).split(":")[0], status: field(x, "Status"), build: field(x, "Build") || null, waits: waits(x), section: { start: x.s + 1, end: x.end } }))
          const criteria = lines.flatMap((l) => (/^- [*][*](AC[^*]+)[*][*] .([a-z]+).: (.*)$/.test(l) ? [{ label: RegExp.$1, tag: RegExp.$2, text: RegExp.$3 }] : []))
          return { path, epic: path, stories, criteria }
        }) }))' "$4"
      exit 0
    fi
    # The reader: epic-at.json at a revision (--at) when planted, else epic.json; the story done, not ready, once the
    # tree's epic marks it so, the one line of Markdown it reads.
    answer=$FAKE_DIR/epic.json at=
    for a in "$@"; do if [[ $a == --at ]]; then at=1; fi; done
    if [[ -n $at && -f $FAKE_DIR/epic-at.json ]]; then answer=$FAKE_DIR/epic-at.json; fi
    if [[ -z $at ]] && grep -q '^- \\*\\*Status\\*\\*: done' docs/design/epics/ep01-a.md 2>/dev/null; then
      node -e 'const j = JSON.parse(require("fs").readFileSync(process.argv[1], "utf8")); if (j.story) { j.story.status = "done"; j.not_ready = [j.story.id + ": status is done, not open"] } console.log(JSON.stringify(j))' "$answer"
      exit 1
    fi
    cat "$answer"; exit "$(code epic)" ;;
  test)
    shift
    report= repeat=
    while [[ \${1-} == --junit || \${1-} == --repeat ]]; do
      if [[ $1 == --junit ]]; then report=$2; else repeat=$2; fi
      shift 2
    done
    # Asked to repeat them, the report repeat.xml and the status repeat.exit, once the test's file hold-repeat is gone.
    if [[ -n $repeat ]]; then
      echo "$*" >> "$FAKE_DIR/repeat-began"
      for ((i = 0; i < 400; i++)); do [[ -f $FAKE_DIR/hold-repeat ]] || break; sleep 0.05; done
      if [[ -n $report && -f $FAKE_DIR/repeat.xml ]]; then mkdir -p "$(dirname "$report")"; cp "$FAKE_DIR/repeat.xml" "$report"; fi
      cat "$FAKE_DIR/repeat.out" 2>/dev/null
      exit "$(code repeat)"
    fi
    # Held until the test's file hold-test is gone.
    for ((i = 0; i < 600; i++)); do [[ -f $FAKE_DIR/hold-test ]] || break; sleep 0.05; done
    if [[ -n $report && -f $FAKE_DIR/junit.xml ]]; then mkdir -p "$(dirname "$report")"; cp "$FAKE_DIR/junit.xml" "$report"; fi
    # The tree it ran in: the sources there, and each test file it was given, whole.
    { for f in crates/*/src/*.rs; do echo "source $f"; done; for f in "$@"; do echo "== $f"; cat "\${f%%::*}" 2>/dev/null; done; } > "$FAKE_DIR/tested"
    # What it printed: $FAKE_DIR/test.out, when planted.
    cat "$FAKE_DIR/test.out" 2>/dev/null
    exit "$(code test)" ;;
  # What of the flake's checks CI does not run: a line of $FAKE_DIR/mac-paths-at for each run, the tree it ran in.
  # Each run that began is a line of mac-paths-began, and is held until the test's file hold-mac-paths is gone, for the seconds it holds at most.
  mac-paths) echo "$PWD" >> "$FAKE_DIR/mac-paths-began"; most=$(cat "$FAKE_DIR/hold-mac-paths" 2>/dev/null); for ((i = 0; i < 20 * \${most:-0}; i++)); do [[ -f $FAKE_DIR/hold-mac-paths ]] || break; sleep 0.05; done; git rev-parse 'HEAD^{tree}' >> "$FAKE_DIR/mac-paths-at"; exit "$(code mac-paths)" ;;
  check)
    # Given --junit <dir> (in any position, as scripts/dev takes it), the check's JUnit reports and its phases' times:
    # the files in $FAKE_DIR/check-junit/, as its run wrote them.
    args=("$@")
    # An earlier run's reports go first, as scripts/dev removes them.
    for ((i = 0; i < \${#args[@]}; i++)); do
      if [[ \${args[i]} == --junit ]]; then rm -f "\${args[i + 1]}"/*.xml "\${args[i + 1]}"/{phases,tests}.tsv; fi
      if [[ \${args[i]} == --junit && " $* " != *" --no-tests "* ]]; then mkdir -p "\${args[i + 1]}"; cp "$FAKE_DIR"/check-junit/* "\${args[i + 1]}"/ 2>/dev/null; fi
    done
    # With leave-behind there, a program of its own outlives it for ten seconds, whatever it was handed still open.
    if [[ -f $FAKE_DIR/leave-behind ]]; then sleep 10 < /dev/null > /dev/null 2>&1 & fi
    # Held until the test's file hold-check is gone.
    for ((i = 0; i < 600; i++)); do [[ -f $FAKE_DIR/hold-check ]] || break; sleep 0.05; done
    # What it printed: $FAKE_DIR/check.out, when planted.
    cat "$FAKE_DIR/check.out" 2>/dev/null
    # The real command stops at the first failing phase, so the flake's checks run only after a passing run of the rest:
    # given --nix, they end it with $FAKE_DIR/nix.exit when planted, the status a failing nix flake check gives it.
    status=$(code check)
    for a in "$@"; do if [[ $a == --nix && $status == 0 && -f $FAKE_DIR/nix.exit ]]; then status=$(code nix); fi; done
    exit "$status" ;;
  cargo)
    # The formatter (fmt without --check) writes the tree: it appends a line to each file $FAKE_DIR/fmt-writes names, and
    # is noted a write among a logging world's git calls, as the step's own.
    if [[ " $* " == *" fmt "* && " $* " != *" --check "* ]]; then
      if [[ -f $FAKE_DIR/git-calls ]]; then printf '%s\\t-\\t%s\\n' "$PPID" "cargo fmt" >> "$FAKE_DIR/git-calls"; fi
      if [[ -f $FAKE_DIR/fmt-writes ]]; then while IFS= read -r f; do echo "// formatted" >> "$f"; done < "$FAKE_DIR/fmt-writes"; fi
    fi
    exit 0 ;;
  compile) exit 0 ;;
  draw)
    # The pictures of the app's screens, as the tree it runs in draws them: each holds its own name and its screen's
    # source, so a picture differs between two trees when its screen does. A tree whose web/broken says so fails, its
    # reason on stderr; each run is a line of $FAKE_DIR/draws: the tree it ran in, the commit there and
    # what is compiled there as it begins (of target, the web app's packages and the app built).
    echo "$PWD $(git rev-parse HEAD) $(for made in target web/node_modules web/dist; do [[ ! -e $made ]] || printf '%s,' "$made"; done)" >> "$FAKE_DIR/draws"
    # Given $FAKE_DIR/draw-after (a reviewer's kind), it waits up to 5 s for that one to have started, and notes
    # draw-first when it never did: the drawing held it back.
    if [[ -f $FAKE_DIR/draw-after ]]; then
      for ((i = 0; i < 250; i++)); do [[ -f $FAKE_DIR/began-$(cat "$FAKE_DIR/draw-after") ]] && break; sleep 0.02; done
      [[ -f $FAKE_DIR/began-$(cat "$FAKE_DIR/draw-after") ]] || touch "$FAKE_DIR/draw-first"
    fi
    if [[ -s web/broken ]]; then echo "draw: the screen harbour declares no state" >&2; exit 1; fi
    mkdir -p "$2"
    for p in day-busy-light-wide day-busy-dark-narrow page-project-light-wide; do
      { echo "PIXELS of $p"; cat "web/src/screens/\${p%%-*}.tsx" 2>/dev/null; } > "$2/$p.png"
      echo "$p.png"
    done
    exit 0 ;;
  *) exit 2 ;;
esac
`
// The real git, which a world that logs its git calls runs behind its stand-in.
export const REAL_GIT = (process.env.PATH || '').split(path.delimiter).map((d) => path.join(d, 'git')).find((f) => fs.existsSync(f))
// A stand-in for git that logs each call a line in $FAKE_DIR/git-calls (the caller's pid, a digest of what it was given
// on stdin when it reads one, its arguments), then runs the real git.
export const LOGGING_GIT = `#!/usr/bin/env bash
in=-
if [[ " $* " == *" patch-id "* || " $* " == *" --batch"* || " $* " == *" --stdin "* ]]; then
  tmp=$(mktemp -p "$FAKE_DIR")
  cat > "$tmp"
  in=$(sha1sum < "$tmp" | cut -c1-12)
  printf '%s\\t%s\\t%s\\n' "$PPID" "$in" "$*" >> "$FAKE_DIR/git-calls"
  exec ${REAL_GIT} "$@" < "$tmp"
fi
printf '%s\\t%s\\t%s\\n' "$PPID" "$in" "$*" >> "$FAKE_DIR/git-calls"
exec ${REAL_GIT} "$@"
`
