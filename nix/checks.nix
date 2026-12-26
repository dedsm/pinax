# The checks of what the flake builds beyond the binary's own tests: the package's contents, the notifier against a
# fake pinax for each exit status, the Home Manager module's evaluation and activation step, and the agents' folders it
# installs against those `pinax setup` writes.
{
  pkgs,
  lib,
  pinax,
  module,
  home-manager,
}:
let
  isDarwin = pkgs.stdenv.hostPlatform.isDarwin;

  # A `pinax` whose commands exit as the case says: `health` runs HEALTH, `notify` exits CLAIM, the rest exit 0.
  fake =
    name:
    {
      health ? "exit 0",
      claim ? 0,
    }:
    pkgs.writeShellScriptBin "pinax" ''
      # fake-${name}
      case "$1" in
        health) ${health} ;;
        notify) exit ${toString claim} ;;
      esac
    '';
  hooksWith = p: pkgs.callPackage ./hooks.nix { pinax = p; };

  # The module evaluated for a home with `settings` beside it.
  home =
    settings:
    (home-manager.lib.homeManagerConfiguration {
      inherit pkgs;
      modules = [
        module
        {
          home = {
            username = "pinax";
            homeDirectory = if isDarwin then "/Users/pinax" else "/home/pinax";
            stateVersion = "25.05";
            enableNixpkgsReleaseCheck = false;
          };
          programs.pinax = {
            enable = true;
          }
          // settings;
        }
      ];
    }).config;

  # Each fact the module must hold, by name: the check fails naming each one that does not.
  facts =
    let
      cfg = home { };
      hooks = hooksWith pinax;
      files = cfg.home.file;
      notify = "${hooks.healthNotify}/bin/pinax-health-notify";
      off = home {
        claudeCode.enable = false;
        antigravity.enable = false;
        notify.enable = false;
      };
    in
    {
      "home.packages holds pinax" = builtins.elem pinax cfg.home.packages;
      "home.packages holds git-crypt as it was released" =
        builtins.elem pinax.git-crypt cfg.home.packages && (pinax.git-crypt.patches or [ ]) == [ ];
      "an activation step runs after the files are written" =
        lib.elem "writeBoundary" cfg.home.activation.pinax.after;
      "each agent's folder, and nothing in ~/.local/bin" =
        lib.all (folder: lib.any (lib.hasPrefix folder) (lib.attrNames files)) [
          ".claude/skills/pinax/"
          ".gemini/config/plugins/pinax/"
        ]
        && !(lib.any (lib.hasPrefix ".local/bin") (lib.attrNames files));
      "no herdr mod" = !(lib.any (lib.hasInfix "herdr") (lib.attrNames files));
      "each agent's part and the notifier switch off" =
        !(lib.any (f: lib.hasPrefix ".claude" f || lib.hasPrefix ".gemini" f) (lib.attrNames off.home.file))
        && !(off.systemd.user.timers ? pinax-health)
        && !(off.launchd.agents ? pinax-health);
    }
    // (
      if isDarwin then
        {
          "a launchd agent at 0, 15, 30 and 45 runs the notifier" =
            # Home Manager fills each entry's other fields with null (any).
            map (lib.filterAttrs (_: v: v != null)) cfg.launchd.agents.pinax-health.config.StartCalendarInterval
            == [
              { Minute = 0; }
              { Minute = 15; }
              { Minute = 30; }
              { Minute = 45; }
            ]
            && lib.head cfg.launchd.agents.pinax-health.config.ProgramArguments == notify;
        }
      else
        {
          "a systemd user timer every 15 minutes, persistent" =
            cfg.systemd.user.timers.pinax-health.Timer == {
              OnCalendar = "*:0/15";
              Persistent = true;
            };
          "its service runs the notifier through notify-send" =
            lib.hasPrefix "${notify} ${pkgs.libnotify}/bin/notify-send" (
              toString (lib.toList cfg.systemd.user.services.pinax-health.Service.ExecStart)
            );
        }
    );
  failed = lib.attrNames (lib.filterAttrs (_: ok: !ok) facts);
