#!/bin/sh
# windows_run.sh: Mortar's unit and integration groups run for real on the Windows machine, from this Mac.
# Usage: sh scripts/windows_run.sh [<commit>] (default develop). Below, <short> is the commit's first 12 hex digits.
#
# The machine clones from GitHub: the commit is pushed to origin as a throwaway branch, ci/<short>, so a commit on no
# branch (a request's) can be tested too; the branch is deleted after the run, also when the run fails. The machine
# fetches the commit into <home>\wuji-ci\<short>\, under the home of the user ssh logs in as, and cargo fetches
# ccvcslib at the tag Cargo.toml names (Cargo.lock pins its commit), through the git CLI. There it runs the suite
# scripts/windows_suite.sh prints (not validation, which runs on the Mac only), with the git isolation the Makefile
# gives every test. It brings back each step's output and exit code into target/windows-run/<short>/out/, prints the
# failing test names (scripts/windows_result.sh), and deletes the folder on the machine. Nothing else there is
# touched: cargo's home is inside the folder.
#
# Exit 0 when the suite passes; 1 when a test fails there; 2 when the run could not be made (no machine, no push, a
# setup step on the machine failed, or no cargo test exit code came back).
# Settings: WINDOWS_HOST (default gammaAI), MORTAR_REPO (default this checkout).
set -eu

here=$(dirname "$0")
host=${WINDOWS_HOST:-gammaAI}
repo=${MORTAR_REPO:-$(git rev-parse --show-toplevel)}
sha=$(git -C "$repo" rev-parse --verify "${1:-develop}^{commit}") || exit 2
short=$(printf '%s' "$sha" | cut -c1-12)
url=$(git -C "$repo" remote get-url origin) || exit 2
ref="refs/heads/ci/$short"
suite=$(sh "$here/windows_suite.sh" "$repo" "$sha") || {
  printf '%s\n' "windows_run: could not draw the suite line for $short (scripts/windows_suite.sh failed)"
  exit 2
}
# A machine that does not answer in 20 s, or stops answering for 2 minutes, ends the run with exit 2 rather than
# hanging.
ssh_opts="-o BatchMode=yes -o ConnectTimeout=20 -o ServerAliveInterval=30 -o ServerAliveCountMax=4"
# The folder goes under the home of the user ssh logs in as, which the machine names, so no user name is written here.
home=$(ssh $ssh_opts "$host" 'Write-Output $env:USERPROFILE' | tr -d '\r') || exit 2
[ -n "$home" ] || { printf '%s\n' "windows_run: $host named no home folder (its USERPROFILE is empty)"; exit 2; }
remote="$home\\wuji-ci\\$short"
out="$repo/target/windows-run/$short"

# The push and the delete talk to GitHub, whose login (a credential helper) lives in the user's global git config.
# make exports GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1 for the tests (Makefile), so these two git calls
# run without them.
origin_git() { env -u GIT_CONFIG_GLOBAL -u GIT_CONFIG_NOSYSTEM git "$@"; }

# Pushed from a throwaway bare repository that borrows this one's objects (alternates), so the push and the delete
# write nothing in the shared repository: no ref, no object, nothing a jj folder on it would import.
stage=$(mktemp -d)
trap 'origin_git -C "$stage/push.git" push -q "$url" ":$ref" || echo "windows_run: could not delete $ref on origin"; rm -rf "$stage"' EXIT
objects=$(git -C "$repo" rev-parse --path-format=absolute --git-common-dir)/objects
git init -q --bare "$stage/push.git"
printf '%s\n' "$objects" > "$stage/push.git/objects/info/alternates"
origin_git -C "$stage/push.git" push -q "$url" "$sha:$ref" || exit 2

