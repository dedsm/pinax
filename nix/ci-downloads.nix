# The SHA-256 of each file CI's jobs download in place of Nix (.github/actions/bash, .github/actions/node,
# .github/actions/shfmt), given to the
# dev shell as environment variables of the same names as their lines in .github/tools.env, which
# scripts/check.d/tools --write writes from them and scripts/check.d/tools checks. CI checks each download against the
# sum tools.env pins, never against one fetched beside the file.
#
# bash's are nixpkgs' own pins: its release tarball and the upstream patches its derivation applies (nixpkgs' local
# patch, pgrp-pipe, is no download and CI's build leaves it out). node's are pinned here, for the release the flake's
# nodejs is: nixpkgs builds node from source and pins no prebuilt archive. After a flake.lock update that moves nodejs,
# the dev shell's NODE_SHA256_* say so and tools' check fails until the sums below are those of the new release (from
# its SHASUMS256.txt, whose signature the release keys verify: https://github.com/nodejs/node#verifying-binaries).
# hc's is pinned the same way, from https://releases.herdr.dev/core/<version>/manifest.json (macos-aarch64), and shfmt's,
# from the digests GitHub gives of its release's files (https://github.com/mvdan/sh/releases).
{
  bash,
  nodejs,
  herdr-core,
  shfmt,
}:
let
  hex =
    hash:
    builtins.convertHash {
      inherit hash;
      hashAlgo = "sha256";
      toHashFormat = "base16";
    };
  node = {
    version = "24.22.3";
    darwin-arm64 = "1d64136c8a43d648d1b3bad10797a4c995b1ca032d2bde8799de43b37f058fe5";
    linux-arm64 = "6e51a2ada00f0011cc266f65d98922b403d7ad88f809ca2aa615a5fe1ce6e86c";
    linux-x64 = "4f2b175a6d53a5c617a80dba2676238a0688cef28c6da4eba35c7d844e66fcfb";
  };
  hc = {
    version = "0.1.20";
    darwin-arm64 = "e58985d3fef6e909f33d3c5a4426e4898c81564a557d4636591cec9e3a06af26";
  };
  shfmtRelease = {
    version = "3.14.1";
    darwin-arm64 = "b7c872db63553ccffc7253aba3ed7d4885a27d83f1ba567b1138c6315a5847e5";
    linux-x64 = "76e77641faa025814b77f153b29796b8e6fa2fca03e0c76a691608b86c7ea7bf";
  };
  hcSum =
    platform:
    if hc.version == herdr-core.version then
      hc.${platform}
    else
      "nix/ci-downloads.nix pins hc ${hc.version}'s archive, the flake's hc is ${herdr-core.version}: pin its sum";
  shfmtSum =
    platform:
    if shfmtRelease.version == shfmt.version then
      shfmtRelease.${platform}
    else
      "nix/ci-downloads.nix pins shfmt ${shfmtRelease.version}'s programs, the flake's shfmt is ${shfmt.version}: pin its sums";
  nodeSum =
    platform:
    if node.version == nodejs.version then
      node.${platform}
    else
      "nix/ci-downloads.nix pins node ${node.version}'s archives, the flake's node is ${nodejs.version}: pin its sums";
in
{
  GNU_BASH_SHA256 = hex bash.src.outputHash;
  # One sum a patch, in the order of their levels (bash<release>-001 first), space-separated.
  GNU_BASH_PATCHES_SHA256 = toString (
    map (p: hex p.outputHash) (builtins.filter (p: p ? outputHash) bash.patches)
  );
  HC_SHA256_DARWIN_ARM64 = hcSum "darwin-arm64";
  NODE_SHA256_DARWIN_ARM64 = nodeSum "darwin-arm64";
  NODE_SHA256_LINUX_ARM64 = nodeSum "linux-arm64";
  NODE_SHA256_LINUX_X64 = nodeSum "linux-x64";
  SHFMT_SHA256_DARWIN_ARM64 = shfmtSum "darwin-arm64";
  SHFMT_SHA256_LINUX_X64 = shfmtSum "linux-x64";
}
