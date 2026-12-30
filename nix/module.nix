# The Home Manager module. It installs the CLI and the git-crypt it bakes in, refreshes the store's commit hooks and
# git-crypt filter on every switch, runs `pinax notify --show` on a timer, and gives Claude Code and Antigravity
# the folder `pinax setup` writes without Nix: the skill and the SessionStart hook. An option is never removed at once:
# it is deprecated first, still working, and removed in a later release (D-078). The store itself is never seeded here (`pinax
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
  flakePackages = packages.${pkgs.stdenv.hostPlatform.system};
  pinax = cfg.package;

  # Pinax on the store of the person's own settings.
  ofThePerson = "env -u PINAX_DIR ${pinax}/bin/pinax";

  # What an agent's folder holds and where, and who wrote it: the files the CLI embeds, for `pinax setup` to write.
  shipped = ../skills;
  declared = lib.importJSON (shipped + "/agents.json");
  # What the reminders' timer is called and when it runs, which `pinax setup` reads too.
  timer = lib.importJSON (shipped + "/reminders.json");
  shows = [
    "${pinax}/bin/pinax"
    "notify"
    "--show"
  ]
  ++ lib.optionals (cfg.notify.sender != [ ]) ([ "--" ] ++ cfg.notify.sender);
  unit = {
    Description = timer.description;
    # How `pinax setup` knows who wrote a unit; systemd reads no key that begins so.
    X-InstalledBy = declared.installedBy.homeManager;
  };
  # Where the entry of the deprecated claudeCode.sessionStart finds its script.
  oldHook = ".local/bin/claude-pinax-health.sh";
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
in
{
  options.programs.pinax = {
    enable = lib.mkEnableOption "Pinax, the second brain that coding agents keep";

    package = lib.mkOption {
      type = lib.types.package;
      default = flakePackages.pinax;
      defaultText = lib.literalMD "the flake's `pinax`";
      description = "The pinax package; the git-crypt it bakes in (its `git-crypt` attribute) is installed beside it.";
    };

    app.enable = lib.mkEnableOption "the Pinax app, which shows `pinax web` in a window of its own and is picked from the menu; it brings Electron, a browser of a few hundred megabytes";

    notify = {
      enable = lib.mkOption {
        type = lib.types.bool;
        default = true;
        description = "Look every ${toString timer.everyMinutes} minutes whether a reminder is due, which the store's schedule decides, and show it.";
      };
      sender = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = [ ];
        example = [
          "/run/current-system/sw/bin/notify-send"
          "--urgency=low"
          "pinax"
        ];
        description = ''
          The command that shows a reminder in place of a notification of the desktop, which Pinax shows itself when this
          is empty. It is given the message as one more argument.
        '';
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
        default =
          lib.warn
            "programs.pinax.claudeCode.sessionStart is deprecated and will be removed in a later release: Pinax's own folder in ~/.claude/skills has the hook, so take what reads this option out of your configuration."
            (
              lib.optional (cfg.enable && cfg.claudeCode.enable) {
                matcher = "startup|resume|clear";
                hooks = [
                  {
                    type = "command";
                    command = "~/${oldHook}";
                  }
                ];
              }
            );
        defaultText = lib.literalMD "the entry whose script does nothing any more";
        description = ''
          Deprecated, and removed in a later release: the SessionStart entries for ~/.claude/settings.json, whose script says
          nothing any more. The hook in Pinax's own folder does its work, with nothing in the settings.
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
        ];

        # The hook shims and the store's git-crypt filter name this build's binaries by store path, so every switch
        # points them at it again. Both are idempotent; a locked clone's filter is left as it is. Pinax itself finds the
        # store, by local.toml or in its usual place: a PINAX_DIR of the terminal that rebuilds is of that terminal alone.
        home.activation.pinax = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
          if run ${ofThePerson} hooks --install >/dev/null; then
            run ${ofThePerson} encrypt --repoint >/dev/null \
              || echo "pinax: could not point the store's git-crypt filter at this build; \`pinax encrypt --status\` names the remedy" >&2
          else
            run ${ofThePerson} encrypt --repoint >/dev/null 2>&1 || true
            echo "pinax: no commit hooks were installed: with no store yet, run \`pinax init\`, or \`pinax clone <url>\`; with one, \`pinax hooks --install\`" >&2
          fi
        '';

        # Last of all, so that it is read: whether the store is to be synced, in the words of `pinax health`.
        home.activation.pinaxManual =
          lib.hm.dag.entryAfter
            [
              "pinax"
              "installPackages"
              "linkGeneration"
              "onFilesChange"
              "reloadSystemd"
              "setupLaunchAgents"
            ]
            ''
              behind=$(${ofThePerson} health --no-fetch --class store --json 2>/dev/null \
                | ${pkgs.jq}/bin/jq -r '.tokens[] | select(.key == "manual_behind") | .detail') || true
              if [ -n "$behind" ]; then echo "$behind"; fi
            '';
      }

      (lib.mkIf cfg.app.enable { home.packages = [ (flakePackages.app.override { inherit pinax; }) ]; })

      # Home Manager declares both systemd.user and launchd.agents on every platform; mkIf on the platform keeps the
      # attribute names independent of pkgs.
      (lib.mkIf cfg.notify.enable {
        systemd.user = lib.mkIf (!isDarwin) {
          services.${timer.name} = {
            Unit = unit;
            Service = {
              Type = "oneshot";
              ExecStart = lib.escapeShellArgs shows;
            };
          };
          timers.${timer.name} = {
            Unit = unit;
            Timer = {
              OnCalendar = "*:0/${toString timer.everyMinutes}";
              # A laptop asleep at a slot fires on waking.
              Persistent = true;
            };
            Install.WantedBy = [ "timers.target" ];
          };
        };
        launchd.agents.${timer.name} = lib.mkIf isDarwin {
          enable = true;
          config = {
            # The label `pinax setup` gives its own, so each finds the other's file and there is one timer.
            Label = timer.name;
            InstalledBy = declared.installedBy.homeManager;
            ProgramArguments = shows;
            StartCalendarInterval = lib.genList (n: { Minute = n * timer.everyMinutes; }) (
              60 / timer.everyMinutes
            );
          };
        };
      })

      (lib.mkIf cfg.claudeCode.enable {
        home.file = folderOf "claude-code" // {
          # Silent, so nobody whose settings still name it hears the lines twice.
          ${oldHook}.source = pkgs.writeShellScript "claude-pinax-health.sh" "exit 0";
        };
      })
      (lib.mkIf cfg.antigravity.enable { home.file = folderOf "antigravity"; })
    ]
  );
}
