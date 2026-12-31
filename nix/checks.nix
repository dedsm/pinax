# The checks of what the flake builds beyond the binary's own tests: the package's contents, the Home Manager module's
# evaluation and activation step, and the agents' folders and the reminders' timer it installs against those `pinax setup`
# writes.
{
  pkgs,
  lib,
  pinax,
  module,
  home-manager,
}:
let
  isDarwin = pkgs.stdenv.hostPlatform.isDarwin;

  # The module evaluated for a home with `settings` beside it.
  home = settings: (evaluated settings).config;
  evaluated =
    settings:
    home-manager.lib.homeManagerConfiguration {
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
    };

  # The notes of what is new in Pinax, those of its releases among them, and the lines of each that say how to get or try it.
  notes = lib.filter (file: lib.hasPrefix "ST" (baseNameOf file)) (
    lib.filesystem.listFilesRecursive ../changelog.d
  );
  ways =
    text: lib.filter (line: builtins.match "(Get|Try) it.*" line != null) (lib.splitString "\n" text);
  # The options of the module such lines name that it does not have.
  unknownOptions =
    texts:
    let
      options = (evaluated { }).options;
      named =
        line:
        map lib.head (
          lib.filter lib.isList (builtins.split "programs\\.pinax\\.([A-Za-z]+(\\.[A-Za-z]+)*)" line)
        );
      isKnown =
        name:
        lib.hasAttrByPath (
          [
            "programs"
            "pinax"
          ]
          ++ lib.splitString "." name
        ) options;
    in
    lib.filter (name: !isKnown name) (lib.concatMap named (lib.concatMap ways texts));

  # Each fact the module must hold, by name: the check fails naming each one that does not.
  facts =
    let
      cfg = home { };
      files = cfg.home.file;
      shows = [
        "${pinax}/bin/pinax"
        "notify"
        "--show"
      ];
      # What the timer starts, as words.
      started =
        of:
        if isDarwin then
          of.launchd.agents.pinax-health.config.ProgramArguments
        else
          lib.splitString " " (toString (lib.toList of.systemd.user.services.pinax-health.Service.ExecStart));
      mine = home {
        notify.sender = [
          "/bin/mine"
          "--loud"
        ];
      };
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
      "what is said of the store's manual comes after all else a switch does" =
        (lib.last (home-manager.lib.hm.dag.topoSort cfg.home.activation).result).name == "pinaxManual";
      "each agent's folder" = lib.all (folder: lib.any (lib.hasPrefix folder) (lib.attrNames files)) [
        ".claude/skills/pinax/"
        ".gemini/config/plugins/pinax/"
      ];
      "the deprecated sessionStart gives the entry it gave, and nothing without Claude Code" =
        cfg.programs.pinax.claudeCode.sessionStart == [
          {
            matcher = "startup|resume|clear";
            hooks = [
              {
                type = "command";
                command = "~/.local/bin/claude-pinax-health.sh";
              }
            ];
          }
        ]
        && files ? ".local/bin/claude-pinax-health.sh"
        && off.programs.pinax.claudeCode.sessionStart == [ ]
        && !(off.home.file ? ".local/bin/claude-pinax-health.sh");
      "notify.sender is an empty list until the person sets it" = cfg.programs.pinax.notify.sender == [ ];
      "the timer runs pinax notify --show, with the sender the person set after --" =
        started cfg == shows
        &&
          started mine == shows
          ++ [
            "--"
            "/bin/mine"
            "--loud"
          ];
      "a note names no option the module does not have" =
        unknownOptions (map builtins.readFile notes) == [ ];
      "a note that names one is found" =
        unknownOptions [
          "Pinax counts.\nGet it with Nix: `programs.pinax.juggle = true`.\nGet it: `programs.pinax.notify.enable = true`, not `programs.pinax.notify.juggle`."
        ] == [
          "juggle"
          "notify.juggle"
        ];
      "the app is there when it is asked for, and not before" =
        apps cfg == [ ] && lib.length (apps withApp) == 1;
      "no herdr mod" = !(lib.any (lib.hasInfix "herdr") (lib.attrNames files));
      "each agent's part and the notifier switch off" =
        !(lib.any (f: lib.hasPrefix ".claude" f || lib.hasPrefix ".gemini" f) (lib.attrNames off.home.file))
        && !(off.systemd.user.timers ? pinax-health)
        && !(off.launchd.agents ? pinax-health);
    }
    // (
      if isDarwin then
        {
          "a launchd agent at 0, 15, 30 and 45, of setup's own label" =
            # Home Manager fills each entry's other fields with null (any).
            map (lib.filterAttrs (_: v: v != null)) cfg.launchd.agents.pinax-health.config.StartCalendarInterval
            == [
              { Minute = 0; }
              { Minute = 15; }
              { Minute = 30; }
              { Minute = 45; }
            ]
            && cfg.launchd.agents.pinax-health.config.Label == "pinax-health";
        }
      else
        {
          "a systemd user timer every 15 minutes, persistent" =
            cfg.systemd.user.timers.pinax-health.Timer == {
              OnCalendar = "*:0/15";
              Persistent = true;
            };
        }
    );
  # The app of a home that asks for it, with a pinax of its own.
  withApp = home {
    app.enable = true;
    package = itsOwn;
  };
  itsOwn = pinax.overrideAttrs { pname = "pinax-of-the-module"; };
  appIcon =
    pkgs.runCommand "pinax.icns"
      {
        nativeBuildInputs = [
          pkgs.librsvg
          pkgs.libicns
        ];
      }
      ''
        for size in 16 32 128 256 512; do
          rsvg-convert --width $size --height $size ${../app/setup/pinax.svg} --output icon_$size.png
        done
        png2icns $out icon_*.png
      '';
  apps = config: lib.filter (package: lib.getName package == "pinax-app") config.home.packages;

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

  # The app as the module installs it (D-089): its entry in the menu, with its name and its icon, starts Electron with the app's
  # own files and no other argument, and these start the module's pinax. A home that did not ask for it has nothing of it
  # or of Electron.
  # `pinax setup` puts together the same app from the makers' own archive (D-094): of the version this one has, which is the
  # one the tests start, and with an icon for a Mac drawn from the app's own.
  app = pkgs.runCommand "pinax-app-installed" { nativeBuildInputs = [ pkgs.jq ]; } ''
    fail() { echo "the app: $*" >&2; exit 1; }
    app=${lib.head (apps withApp)}
    ${
      if isDarwin then
        ''
          contents=$app/Applications/Pinax.app/Contents
          files=$contents/Resources/app
          installed=$files
          grep -A1 '<key>CFBundleName</key>' "$contents/Info.plist" | grep -qF '<string>Pinax</string>' || fail "it is not named Pinax"
          ! cmp -s "$contents/Resources/electron.icns" ${pkgs.electron}/Applications/Electron.app/Contents/Resources/electron.icns || fail "it has Electron's icon"
          [ "$(ls "$contents/MacOS")" = Electron ] || fail "something else than Electron starts it"
        ''
      else
        ''
          entry=$app/share/applications/pinax.desktop
          files=$app/share/pinax-app
          installed="$app/bin $app/share"
          for line in Name=Pinax Icon=pinax Exec=pinax-app; do grep -qxF "$line" "$entry" || fail "no $line in its entry"; done
          cmp "$app/share/icons/hicolor/scalable/apps/pinax.svg" ${../docs/design/web-app/app-icon.svg} || fail "it has another icon"
          printf '#!%s\nexec %s %s\n' ${pkgs.stdenvNoCC.shell} ${lib.getExe pkgs.electron} "$files" | cmp - "$app/bin/pinax-app" || fail "it starts so: $(cat "$app/bin/pinax-app")"
        ''
    }
    [ "$(jq -r .version ${../app/setup/electron.json})" = ${pkgs.electron.version} ] || fail "app/setup/electron.json names another Electron than the flake's, ${pkgs.electron.version}: write that version there, with the sum and the length of each archive, from SHASUMS256.txt of its makers' release"
    cmp ${../app/setup/pinax.icns} ${appIcon} || fail "app/setup/pinax.icns is not drawn from app/setup/pinax.svg: cp ${appIcon} app/setup/pinax.icns"
    [ "$(jq -r .pinax "$files/package.json")" = ${itsOwn}/bin/pinax ] || fail "it starts $(jq -r .pinax "$files/package.json")"
    [ -f "$files/$(jq -r .main "$files/package.json")" ] || fail "it has no program"
    ! grep -RniE 'no-sandbox|disable[a-z_-]*sandbox|sandbox: *false' $installed ${pinax} || fail "its sandbox is taken away"
    ! grep -iE 'electron|pinax-app' ${
      pkgs.closureInfo { rootPaths = [ (home { }).home.activationPackage ]; }
    }/store-paths || fail "a home without it holds some of it"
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

  # That Nix built this Pinax is compiled into it, so what its page says of having a newer one is asked of the package itself. A
  # program that stands in for curl gives the newest release.
  newest-with-nix =
    let
      release = pkgs.writeText "newest.json" (
        builtins.toJSON {
          tag_name = "v99.0.0";
          body = "### New\n\n- A thing.\n";
          draft = false;
          prerelease = false;
        }
      );
      answers = pkgs.writeShellScript "curl" "cat ${release}";
    in
    pkgs.runCommand "pinax-newest-with-nix"
      {
        nativeBuildInputs = [
          pinax
          pkgs.curl
          pkgs.jq
        ];
      }
      ''
        fail() { echo "the newest, with Nix: $*" >&2; exit 1; }
        export HOME=$PWD/home
        mkdir home
        export GIT_AUTHOR_NAME=a GIT_AUTHOR_EMAIL=a@example.com GIT_COMMITTER_NAME=a GIT_COMMITTER_EMAIL=a@example.com
        pinax init --no-gpg "$PWD/store" > made 2>&1 || fail "no store: $(cat made)"
        PINAX_CURL=${answers} pinax --store "$PWD/store" web > address &
        served=$!
        for _ in $(seq 100); do [ ! -s address ] || break; sleep 0.1; done
        origin=$(sed 's|/#.*||' address)
        let_in=$(sed 's|.*/#||' address)
        asks() { curl -fsS -H "Authorization: Bearer $let_in" -H "Origin: $origin" "$@"; }
        let_in=$(asks -X POST "$origin/api/token" | jq -r .token)
        asks -X POST -H 'Content-Type: application/json' -d '{}' "$origin/api/computer/newest" > looked || fail "it does not look: $(cat looked)"
        asks "$origin/api/computer" > said || fail "no page of this computer"
        [ "$(jq -r '.computer.newest.newer.by' said)" = "Installed by Nix" ] || fail "it does not say Nix installed it: $(cat said)"
        jq -r '.computer.newest.newer.ways[] | .said, .run' said > ways
        grep -qi rebuild ways || fail "no rebuild is told: $(cat ways)"
        grep -q 'profile upgrade' ways || fail "no command of nix profile is told: $(cat ways)"
        kill -INT $served
        wait $served || fail "it exited $? when interrupted"
        touch $out
      '';

  # The folders Home Manager installs are the ones this pinax's own `setup` writes, but for the mark of who wrote them and setup's list of its files;
  # and `setup` leaves them as they are, naming Home Manager, the reminders' timer among them. The person's systemd or launchd
  # is stood in for by a program that says yes to all it is asked.
  agents-folders =
    let
      cfg = home { };
      files = lib.filterAttrs (
        path: _: lib.hasPrefix ".claude/" path || lib.hasPrefix ".gemini/" path
      ) cfg.home.file;
      units =
        if isDarwin then
          {
            "Library/LaunchAgents/pinax-health.plist" = pkgs.writeText "pinax-health.plist" (
              lib.generators.toPlist { escape = true; } cfg.launchd.agents.pinax-health.config
            );
          }
        else
          lib.mapAttrs' (path: file: lib.nameValuePair ".config/${path}" file.source) (
            lib.filterAttrs (path: _: lib.hasPrefix "systemd/user/pinax-health." path) cfg.xdg.configFile
          );
    in
    pkgs.runCommand "pinax-agents-folders" { nativeBuildInputs = [ pinax ]; } ''
      export HOME=$PWD/by-setup
      mkdir -p "$HOME/.gemini" by-home-manager/.gemini
      export PINAX_SYSTEMCTL=${pkgs.coreutils}/bin/true PINAX_LAUNCHCTL=${pkgs.coreutils}/bin/true
      pinax setup --yes >said
      ! grep '^app: ' said || { echo "setup offers the app where Nix installed Pinax" >&2; exit 1; }
      ! pinax setup --yes --app 2>said || { echo "setup says it added the app where Nix installed Pinax" >&2; exit 1; }
      grep -q '^pinax: app: not added: .*programs.pinax.app.enable' said || { cat said >&2; exit 1; }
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
      diff -r expected/.claude compared/.claude
      diff -r expected/.gemini compared/.gemini
      ${lib.concatStrings (
        lib.mapAttrsToList (path: source: ''
          [ -e "by-setup/"${lib.escapeShellArg path} ] || { echo "setup writes no ${path}" >&2; exit 1; }
          mkdir -p "by-home-manager/$(dirname ${lib.escapeShellArg path})"
          ln -s ${source} by-home-manager/${lib.escapeShellArg path}
        '') units
      )}
      export HOME=$PWD/by-home-manager
      if pinax setup --yes 2>said; then echo "setup took Home Manager's folders for its own" >&2; exit 1; fi
      [ "$(grep -c 'Home Manager wrote it' said)" = ${
        toString (2 + lib.length (lib.attrNames units))
      } ] || { cat said >&2; exit 1; }
      touch $out
    '';

  # The module's evaluation: each fact above holds.
  module =
    if failed == [ ] then
      pkgs.runCommand "pinax-module" { } "touch $out"
    else
      throw "the Home Manager module: ${lib.concatStringsSep "; " failed}";

  # The activation step, with this pinax and stores it made: the store that local.toml names, or the one at ~/pinax when it
  # names none, gets its hooks and its filter again, whatever PINAX_DIR says, and no other store does; a home with no store is
  # told how to make one.
  activation =
    let
      step = (home { }).home.activation.pinax.data;
    in
    pkgs.runCommand "pinax-activation"
      {
        nativeBuildInputs = [
          pinax
          pinax.git-crypt
          pkgs.git
        ];
      }
      ''
        set -euo pipefail
        export HOME=$PWD/home GIT_AUTHOR_NAME=a GIT_AUTHOR_EMAIL=a@b GIT_COMMITTER_NAME=a GIT_COMMITTER_EMAIL=a@b
        mkdir -p "$HOME/.config/pinax"
        run() { "$@"; }
        step=${lib.escapeShellArg step}
        fail() { echo "$1: $(cat err)" >&2; exit 1; }
        filter() { git -C "$1" config filter.git-crypt.clean; }
        spoil() { rm -f "$1"/.git/hooks/pre-*; git -C "$1" config filter.git-crypt.clean '"/gone/git-crypt" clean'; }
        is_mended() { [ -x "$1/.git/hooks/pre-commit" ] && [ -x "$1/.git/hooks/pre-push" ] && filter "$1" | grep -qF ${pinax.git-crypt}/bin/git-crypt; }
        is_spoiled() { [ ! -e "$1/.git/hooks/pre-commit" ] && filter "$1" | grep -qF /gone/git-crypt; }

        (eval "$step") 2>err || fail "with no store the step fails"
        grep -qF 'run `pinax init`' err || fail "with no store it says"
        [ ! -e "$HOME/pinax" ] || fail "it made a store"

        for store in pinax notes; do pinax init "$HOME/$store" --no-gpg; spoil "$HOME/$store"; done
        (PINAX_DIR=$HOME/notes; export PINAX_DIR; eval "$step") 2>err || fail "with ~/pinax the step fails"
        [ ! -s err ] || fail "with ~/pinax it says"
        is_mended "$HOME/pinax" || fail "~/pinax was not looked after"
        is_spoiled "$HOME/notes" || fail "a store that only PINAX_DIR names was changed"

        spoil "$HOME/pinax"
        echo 'store = "~/notes"' > "$HOME/.config/pinax/local.toml"
        (eval "$step") 2>err || fail "with local.toml's store the step fails"
        [ ! -s err ] || fail "with local.toml's store it says"
        is_mended "$HOME/notes" || fail "the store local.toml names was not looked after"
        is_spoiled "$HOME/pinax" || fail "~/pinax was changed, though local.toml names another"
        touch $out
      '';

  # The end of a switch, with this pinax and a store it made: it says one line when the store's manual is not this pinax's,
  # and nothing when it is, when the store is locked and when there is none.
  manual =
    let
      step = (home { }).home.activation.pinaxManual.data;
      line = "the store's manual is not this Pinax's — run pinax sync";
    in
    pkgs.runCommand "pinax-manual"
      {
        nativeBuildInputs = [
          pinax
          pinax.git-crypt
          pkgs.git
        ];
      }
      ''
        set -euo pipefail
        export HOME=$PWD/home GIT_AUTHOR_NAME=a GIT_AUTHOR_EMAIL=a@b GIT_COMMITTER_NAME=a GIT_COMMITTER_EMAIL=a@b
        mkdir -p "$HOME"
        step=${lib.escapeShellArg step}
        says() {
          (eval "$step") >said 2>&1 || { echo "$1: the step failed: $(cat said)" >&2; exit 1; }
          [ "$(cat said)" = "$2" ] || { echo "$1: said '$(cat said)', not '$2'" >&2; exit 1; }
        }
        says "no store" ""
        pinax init "$HOME/pinax" --no-gpg
        grep -qxF 'source = ${pinax.sourceDate}' "$HOME/pinax/.pinax-synced" || {
          echo "pinax was not built with its date: $(cat "$HOME/pinax/.pinax-synced")" >&2
          exit 1
        }
        cd "$HOME/pinax"
        git ls-files -z --cached --others --exclude-standard | pinax commit --paths-from-stdin
        cd - >/dev/null
        says "a new store" ""
        # Of what is new, this pinax tells the way for who installed with Nix, and only that one.
        { sed '/^told/,$d' "$HOME/pinax/.pinax-synced"; echo 'told = []'; } >record
        cp record "$HOME/pinax/.pinax-synced"
        pinax --store "$HOME/pinax" sync --dry-run >news
        ways() { find ${../changelog.d} \( -name "ST*.new*.md" -o -name "ST*.changed*.md" \) -exec cat {} + | sed -n "s/^\(Get\|Try\) it $1 Nix: /  \1 it: /p"; }
        ways with >with
        ways without >without
        [ -s with ] || { echo "no note has a way with Nix" >&2; exit 1; }
        while IFS= read -r way; do
          grep -qxF -- "$way" news || { echo "not told: '$way', in: $(cat news)" >&2; exit 1; }
        done <with
        while IFS= read -r way; do
          ! grep -qxF -- "$way" news || { echo "told, though it is not for Nix: '$way'" >&2; exit 1; }
        done <without
        says "a store that was not told what is new" ""
        git -C "$HOME/pinax" checkout -- .pinax-synced
        echo "# An older manual" > "$HOME/pinax/AGENTS.md"
        says "an older manual" ${lib.escapeShellArg line}
        mkdir -p "$HOME/.config/pinax"
        mv "$HOME/pinax" "$HOME/notes"
        says "an older manual where nothing says it is" ""
        echo 'store = "~/notes"' > "$HOME/.config/pinax/local.toml"
        says "an older manual in the store local.toml names" ${lib.escapeShellArg line}
        rm "$HOME/.config/pinax/local.toml"
        mv "$HOME/notes" "$HOME/pinax"
        git -C "$HOME/pinax" checkout -- AGENTS.md
        git -C "$HOME/pinax" crypt export-key "$PWD/key"
        echo "version = \"99.0.0\"" > "$HOME/pinax/.pinax-synced"
        says "a store synced by a newer pinax" ""
        git -C "$HOME/pinax" checkout -- .pinax-synced
        pinax encrypt --lock
        says "a locked store" ""
        touch $out
      '';
}
