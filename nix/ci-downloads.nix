# The SHA-256 of each file CI's jobs download in place of Nix (.github/actions/bash, .github/actions/node), given to the
# dev shell as environment variables of the same names as their lines in .github/tools.env, which
# scripts/check.d/tools --write writes from them and scripts/check.d/tools checks. CI checks each download against the
# sum tools.env pins, never against one fetched beside the file.
#
# bash's are nixpkgs' own pins: its release tarball and the upstream patches its derivation applies (nixpkgs' local
# patch, pgrp-pipe, is no download and CI's build leaves it out). node's are pinned here, for the release the flake's
# nodejs is: nixpkgs builds node from source and pins no prebuilt archive. After a flake.lock update that moves nodejs,
# the dev shell's NODE_SHA256_* say so and tools' check fails until the sums below are those of the new release (from
# its SHASUMS256.txt, whose signature the release keys verify: https://github.com/nodejs/node#verifying-binaries).
{ bash, nodejs }:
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
    linux-x64 = "4f2b175a6d53a5c617a80dba2676238a0688cef28c6da4eba35c7d844e66fcfb";
  };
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
  NODE_SHA256_DARWIN_ARM64 = nodeSum "darwin-arm64";
  NODE_SHA256_LINUX_X64 = nodeSum "linux-x64";
}
