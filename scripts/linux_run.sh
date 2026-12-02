#!/bin/sh
# linux_run.sh: Wuji's unit and integration groups run for real on Linux, in the WSL distro of the Windows machine,
# from this Mac (SPEC-platforms, "The Linux run"). Usage: sh scripts/linux_run.sh [<commit>] (default develop).
# Below, <short> is the commit's first 12 hex digits.
#
# The same run as scripts/windows_run.sh, which says how the commit reaches the machine (pushed to origin as the
# throwaway branch ci/<short>, deleted after the run), with these differences. From the ssh login every step runs in
# Linux through `wsl -d <distro> --`, with the POSIX shell. The commit is cloned into ~/wuji-ci/<short>/ in the
# distro's own file system, never under /mnt/c, whose Windows file semantics would not prove Linux; cargo's home is
# inside that folder. The steps travel to the distro and the output comes back as base64 text, which passes the
# Windows ssh login's shell unchanged. The output lands in target/linux-run/<short>/out/, the folder in the distro is
# deleted, and scripts/windows_result.sh reads the result, since the steps write the same files.
#
# Exit 0 when the suite passes; 1 when a test fails there; 2 when the run could not be made (no machine, no distro,
# no push, a setup step there failed, or no cargo test exit code came back).
# Settings: WINDOWS_HOST (default gammaAI), WSL_DISTRO (default Ubuntu-24.04), WUJI_REPO (default this checkout).
set -eu

here=$(dirname "$0")
host=${WINDOWS_HOST:-gammaAI}
distro=${WSL_DISTRO:-Ubuntu-24.04}
repo=${WUJI_REPO:-$(git rev-parse --show-toplevel)}
sha=$(git -C "$repo" rev-parse --verify "${1:-develop}^{commit}") || exit 2
short=$(printf '%s' "$sha" | cut -c1-12)
url=$(git -C "$repo" remote get-url origin) || exit 2
ref="refs/heads/ci/$short"
suite=$(sh "$here/windows_suite.sh" "$repo" "$sha") || {
  printf '%s\n' "linux_run: could not draw the suite line for $short (scripts/windows_suite.sh failed)"
  exit 2
}
ssh_opts="-o BatchMode=yes -o ConnectTimeout=20 -o ServerAliveInterval=30 -o ServerAliveCountMax=4"
# in_distro COMMAND: runs one POSIX shell command line in the distro, through the machine's ssh login. --exec hands
# sh its arguments as they are; without it wsl joins them into one line for the distro's login shell. COMMAND holds
# no single quote: the login's shell (PowerShell) reads the single-quoted text as it is.
in_distro() { ssh $ssh_opts "$host" "wsl -d $distro --exec sh -c '$1'"; }
out="$repo/target/linux-run/$short"

# The push and the delete need the user's GitHub login, as in windows_run.sh.
origin_git() { env -u GIT_CONFIG_GLOBAL -u GIT_CONFIG_NOSYSTEM git "$@"; }
stage=$(mktemp -d)
trap 'origin_git -C "$stage/push.git" push -q "$url" ":$ref" || echo "linux_run: could not delete $ref on origin"; rm -rf "$stage"' EXIT
objects=$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir)/objects
git init -q --bare "$stage/push.git"
printf '%s\n' "$objects" > "$stage/push.git/objects/info/alternates"
origin_git -C "$stage/push.git" push -q "$url" "$sha:$ref" || exit 2

# The steps in the distro. Each writes out/<step>.txt (its name with - for _) and appends <step>=<exit code> to
# out/exits.txt; the first setup step that fails ends the script with exit 0, so the output still comes back. Every
# step runs with the Makefile's git isolation (no global or system config, no identity variables); only git fetch and
# cargo fetch, which need the distro's GitHub login, run without the two config variables.
cat > "$stage/run.sh" <<EOF
set -u
d=\$HOME/wuji-ci/$short
mkdir -p "\$d/out" "\$d/src"
: > "\$d/out/exits.txt"
export CARGO_HOME="\$d/cargo-home"
export RUSTUP_HOME="\${RUSTUP_HOME:-\$HOME/.rustup}"
export PATH="\$HOME/.cargo/bin:\$PATH"
export CARGO_NET_GIT_FETCH_WITH_CLI=true
unset GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_AUTHOR_DATE GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL GIT_COMMITTER_DATE
isolated() { export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1; }
login() { unset GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM; }
step() {
  name=\$1
  shift
  file=\$(printf '%s' "\$name" | tr _ -).txt
  "\$@" > "\$d/out/\$file" 2>&1
  code=\$?
  printf '%s\n' "\$name=\$code" >> "\$d/out/exits.txt"
  [ "\$code" = 0 ] || exit 0
}
cd "\$d/src"
isolated
step git_init git init -q
login
step git_fetch git fetch -q $url $ref
isolated
step git_checkout git checkout -q $sha
login
step cargo_fetch cargo fetch --locked
isolated
step cargo_test sh -c '$suite'
EOF

rc=0
script=$(base64 < "$stage/run.sh" | tr -d '\n')
in_distro "printf %s $script | base64 -d > /tmp/wuji-run-$short.sh && sh /tmp/wuji-run-$short.sh" || rc=2
rm -rf "$out"
mkdir -p "$out"
in_distro "cd \$HOME/wuji-ci/$short && tar -c -f - out | base64" > "$stage/out.b64" || rc=2
# PowerShell ends each line it passes on with \r\n; base64 wants the text alone.
tr -d '\r' < "$stage/out.b64" | base64 -D | tar -x -f - -C "$out" || rc=2
in_distro "rm -rf \$HOME/wuji-ci/$short /tmp/wuji-run-$short.sh" ||
  printf '%s\n' "linux_run: could not remove ~/wuji-ci/$short in $distro on $host"

# A run that could not be made (2) outranks what came back; else the result's own code.
result=0
sh "$here/windows_result.sh" "$out/out" "$short" "$host/$distro" linux_run || result=$?
[ "$rc" = 0 ] || exit "$rc"
exit "$result"
