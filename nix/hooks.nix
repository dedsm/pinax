# The programs the module installs for the agents and the timer, built from nix/hooks/ with `pinax` (the package, or a
# fake one in the checks) and jq first on their PATH: an agent's hook and a timer have none of the person's profile.
{
  writeShellApplication,
  writeShellScript,
  jq,
  pinax,
}:
let
  # The scripts set their own shell options, so a test that runs them with bash runs them as installed.
  script =
    name: file: inputs:
    writeShellApplication {
      inherit name;
      runtimeInputs = inputs;
      bashOptions = [ ];
      text = builtins.readFile file;
    };
  sessionStart = script "pinax-session-start" ./hooks/session-start.sh [
    pinax
    jq
  ];
in
{
  claudeCode = writeShellScript "claude-pinax-health" "exec ${sessionStart}/bin/pinax-session-start claude-code";
  antigravity = writeShellScript "antigravity-pinax-health" "exec ${sessionStart}/bin/pinax-session-start antigravity";
  healthNotify = script "pinax-health-notify" ./hooks/health-notify.sh [ pinax ];
}
