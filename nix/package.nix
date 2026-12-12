{
  lib,
  rustPlatform,
  makeWrapper,
  git,
  git-crypt,
  gnupg,
  dstask,
}:

rustPlatform.buildRustPackage {
  pname = "pinax";
  version = (lib.importTOML ../Cargo.toml).workspace.package.version;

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
  cargoLock.lockFile = ../Cargo.lock;
  cargoBuildFlags = [ "-p" "pinax-cli" ];
  # The tests run in CI through scripts/dev check, in the dev shell, where the black-box tests find the binary.
  doCheck = false;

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

  meta = {
    description = "A local-first second brain that coding agents keep";
    homepage = "https://github.com/dedsm/pinax";
    license = lib.licenses.mit;
    mainProgram = "pinax";
    platforms = lib.platforms.unix;
  };
}
