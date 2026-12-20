{
  lib,
  craneLib,
  jq,
  git,
  git-crypt,
  gnupg,
  dstask,
  neovim,
  # The editor baked in: the person's configured Neovim when the module is given one, a bare one otherwise.
  nvim ? neovim,
}:

# Built with crane in two derivations: the crates' dependencies alone (deps), from a source crane reduces to the
# manifests and Cargo.lock, so it changes only when they do; and the package, which reuses the dependencies' target
# directory and compiles the workspace's crates. CI's binary cache then holds the dependencies across commits.
let
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      ../tools
      ../xtask
      ../tests
    ];
  };
  common = {
    inherit src;
    pname = "pinax";
    version = (lib.importTOML ../Cargo.toml).workspace.package.version;
    strictDeps = true;
    cargoExtraArgs = "--locked -p pinax-cli";
    # The tests run in CI through scripts/dev check, in the dev shell, where the black-box tests find the binary.
    doCheck = false;
  };
  # Only `cargo build`: crane's default also runs `cargo check`, whose artifacts only a clippy derivation would reuse.
  deps = craneLib.buildDepsOnly (
    common // { buildPhaseCargoCommand = "cargoWithProfile build ${common.cargoExtraArgs}"; }
  );
in
craneLib.buildPackage (
  common
  // {
    cargoArtifacts = deps;
    nativeBuildInputs = [ jq ];

    # The programs pinax runs, by absolute path, compiled in (root.rs's PINAX_BAKED_*): a git hook or an agent has none
    # of the person's profile on PATH, and the git-crypt path is written into a store's filter configuration. Compiled
    # in rather than set by a wrapper, so the binary the hook shims exec (its current_exe) is the one that knows them.
    # Neovim is unused until an edit command exists (D-001).
    env = {
      PINAX_BAKED_GIT = "${git}/bin/git";
      PINAX_BAKED_GITCRYPT = "${git-crypt}/bin/git-crypt";
      PINAX_BAKED_GPG = "${gnupg}/bin/gpg";
      PINAX_BAKED_DSTASK = "${dstask}/bin/dstask";
      PINAX_BAKED_NVIM = "${nvim}/bin/nvim";
    };

    # Each contract's JSON schema, one file per contract (pinax.day/1 as pinax.day.v1.json), printed from the types by
    # pinax-schemas, which is no program of the package.
    postInstall = ''
      schemas=$out/share/pinax/schemas
      mkdir -p "$schemas"
      "$out/bin/pinax-schemas" > all.json
      for id in $(jq -r 'keys[]' all.json); do
        jq --arg id "$id" '.[$id]' all.json > "$schemas/''${id/\//.v}.json"
      done
      rm "$out/bin/pinax-schemas"
    '';

    passthru = {
      inherit
        deps
        git-crypt
        dstask
        nvim
        ;
    };

    meta = {
      description = "A local-first second brain that coding agents keep";
      homepage = "https://github.com/dedsm/pinax";
      license = lib.licenses.mit;
      mainProgram = "pinax";
      platforms = lib.platforms.unix;
    };
  }
)
