{
  description = "pinax: a local-first second brain that coding agents keep";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      gitCryptFor = pkgs: pkgs.callPackage ./nix/git-crypt.nix { };
    in
    {
      overlays.default = final: _prev: {
        pinax = final.callPackage ./nix/package.nix { git-crypt = gitCryptFor final; };
      };

      packages = forAll (pkgs: rec {
        pinax = pkgs.callPackage ./nix/package.nix { git-crypt = gitCryptFor pkgs; };
        default = pinax;
      });

      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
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
              (gitCryptFor pkgs)
              gnupg
              dstask
              nodejs
              shellcheck
            ]
            ++ pkgs.lib.optionals pkgs.stdenv.hostPlatform.isLinux [
              bubblewrap
              util-linux
            ];
        };
      });

      checks = forAll (
        pkgs:
        let
          pinax = self.packages.${pkgs.stdenv.hostPlatform.system}.pinax;
        in
        {
          package = pinax;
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
