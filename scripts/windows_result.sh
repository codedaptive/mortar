#!/bin/sh
# windows_result.sh: reads what a Windows run brought back and says how it went. <out-dir> holds exits.txt, one line
# <step>=<exit code> per step the machine ran: the setup steps git_init, git_fetch, git_checkout and cargo_fetch, then
# cargo_test once the setup passed. Each step's output is beside it, in its name with - for _ (git-fetch.txt,
# cargo-test.txt). The machine writes them with Windows line endings, so each \r is stripped. It prints the exit
# code, the failing tests' names and where the output is.
# Usage: sh scripts/windows_result.sh <out-dir> <short> <host> [<name>]: <name> heads each message (default
# windows_run; the Linux run passes linux_run, since its machine writes the same files).
# Exit 0 when cargo test exited 0; 1 when it exited with any other code; 2 when the run was not made: a setup step
# exited non-zero, or no cargo test exit code came back.
set -u
dir=$1
short=$2
host=$3
name=${4:-windows_run}
# Messages go through printf '%s': sh's echo reads a Windows path's backslashes as escapes (\t as a tab).
if [ ! -f "$dir/exits.txt" ]; then
  printf '%s\n' "$name: $short on $host: no result came back (no exits.txt in $dir)"
  exit 2
fi
failed=$(tr -d '\r' < "$dir/exits.txt" | grep -E '^(git_init|git_fetch|git_checkout|cargo_fetch)=' | grep -v '=0$' |
  head -n 1)
if [ -n "$failed" ]; then
  step=${failed%%=*}
  file=$(printf '%s' "$step" | tr _ -).txt
  printf '%s\n' "$name: $short on $host: the run was not made ($step exited ${failed#*=}; output in $dir/$file)"
  exit 2
fi
code=$(sed -n 's/^cargo_test=//p' "$dir/exits.txt" | tr -d '\r')
# A whole number, with at most one leading minus: a Windows status such as -1073741819 is negative.
case "${code#-}" in
  "" | *[!0-9]*)
    printf '%s\n' "$name: $short on $host: no result came back (exits.txt holds no cargo test exit code)"
    exit 2
    ;;
esac
printf '%s\n' "$name: $short on $host: cargo test exit $code"
grep -a '^test .* FAILED' "$dir/cargo-test.txt" 2>/dev/null | tr -d '\r'
printf '%s\n' "$name: output in $dir"
[ "$code" = 0 ] && exit 0
exit 1
