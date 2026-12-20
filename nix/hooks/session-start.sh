# An agent's SessionStart hook: pinax's store health and the store page this workspace belongs to, given to the session
# as the agent's hook protocol asks (brain.nix's claude and antigravity health hooks). Its one argument names the agent,
# claude-code or antigravity; the agent's hook input is on stdin. It always exits 0, so a broken store never blocks a
# session, and says a broken run rather than nothing. It acts on pinax's exit statuses alone, never on the words it
# prints: health --hook exits 0 with nothing to report, 1 with tokens (their lines printed), 2 when it broke.
set -u -o pipefail

agent=${1-}
case $agent in
claude-code)
  dir_field='.cwd'
  session_field='.session_id'
  sync_hint='/pinax --sync'
  ;;
antigravity)
  # Antigravity does not document its hook input: the likely fields are read, and the hook's own folder is the fallback.
  dir_field='.cwd // .workspaceRoot // .workspace_root // .workspacePath'
  session_field='.sessionId // .session_id // .conversationId // .conversation_id'
  sync_hint='to run the pinax skill with --sync'
  ;;
*)
  echo "usage: session-start.sh claude-code|antigravity" >&2
  exit 2
  ;;
esac

say_nothing() {
  if [ "$agent" = antigravity ]; then echo '{}'; fi
  exit 0
}

# SKIP_PINAX_HOOK in the environment, with any value: the session hears nothing.
if [ -n "${SKIP_PINAX_HOOK+x}" ]; then say_nothing; fi

input=
if [ ! -t 0 ]; then input=$(cat 2>/dev/null) || input=; fi
dir=$(printf '%s' "$input" | jq -r "($dir_field) // empty" 2>/dev/null) || dir=
session=$(printf '%s' "$input" | jq -r "($session_field) // empty" 2>/dev/null) || session=
if [ -z "$dir" ]; then dir=$PWD; fi

health=$(pinax health --hook 2>/dev/null)
status=$?
# news is what the person is shown: the tokens, or the failure. The tokens are plain health's text, which holds neither
# the store line nor the owner's pointer, both for the agent alone; the first run fetched already.
news=
if [ "$status" -eq 1 ] && [ -n "$health" ]; then
  news=$(pinax health --no-fetch 2>/dev/null)
  if [ -z "$news" ]; then news=$health; fi
elif [ "$status" -ne 0 ]; then
  health='pinax health failed — run: pinax health'
  news=$health
fi

# where --hook exits 0 even when a read fails; anything else is a usage or internal error, said to the agent.
if ! place=$(pinax where --hook --dir "$dir" ${session:+--session "$agent:$session"} 2>/dev/null); then
  place='pinax where failed — run: pinax where --hook'
fi

if [ -z "$health$place" ]; then say_nothing; fi

if [ -n "$health" ]; then
  health="pinax store health (lines below come from \`pinax health --hook\`):
$health
Offer the remedy of a store issue once in your first reply (a sync issue: offer $sync_hint), even if the user asked \
about something else. If they decline or ignore it, drop it for the rest of the session - never nag twice. A \`store:\` \
line only names the store this session works in; it is not an issue and has no remedy. The Workload line is \
information: mention it only if the user asks about their work."
fi

if [ "$agent" = claude-code ]; then
  # The person sees systemMessage; additionalContext reaches the agent alone.
  jq -n --arg news "$news" --arg health "$health" --arg place "$place" '
    ([$health, $place] | map(select(. != "")) | join("\n\n")) as $context
    | (if $news != "" then { systemMessage: ("pinax health: " + $news) } else {} end)
    + { hookSpecificOutput: { hookEventName: "SessionStart", additionalContext: $context } }'
else
  jq -n --arg health "$health" --arg place "$place" '
    { injectSteps: ([$health, $place] | map(select(. != "")) | map({ systemMessage: { systemMessage: . } })) }'
fi
exit 0
