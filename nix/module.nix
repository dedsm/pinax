# The Home Manager module: Pinax installed as brain's module installed brain (brain.nix and agent-harness's default.nix
# in nixos-config), so a home switches from one to the other in one step. It installs the CLI, the patched git-crypt and
# the dstask it bakes in (so the agents' `dstask` and Pinax's are one build), refreshes the store's commit hooks and
# git-crypt filter on every switch, runs the health notifier on a timer, and gives Claude Code and Antigravity the
# skill and the SessionStart hook. The store itself is never seeded here (`pinax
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

  skillMd = builtins.path {
    name = "pinax-SKILL.md";
    path = ../skills/pinax/SKILL.md;
  };
  # The store's manual and scaffold, as the CLI embeds them, for the agent to read beside the skill.
  templates = builtins.path {
    name = "pinax-templates";
    path = ../crates/pinax-lifecycle/templates;
  };

  # The macOS notifier: Notification Center through osascript, the message passed as an argument, never as script text.
  macosNotify = pkgs.writeShellScript "pinax-notify-macos" ''
    exec /usr/bin/osascript -e 'on run argv' -e 'display notification (item 1 of argv) with title "pinax"' \
      -e 'end run' "$1"
  '';

  claudeHookPath = ".local/bin/claude-pinax-health.sh";
in
{
  options.programs.pinax = {
    enable = lib.mkEnableOption "Pinax, the second brain that coding agents keep";

    nvim = lib.mkOption {
      type = lib.types.nullOr lib.types.package;
      default = null;
      example = lib.literalExpression "config.programs.neovim.finalPackage";
      description = "The Neovim the package bakes in (unused until an edit command exists); null keeps the flake's own.";
    };

    package = lib.mkOption {
      type = lib.types.package;
      default = if cfg.nvim == null then flakePinax else flakePinax.override { inherit (cfg) nvim; };
      defaultText = lib.literalMD "the flake's `pinax`, built with `nvim` when one is given";
      description = "The pinax package; the git-crypt and the dstask it bakes in (its `git-crypt` and `dstask` attributes) are installed beside it.";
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

    claudeCode = {
      enable = lib.mkOption {
        type = lib.types.bool;
        default = true;
        description = "Install the pinax skill and its SessionStart hook for Claude Code.";
      };
      sessionStart = lib.mkOption {
        type = lib.types.listOf lib.types.attrs;
        readOnly = true;
        default = lib.optional (cfg.enable && cfg.claudeCode.enable) {
          # Not "compact": the lines would repeat mid-task.
          matcher = "startup|resume|clear";
          hooks = [
            {
              type = "command";
              command = "~/${claudeHookPath}";
            }
          ];
        };
        description = ''
          The SessionStart entries for ~/.claude/settings.json, for whatever module writes that file to splice in. The
          command is a stable path (the script is linked there), so a merge can find its own entry again.
        '';
      };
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
          pinax.dstask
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

      (lib.mkIf cfg.claudeCode.enable {
        home.file.".claude/skills/pinax/SKILL.md".source = skillMd;
        home.file.".claude/skills/pinax/templates".source = templates;
        home.file.${claudeHookPath}.source = hooks.claudeCode;
      })

      # A plugin rather than a loose skill, so the skill and its hook switch on and off together.
      (lib.mkIf cfg.antigravity.enable {
        home.file.".gemini/config/plugins/pinax/plugin.json".text = builtins.toJSON {
          name = "pinax";
          version = "1.0.0";
          description = "The pinax store's skill and its session-start health and workspace lines";
        };
        home.file.".gemini/config/plugins/pinax/skills/pinax/SKILL.md".source = skillMd;
        home.file.".gemini/config/plugins/pinax/skills/pinax/templates".source = templates;
        home.file.".gemini/config/plugins/pinax/hooks.json".text = builtins.toJSON {
          pinax-health = {
            enabled = true;
            SessionStart = [
              {
                type = "command";
                command = "${hooks.antigravity}";
                timeout = 15;
              }
            ];
          };
        };
      })
    ]
  );
}
