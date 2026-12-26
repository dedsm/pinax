# The program the module's timer runs, built from nix/hooks/ with `pinax` (the package, or a fake one in the checks)
# first on its PATH: a timer has none of the person's profile.
{
  writeShellApplication,
  pinax,
}:
{
  # The script sets its own shell options, so a test that runs it with bash runs it as installed.
  healthNotify = writeShellApplication {
    name = "pinax-health-notify";
    runtimeInputs = [ pinax ];
    bashOptions = [ ];
    text = builtins.readFile ./hooks/health-notify.sh;
  };
}
