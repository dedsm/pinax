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

      checks = forAll (pkgs: {
        package = self.packages.${pkgs.stdenv.hostPlatform.system}.pinax;
      });

      formatter = forAll (pkgs: pkgs.nixfmt);
    };
}