# The steps on the machine, in PowerShell 5.1. Each runs through cmd /c, which does the redirection PowerShell 5.1
# would write as UTF-16, into out\<step>.txt (its name with - for _), and appends <step>=<exit code> to out\exits.txt.
# The first setup step that fails ends the script with exit 0, so ssh succeeds, out\ still comes back and
# windows_result.sh reports the run as not made. Every step runs with the git isolation of the Makefile (an empty
# global config, since Windows has no /dev/null; no system config, where git for Windows' installer sets
# core.autocrlf; no identity variables), so the checkout's line endings are the commit's own. Only the two steps that
# need the machine's GitHub login, which lives in its global git config, run without the two config variables: git
# fetch from GitHub, and cargo fetch, whose git CLI fetches ccvcslib. The suite builds from what cargo fetched.
cat > "$stage/run.ps1" <<EOF
\$ErrorActionPreference = 'Continue'
Set-Location '$remote'
New-Item -ItemType Directory -Force -Path out, src | Out-Null
New-Item -ItemType File -Force -Path out\\exits.txt, empty.gitconfig | Out-Null
\$env:CARGO_HOME = '$remote\\cargo-home'
\$env:RUSTUP_HOME = "\$env:USERPROFILE\\.rustup"
\$env:CARGO_NET_GIT_FETCH_WITH_CLI = 'true'
Remove-Item Env:GIT_AUTHOR_NAME, Env:GIT_AUTHOR_EMAIL, Env:GIT_AUTHOR_DATE -ErrorAction SilentlyContinue
Remove-Item Env:GIT_COMMITTER_NAME, Env:GIT_COMMITTER_EMAIL, Env:GIT_COMMITTER_DATE -ErrorAction SilentlyContinue
function Isolated {
  \$env:GIT_CONFIG_GLOBAL = '$remote\\empty.gitconfig'
  \$env:GIT_CONFIG_NOSYSTEM = '1'
}
function Login { Remove-Item Env:GIT_CONFIG_GLOBAL, Env:GIT_CONFIG_NOSYSTEM -ErrorAction SilentlyContinue }
function Step(\$name, \$command) {
  cmd /c "\$command > ..\\out\\\$(\$name -replace '_', '-').txt 2>&1"
  \$code = \$LASTEXITCODE
  Add-Content -Encoding ascii -Path ..\\out\\exits.txt -Value "\$name=\$code"
  if (\$code -ne 0) { exit 0 }
}
Set-Location src
Isolated
Step git_init 'git init -q'
Login
Step git_fetch 'git fetch -q $url $ref'
Isolated
Step git_checkout 'git checkout -q $sha'
Login
Step cargo_fetch 'cargo fetch --locked'
Isolated
Step cargo_test '$suite'
EOF

# Ship the steps, run, fetch, delete. Once the machine's folder is made it goes even when a step fails: a failed
# upload skips the run, not the removal.
ssh $ssh_opts "$host" "New-Item -ItemType Directory -Force -Path '$remote' | Out-Null" || exit 2
rc=0
COPYFILE_DISABLE=1 tar -c -f - -C "$stage" run.ps1 | ssh $ssh_opts "$host" "tar -x -f - -C '$remote'" || rc=2
if [ "$rc" = 0 ]; then
  ssh $ssh_opts "$host" "powershell -NoProfile -ExecutionPolicy Bypass -File '$remote\\run.ps1'" || rc=2
fi
rm -rf "$out"
mkdir -p "$out"
ssh $ssh_opts "$host" "tar -c -f - -C '$remote' out" | tar -x -f - -C "$out" || rc=2
# Messages go through printf '%s': sh's echo reads a Windows path's backslashes as escapes (\t as a tab).
ssh $ssh_opts "$host" "Remove-Item -Recurse -Force '$remote'" ||
  printf '%s\n' "windows_run: could not remove $remote on $host"

# A run that could not be made (2) outranks what came back; else the result's own code.
result=0
sh "$here/windows_result.sh" "$out/out" "$short" "$host" || result=$?
[ "$rc" = 0 ] || exit "$rc"
exit "$result"
