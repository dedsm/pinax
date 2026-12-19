{
  lib,
  craneLib,
  makeWrapper,
  git,
  git-crypt,
  gnupg,
  dstask,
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
    nativeBuildInputs = [ makeWrapper ];

    # The programs pinax runs, by absolute path: a git hook or an agent has none of the person's profile on PATH, and
    # the git-crypt path is written into a store's filter configuration.
    postFixup = ''
      wrapProgram $out/bin/pinax \
        --set-default PINAX_GIT ${git}/bin/git \
        --set-default PINAX_GITCRYPT ${git-crypt}/bin/git-crypt \
        --set-default PINAX_GPG ${gnupg}/bin/gpg \
        --set-default PINAX_DSTASK ${dstask}/bin/dstask
    '';

    passthru = { inherit deps; };

    meta = {
      description = "A local-first second brain that coding agents keep";
      homepage = "https://github.com/dedsm/pinax";
      license = lib.licenses.mit;
      mainProgram = "pinax";
      platforms = lib.platforms.unix;
    };
  }
)