in
{
  # The package: the schemas under share/pinax/schemas, and the programs it runs compiled into the binary.
  package-contents = pkgs.runCommand "pinax-package-contents" { nativeBuildInputs = [ pkgs.jq ]; } ''
    fail() { echo "package: $*" >&2; exit 1; }
    schemas=${pinax}/share/pinax/schemas
    [ -f "$schemas/pinax.day.v3.json" ] || fail "no pinax.day.v3.json under share/pinax/schemas"
    for f in "$schemas"/*.json; do
      jq -e '."$schema" and .title' "$f" >/dev/null || fail "$f is no JSON schema"
    done
    for made in pinax-schemas pinax-reference; do
      [ ! -e "${pinax}/bin/$made" ] || fail "$made is installed"
    done
    for tool in ${pinax.git-crypt}/bin/git-crypt ${pkgs.git}/bin/git ${pkgs.gnupg}/bin/gpg; do
      grep -qF "$tool" ${pinax}/bin/.pinax-wrapped 2>/dev/null && fail "the binary is wrapped"
      grep -qF "$tool" ${pinax}/bin/pinax || fail "$tool is not compiled into the binary"
    done
    ! grep -i neovim ${
      pkgs.closureInfo { rootPaths = [ pinax ]; }
    }/store-paths || fail "the package carries Neovim"
    touch $out
  '';

  # The web app is in the binary: a lone copy of it, no file beside it, serves the page, and every file the page asks for,
  # as they were built. The sandbox has no network, so nothing is fetched.
  web = pkgs.runCommand "pinax-web" { nativeBuildInputs = [ pkgs.curl ]; } ''
    fail() { echo "pinax web: $*" >&2; exit 1; }
    install -D ${pinax}/bin/pinax alone/pinax
    export HOME=$PWD/home
    ./alone/pinax --store "$PWD/store" web > address &
    served=$!
    for _ in $(seq 100); do [ ! -s address ] || break; sleep 0.1; done
    origin=$(sed 's|/#.*||' address)
    curl -fsS "$origin/" > index.html || fail "no page at $origin"
    cmp index.html ${pinax.app}/index.html || fail "the page is not the app's"
    asked=$(grep -oE '(src|href)="[^"]+"' index.html | cut -d'"' -f2)
    [ "$(echo "$asked" | wc -l)" -ge 2 ] || fail "the page asks for no script and style: $asked"
    for file in $asked; do
      case $file in /assets/*) ;; *) fail "the page asks for $file, not one of its own" ;; esac
      curl -fsS "$origin$file" | cmp - "${pinax.app}$file" || fail "$file is not served as it was built"
    done
    kill -INT $served
    wait $served || fail "it exited $? when interrupted"
    touch $out
  '';

  # The folders Home Manager installs are the ones this pinax's own `setup` writes, but for the mark of who wrote them and setup's list of its files;
  # and `setup` leaves them as they are, naming Home Manager.
  agents-folders =
    let
      files =
        lib.filterAttrs (path: _: lib.hasPrefix ".claude/" path || lib.hasPrefix ".gemini/" path)
          (home { }).home.file;
    in
    pkgs.runCommand "pinax-agents-folders" { nativeBuildInputs = [ pinax ]; } ''
      export HOME=$PWD/by-setup
      mkdir -p "$HOME/.gemini" by-home-manager/.gemini
      pinax setup --yes
      ${lib.concatStrings (
        lib.mapAttrsToList (path: file: ''
          mkdir -p "by-home-manager/$(dirname ${lib.escapeShellArg path})"
          ln -s ${file.source} by-home-manager/${lib.escapeShellArg path}
        '') files
      )}
      cp -rL by-home-manager compared
      chmod -R u+w compared
      grep -rl '"installedBy": "Home Manager"' compared | xargs sed -i 's/"installedBy": "Home Manager"/"installedBy": "pinax setup"/'
      cp -r by-setup expected
      find expected compared -name plugin.json -exec sed -i 's/"files": \[.*\]/"files": []/' {} +
      diff -r expected compared
      export HOME=$PWD/by-home-manager
      if pinax setup --yes 2>said; then echo "setup took Home Manager's folders for its own" >&2; exit 1; fi
      [ "$(grep -c 'Home Manager wrote it' said)" = 2 ] || { cat said >&2; exit 1; }
      touch $out
    '';

  # The notifier against a pinax whose claim and health exit as each case says, and a sender that records its message:
  # every failure reaches the sender, a quiet run sends nothing.
  health-notify =
    let
      notifier =
        name: claim: health:
        "${(hooksWith (fake name { inherit claim health; })).healthNotify}/bin/pinax-health-notify";
      recorder = pkgs.writeShellScript "record" ''printf '%s\n' "$1" >> "$SENT"'';
    in
    pkgs.runCommand "pinax-health-notify" { } ''
      export SENT=$PWD/sent
      # case_ NAME NOTIFIER WANT: the notifier exits 0 and sent exactly WANT (empty: nothing).
      case_() {
        : > "$SENT"
        "$2" ${recorder} || { echo "$1: the notifier exited non-zero"; exit 1; }
        got=$(cat "$SENT")
        [ "$got" = "$3" ] || { echo "$1: sent '$got', wanted '$3'"; exit 1; }
      }
      case_ not-due ${notifier "notdue" 3 "echo unused; exit 1"} ""
      case_ claim-error ${notifier "claimerr" 1 "exit 0"} "pinax notify failed — run: pinax notify --status"
      case_ claim-unexpected ${notifier "claimodd" 2 "exit 0"} "pinax notify failed — run: pinax notify --status"
      case_ clean ${notifier "clean" 0 "exit 0"} ""
      case_ tokens ${notifier "tokens" 0 "echo '1 overdue'; exit 1"} "1 overdue"
      case_ health-crash ${
        notifier "crash" 0 "echo boom >&2; exit 2"
      } "pinax health failed — run: pinax health"
      case_ health-tokenless ${notifier "tokenless" 0 "exit 1"} "pinax health failed — run: pinax health"
      touch $out
    '';

  # The module's evaluation: each fact above holds.
  module =
    if failed == [ ] then
      pkgs.runCommand "pinax-module" { } "touch $out"
    else
      throw "the Home Manager module: ${lib.concatStringsSep "; " failed}";

  # The activation step, run against a pinax that records each command and the store it was given: a store with a
  # repository gets its hooks installed and its filter re-pointed; a home with none is told how to make one.
  activation =
    let
      recorder = pkgs.writeShellScriptBin "pinax" ''printf '%s %s\n' "$*" "$PINAX_DIR" >> "$CALLS"'';
      recording = recorder // {
        inherit (pinax) git-crypt;
      };
      step = (home { package = recording; }).home.activation.pinax.data;
    in
    pkgs.runCommand "pinax-activation" { } ''
      export CALLS=$PWD/calls
      run() { "$@"; }
      step=${lib.escapeShellArg step}
      export HOME=$PWD/with
      mkdir -p "$HOME/pinax/.git"
      eval "$step" 2>err
      want="hooks --install $HOME/pinax
      encrypt --repoint $HOME/pinax"
      [ "$(cat "$CALLS")" = "$want" ] || { echo "with a store: ran '$(cat "$CALLS")'"; exit 1; }
      [ ! -s err ] || { echo "with a store: said $(cat err)"; exit 1; }
      rm "$CALLS"
      export HOME=$PWD/without
      mkdir -p "$HOME"
      eval "$step" 2>err
      [ ! -e "$CALLS" ] || { echo "without a store: ran $(cat "$CALLS")"; exit 1; }
      grep -qF 'pinax init ~/pinax' err || { echo "without a store: said '$(cat err)'"; exit 1; }
      touch $out
    '';
}
