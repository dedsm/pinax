# The Home Manager module. It installs the CLI and the git-crypt it bakes in, refreshes the store's commit hooks and
# git-crypt filter on every switch, runs the health notifier on a timer, and gives Claude Code and Antigravity
# the folder `pinax setup` writes without Nix: the skill and the SessionStart hook. The store itself is never seeded here (`pinax
# init` and `pinax clone` make one), and its content is never managed.
{ packages }:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.pinax;
  isDarwin = pkgs.stdenv.hostPlatform.isDarwin;
  flakePinax = packages.${pkgs.stdenv.hostPlatform.system}.pinax;
  pinax = cfg.package;
  hooks = pkgs.callPackage ./hooks.nix { inherit pinax; };

  # What an agent's folder holds and where, and who wrote it: the files the CLI embeds, for `pinax setup` to write.
  shipped = ../skills;
  declared = lib.importJSON (shipped + "/agents.json");
  fill =
    builtins.replaceStrings
      [ "{{version}}" "{{installed_by}}" "{{pinax}}" "\"{{files}}\"" ]
      [
        (lib.importTOML ../Cargo.toml).workspace.package.version
        declared.installedBy.homeManager
        "${pinax}/bin/pinax"
        # Home Manager keeps its own list of what it linked, and takes it away by that.
        "[]"
      ];
  folderOf =
    agent:
    let
      layout = declared.agents.${agent};
      filled = file: { text = fill (builtins.readFile (shipped + "/${agent}/${file}")); };
    in
    lib.mapAttrs' (file: lib.nameValuePair "${layout.folder}/${file}") {
      ${layout.manifest} = filled layout.manifest;
      ${layout.hook} = filled layout.hook;
      "${layout.skill}SKILL.md".source = builtins.path {
        name = "pinax-SKILL.md";
        path = shipped + "/pinax/SKILL.md";
      };
      # The store's manual and scaffold, for the agent to read beside the skill.
      "${layout.skill}templates".source = builtins.path {
        name = "pinax-templates";
        path = ../crates/pinax-lifecycle/templates;
      };
    };

  # The macOS notifier: Notification Center through osascript, the message passed as an argument, never as script text.
  macosNotify = pkgs.writeShellScript "pinax-notify-macos" ''
    exec /usr/bin/osascript -e 'on run argv' -e 'display notification (item 1 of argv) with title "pinax"' \
      -e 'end run' "$1"
  '';
in
{
  options.programs.pinax = {
    enable = lib.mkEnableOption "Pinax, the second brain that coding agents keep";

    package = lib.mkOption {
      type = lib.types.package;
      default = flakePinax;
      defaultText = lib.literalMD "the flake's `pinax`";
      description = "The pinax package; the git-crypt it bakes in (its `git-crypt` attribute) is installed beside it.";
    };

    notify = {
      enable = lib.mkOption {
        type = lib.types.bool;
        default = true;
        description = "Run the health notifier every 15 minutes; the store's schedule decides whether a slot is due.";
      };
      sender = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default =
          if isDarwin then
            [ "${macosNotify}" ]
          else
            [
              "${pkgs.libnotify}/bin/notify-send"
              "--app-name=pinax"
              "pinax"
            ];
        defaultText = lib.literalMD "notify-send on Linux, Notification Center (osascript) on macOS";
        description = "The command that shows a notification, given the message as one more argument.";
      };
    };

    claudeCode.enable = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Install the pinax skill and its SessionStart hook for Claude Code.";
    };

    antigravity.enable = lib.mkOption {
      type = lib.types.bool;
      default = true;
      description = "Install the pinax plugin (the skill and its SessionStart hook) for Antigravity.";
    };
  };

  config = lib.mkIf cfg.enable (
    lib.mkMerge [
      {
        home.packages = [
          pinax
          pinax.git-crypt
        ];

        # The hook shims and the store's git-crypt filter name this build's binaries by store path, so every switch
        # points them at it again. Both are idempotent; a locked clone's filter is left as it is.
        home.activation.pinax = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
          store="$HOME/pinax"
          if [ -e "$store/.git" ]; then
            run env PINAX_DIR="$store" ${pinax}/bin/pinax hooks --install >/dev/null \
              || echo "pinax: could not install the commit hooks in $store; run \`pinax hooks --install\`" >&2
            run env PINAX_DIR="$store" ${pinax}/bin/pinax encrypt --repoint >/dev/null \
              || echo "pinax: could not point $store's git-crypt filter at this build; \`pinax encrypt --status\` names the remedy" >&2
          else
            echo "no store at ~/pinax: run \`pinax init ~/pinax\`, or \`pinax clone <url> ~/pinax\`" >&2
          fi
        '';
      }

      # Home Manager declares both systemd.user and launchd.agents on every platform; mkIf on the platform keeps the
      # attribute names independent of pkgs.
      (lib.mkIf cfg.notify.enable {
        systemd.user = lib.mkIf (!isDarwin) {
          services.pinax-health = {
            Unit.Description = "pinax store health notification";
            Service = {
              Type = "oneshot";
              ExecStart = lib.escapeShellArgs (
                [ "${hooks.healthNotify}/bin/pinax-health-notify" ] ++ cfg.notify.sender
              );
            };
          };
          timers.pinax-health = {
            Unit.Description = "pinax store health notification (every 15 minutes; the store decides)";
            Timer = {
              OnCalendar = "*:0/15";
              # A laptop asleep at a slot fires on waking.
              Persistent = true;
            };
            Install.WantedBy = [ "timers.target" ];
          };
        };
        launchd.agents.pinax-health = lib.mkIf isDarwin {
          enable = true;
          config = {
            ProgramArguments = [ "${hooks.healthNotify}/bin/pinax-health-notify" ] ++ cfg.notify.sender;
            StartCalendarInterval = map (m: { Minute = m; }) [
              0
              15
              30
              45
            ];
          };
        };
      })

      (lib.mkIf cfg.claudeCode.enable { home.file = folderOf "claude-code"; })
      (lib.mkIf cfg.antigravity.enable { home.file = folderOf "antigravity"; })
    ]
  );
}
