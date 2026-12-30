// The harness's stand-ins for what `drive/start` opens a build session through (not a test file itself): herdr's `hc` and
// `herdr-app`, the dev shell's `nix develop` and a Claude Code that records how it was started. `hc run` runs the command
// it is given as a login shell would: with a PATH of the owner's own tools alone (bash, nix, claude), none of the dev
// shell's. What the session then finds on its PATH, and what it was handed, are in $FAKE_DIR/session-*.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { CHECKOUT } from './harness.mjs'

const DRIVE = path.join(CHECKOUT, '.claude/skills/pinax/drive')
// The tools scripts/dev needs on its PATH before it runs a command itself: read from it, so the dev shell's tools are
// named once.
export const DEV_SHELL_TOOLS = /for tool in ([^;]+); do/.exec(fs.readFileSync(path.join(CHECKOUT, 'scripts/dev'), 'utf8'))[1].split(' ')

const HC = `#!/usr/bin/env bash
echo "$*" >> "$FAKE_DIR/hc-calls"
case $1 in
  run)
    shift
    while (($#)); do
      case $1 in
        --bg | --json | --no-parent) shift ;;
        --cwd) cwd=$2; shift 2 ;;
        --name | --label) shift 2 ;;
        *) break ;;
      esac
    done
    for ((i = 1; i < $#; i++)); do if [[ \${!i} == --session-id ]]; then j=$((i + 1)); echo "\${!j}" > "$FAKE_DIR/session-id"; fi; done
    (cd "$cwd" && PATH="$FAKE_DIR/login" && exec "$@") >> "$FAKE_DIR/session.log" 2>&1 || true ;;
  wait) if [[ -f "$FAKE_DIR/wait-fails" ]]; then exit 1; fi ;;
  get) echo '{"address":"t1"}' ;;
  send)
    projects=\${CLAUDE_CONFIG_DIR:-$HOME/.claude}/projects/p
    mkdir -p "$projects"
    jq -nc --arg said "$3" '{type: "user", message: {content: $said}}' > "$projects/$(cat "$FAKE_DIR/session-id").jsonl" ;;
esac
`
const HERDR = `#!/usr/bin/env bash
if [[ $1 == ls ]]; then echo '{"spaces":[{"name":"Pinax","id":"s1","tabs":[{"id":"tab1","terminals":[{"terminal":"t1"}]}]}]}'; fi
`
// The session's Claude Code: what it was started with, one argument a line, and which of the dev shell's tools its shell
// finds, then the loop's own command as the skills write it.
const CLAUDE = `#!/usr/bin/env bash
printf '%s\\n' "$@" > "$FAKE_DIR/session-argv"
env | grep -o '^SKIP_[A-Z]*_HOOK=.*' > "$FAKE_DIR/session-skips"
for tool in ${DEV_SHELL_TOOLS.join(' ')}; do
  if command -v "$tool" > /dev/null; then echo "$tool: found"; else echo "$tool: missing"; fi
done > "$FAKE_DIR/session-tools"
node .claude/skills/pinax/loop/loop.mjs next
scripts/dev epic next > /dev/null
echo "scripts/dev epic next: $?" >> "$FAKE_DIR/session-ran"
`
// \`nix develop … -c <command>\`: the command, with the dev shell's tools first on its PATH.
const NIX = `#!/usr/bin/env bash
[[ $1 == develop ]] || exit 2
while (($#)) && [[ $1 != -c && $1 != --command ]]; do shift; done
shift
PATH="$FAKE_DIR/devshell:$PATH" exec "$@"
`
const STAND_IN = (tool) => `#!/usr/bin/env bash\necho "${tool} $*" >> "$FAKE_DIR/session-ran"\n`

const executable = (file, text) => {
  fs.mkdirSync(path.dirname(file), { recursive: true })
  fs.writeFileSync(file, text, { mode: 0o755 })
}
const onPath = (name) => (process.env.PATH || '').split(path.delimiter).map((d) => path.join(d, name)).find((f) => fs.existsSync(f))

// `drive/start EP1 ST01` in world `w`, the owner's settings (`owner`, an object, or null for none) in their home: run from
// a `main` that is a clone of the world's remote beside the world's checkout, with the drive scripts as the checkout has them.
// Returns how the session was started and what it saw.
export const driven = (w, owner, { waitFails = false } = {}) => {
  const dir = path.dirname(w.work)
  const home = path.join(dir, 'home')
  const main = path.join(dir, 'main')
  w.sh(['git', 'clone', '-q', w.remote, main], dir)
  fs.cpSync(DRIVE, path.join(main, '.claude/skills/pinax/drive'), { recursive: true })
  // The watch a start goes on as is drive-worktree.test.mjs's to prove: here it only says that it began.
  fs.writeFileSync(path.join(main, '.claude/skills/pinax/drive/watch'), '#!/bin/sh\necho watched >> "$FAKE_DIR/hc-calls"\n', { mode: 0o755 })
  if (owner) {
    fs.mkdirSync(path.join(home, '.claude'), { recursive: true })
    fs.writeFileSync(path.join(home, '.claude/settings.json'), JSON.stringify(owner))
  }
  executable(path.join(w.fake, 'bin/hc'), HC)
  executable(path.join(w.fake, 'bin/herdr-app'), HERDR)
  executable(path.join(w.fake, 'login/claude'), CLAUDE)
  executable(path.join(w.fake, 'login/nix'), NIX)
  // The owner's login shell holds the system's own tools (the stand-in scripts/dev reads with cat and grep, and the
  // session is started through env), none of the dev shell's.
  for (const tool of ['bash', 'cat', 'env', 'grep']) fs.symlinkSync(onPath(tool), path.join(w.fake, 'login', tool))
  // The dev shell's stand-ins reach the session alone: drive/start's own node scripts run on the real node.
  for (const tool of DEV_SHELL_TOOLS) executable(path.join(w.fake, 'devshell', tool), STAND_IN(tool))
  // `waitFails`: the session never becomes ready, as a first dev shell that takes too long. Else a start that fails is an
  // assertion's failure, with what it said.
  if (waitFails) fs.writeFileSync(path.join(w.fake, 'wait-fails'), '')
  let failed
  try {
    w.sh(['env', `HOME=${home}`, 'bash', path.join(main, '.claude/skills/pinax/drive/start'), 'EP1', 'ST01'])
  } catch (e) {
    failed = e.message
  }
  if (!waitFails) assert.equal(failed, undefined, 'drive/start ended in a failure')
  const read = (name) => (fs.existsSync(path.join(w.fake, name)) ? fs.readFileSync(path.join(w.fake, name), 'utf8') : '')
  const argv = read('session-argv').split('\n')
  const given = argv[argv.indexOf('--settings') + 1]
  return {
    failed,
    sent: read('hc-calls').split('\n').some((l) => l.startsWith('send ')),
    argv,
    skips: read('session-skips').split('\n').filter(Boolean),
    settings: given === undefined || argv.indexOf('--settings') < 0 ? null : JSON.parse(given),
    tools: Object.fromEntries(read('session-tools').split('\n').filter(Boolean).map((l) => l.split(': '))),
    ran: read('session-ran').split('\n').filter(Boolean),
    log: read('session.log'),
  }
}
