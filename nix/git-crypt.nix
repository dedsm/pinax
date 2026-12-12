# git-crypt as pinax uses it: the package wraps it in, the tests run it. Patched: 0.8.0's `smudge` and `diff` print
# nothing for a plaintext file shorter than git-crypt's 22-byte header, which hides such a file's staged change from
# the commit gate and from `git diff --quiet` (see the patch).
{ git-crypt }:
git-crypt.overrideAttrs (old: {
  patches = (old.patches or [ ]) ++ [ ./git-crypt-short-files.patch ];
})
