{
  lib,
  craneLib,
  buildNpmPackage,
  importNpmLock,
  jq,
  git,
  git-crypt,
  gnupg,
}:

# Built with crane in two derivations: the crates' dependencies alone (deps), from a source crane reduces to the
# manifests and Cargo.lock, so it changes only when they do; and the package, which reuses the dependencies' target
# directory and compiles the workspace's crates, the web app (app) built into them. CI's binary cache then holds the
# dependencies across commits.
let
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../crates
      # What pinax setup writes for each agent, embedded in the binary (pinax-lifecycle).
      ../skills
      ../tools
      ../xtask
      ../tests
    ];
  };
  # The web app, web/dist: each npm package fetched by the sum web/package-lock.json pins, none of their scripts run.
  app = buildNpmPackage {
    pname = "pinax-web-app";
    version = common.version;
    src = lib.fileset.toSource {
      root = ../web;
      fileset = lib.fileset.unions [
        ../web/package.json
        ../web/package-lock.json
        ../web/.npmrc
        ../web/index.html
        ../web/vite.config.ts
        ../web/tsconfig.json
        ../web/src
      ];
    };
    npmDeps = importNpmLock { npmRoot = ../web; };
    npmConfigHook = importNpmLock.npmConfigHook;
    installPhase = "cp -r dist $out";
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
    # Where pinax-web-server's build reads it.
    preBuild = "mkdir -p web && cp -r ${app} web/dist";

    # The programs pinax runs, by absolute path, compiled in (root.rs's PINAX_BAKED_*): a git hook or an agent has none
    # of the person's profile on PATH, and the git-crypt path is written into a store's filter configuration. Compiled
    # in rather than set by a wrapper, so the binary the hook shims exec (its current_exe) is the one that knows them.
    env = {
      PINAX_BAKED_GIT = "${git}/bin/git";
      PINAX_BAKED_GITCRYPT = "${git-crypt}/bin/git-crypt";
      PINAX_BAKED_GPG = "${gnupg}/bin/gpg";
    };

    # Each contract's JSON schema, one file per contract (pinax.day/3 as pinax.day.v3.json), printed from the types by
    # pinax-schemas, which is no program of the package; nor is pinax-reference, which makes pages of the site.
    postInstall = ''
      schemas=$out/share/pinax/schemas
      mkdir -p "$schemas"
      "$out/bin/pinax-schemas" > all.json
      for id in $(jq -r 'keys[]' all.json); do
        jq --arg id "$id" '.[$id]' all.json > "$schemas/''${id/\//.v}.json"
      done
      rm "$out/bin/pinax-schemas" "$out/bin/pinax-reference"
    '';

    passthru = {
      inherit
        app
        deps
        git-crypt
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
