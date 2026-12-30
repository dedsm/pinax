{
  description = "pinax: a local-first second brain that coding agents keep";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
  # crane builds the package in two derivations, the crates' dependencies apart (nix/package.nix).
  inputs.crane.url = "github:ipetkov/crane";
  # Home Manager evaluates the module in its checks (nix/checks.nix); the module itself needs nothing from it.
  inputs.home-manager = {
    url = "github:nix-community/home-manager/release-26.11";
    inputs.nixpkgs.follows = "nixpkgs";
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
      home-manager,
    }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      # The browser the black-box tests open the web app in (tests/src/browser.rs), headless; web/package.json
      # pins playwright-core, whose driver runs it, at this version. The ffmpeg it records the site's videos with is
      # Playwright's own, an encoder of theirs and little else (D-074).
      browsersFor =
        pkgs:
        pkgs.playwright-driver.browsers.override {
          withChromium = false;
          withChromiumHeadlessShell = true;
          withFfmpeg = true;
          withFirefox = false;
          withWebkit = false;
        };
      # The only fonts that browser draws with on Linux (scripts/run-browser.mjs, tests/src/browser.rs): the first a Linux
      # machine can have of the list the web app's design system names (--fontStack-sansSerif and --fontStack-monospace of
      # @primer/primitives), for text and for code. What names them alone is a fontconfig file of ours, since nixpkgs'
      # makeFontsConf adds the machine's folders and rules.
      fontsFor =
        pkgs:
        pkgs.runCommand "pinax-fonts" { } ''
          mkdir -p $out/fonts
          ln -s ${pkgs.noto-fonts}/share/fonts/noto/NotoSans.ttf ${pkgs.noto-fonts}/share/fonts/noto/NotoSans-Italic.ttf $out/fonts/
          ln -s ${pkgs.liberation_ttf}/share/fonts/truetype/LiberationMono-*.ttf $out/fonts/
          cat > $out/fonts.conf <<EOF
          <?xml version="1.0"?>
          <!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
          <fontconfig>
            <dir>$out/fonts</dir>
            <cachedir prefix="xdg">fontconfig</cachedir>
          </fontconfig>
          EOF
        '';
      # Electron's makers' own archive for this system, as `pinax setup` fetches it (app/setup/electron.json, D-094).
      electronArchiveFor =
        pkgs:
        let
          declared = pkgs.lib.importJSON ./app/setup/electron.json;
          system =
            {
              x86_64-linux = "linux-x64";
              aarch64-linux = "linux-arm64";
              aarch64-darwin = "darwin-arm64";
            }
            .${pkgs.stdenv.hostPlatform.system};
        in
        pkgs.fetchurl {
          url =
            builtins.replaceStrings [ "{{version}}" "{{system}}" ] [ declared.version system ]
              declared.url;
          inherit (declared.archives.${system}) sha256;
        };
      pinaxFor =
        pkgs:
        pkgs.callPackage ./nix/package.nix {
          craneLib = crane.mkLib pkgs;
          sourceDate =
            let
              part = from: length: builtins.substring from length self.lastModifiedDate;
            in
            "${part 0 4}-${part 4 2}-${part 6 2}T${part 8 2}:${part 10 2}:${part 12 2}Z";
        };
    in
    {
      overlays.default = final: _prev: {
        pinax = pinaxFor final;
      };

      packages = forAll (pkgs: rec {
        pinax = pinaxFor pkgs;
        git-crypt = pinax.git-crypt;
        # The app, a window around `pinax web`, for who asks for it (D-089).
        app = pkgs.callPackage ./nix/app.nix { inherit pinax; };
        default = pinax;
      });

      homeManagerModules.default = import ./nix/module.nix { inherit (self) packages; };

      devShells = forAll (pkgs: {
        # The sums of what CI downloads in place of Nix ride along as the shell's environment (nix/ci-downloads.nix),
        # for scripts/check.d/tools to write into .github/tools.env and check there.
        default = pkgs.mkShell (
          import ./nix/ci-downloads.nix { inherit (pkgs) bash nodejs herdr-core shfmt; }
          // {
            PINAX_BROWSERS = browsersFor pkgs;
            # An editor's cargo builds the tests' browser library too, outside scripts/dev, which sets the same: no
            # driver is downloaded (D-058).
            PLAYWRIGHT_SKIP_DRIVER_DOWNLOAD = "1";
            # The hc the black-box tests run the web app's sessions in (tests/src/hc.rs), never the person's own.
            PINAX_SPEC_HC = "${pkgs.herdr-core}/bin/hc";
            # What the app runs in, which the black-box tests start on a screen of their own (tests/src/app.rs, D-089).
            PINAX_ELECTRON = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux "${pkgs.electron}/bin/electron";
            # What its makers release of it, which the tests' curl hands to `pinax setup` (tests/src/electron.rs, D-094).
            PINAX_ELECTRON_ARCHIVE = electronArchiveFor pkgs;
            # The fontconfig file of the fonts that browser draws with; macOS's browser reads none and draws with its own.
            PINAX_FONTS = pkgs.lib.optionalString pkgs.stdenv.hostPlatform.isLinux "${fontsFor pkgs}/fonts.conf";
            packages =
              with pkgs;
              [
                cargo
                rustc
                clippy
                cargo-nextest
                rustfmt
                rust-analyzer
                git
                git-crypt
                gnupg
                nodejs
                shellcheck
                # The parser the loop reads the driver's shell commands with (.claude/skills/pinax/loop/shell.mjs).
                shfmt
                committed
                pinact
                python3Packages.towncrier
                # The files of a release and what installs it (dist-workspace.toml, D-077).
                cargo-dist
                curl
                zsh
                # What answers setup's questions in a release's trial (scripts/release-trial).
                expect
                jq
              ]
              ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
                bubblewrap
                # What the test that a run opens each file once watches a run with (tests/src/opened.rs, D-082).
                strace
                # The screen the tests open the app on, what puts its windows in front, and the hands that press its keys (tests/src/app.rs).
                xvfb
                openbox
                xdotool
                tini
                util-linux
              ]
              # flock, which util-linux gives on Linux.
              ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isDarwin [ flock ];
          }
        );
      });

      checks = forAll (
        pkgs:
        let
          pinax = self.packages.${pkgs.stdenv.hostPlatform.system}.pinax;
        in
        import ./nix/checks.nix {
          inherit pkgs pinax home-manager;
          inherit (pkgs) lib;
          module = self.homeManagerModules.default;
        }
        // {
          package = pinax;
          # The crates' dependencies, built apart from Pinax's own source (nix/package.nix): the package fails to
          # evaluate here unless it takes its compiled artifacts from that derivation, the one CI's binary cache keeps.
          deps =
            assert pkgs.lib.assertMsg (
              (pinax.cargoArtifacts.drvPath or null) == pinax.deps.drvPath
            ) "the package does not reuse its dependencies' derivation (cargoArtifacts)";
            pinax.deps;
          # The packaged binary runs: `pinax today` on the fixed clock, with --store in the build directory (the
          # real-store guard refuses the default store under PINAX_NOW).
          runs = pkgs.runCommand "pinax-runs" { nativeBuildInputs = [ pinax ]; } ''
            today=$(PINAX_NOW=2030-01-02 TZ=UTC pinax --store "$PWD/store" today)
            if [ "$today" != 2030-01-02 ]; then
              echo "pinax today printed '$today', not 2030-01-02" >&2
              exit 1
            fi
            touch "$out"
          '';
        }
      );

      formatter = forAll (pkgs: pkgs.nixfmt);
    };
}
