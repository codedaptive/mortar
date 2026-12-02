#!/bin/sh
# windows_run_tests.sh: checks what the Windows run decides without the machine: the suite line windows_suite.sh draws
# from a commit, how windows_result.sh reads what came back, and the line and exit code accept_run.sh gives for
# each outcome of the run (the run replaced by a stub through RUN_STUB). Everything runs on a throwaway git
# repository and folders under TMPDIR, removed at the end; no ssh, no push, no cargo.
# Run from the repository root (make script-test). Exit 0 when every case passes, 1 otherwise.
set -u
here=$(cd "$(dirname "$0")" && pwd)
fails=0
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1
unset GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_AUTHOR_DATE GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL GIT_COMMITTER_DATE
t=$(mktemp -d "${TMPDIR:-/tmp}/windows-run-tests.XXXXXX") || exit 1
repo=$t/repo

ok() { echo "ok    $1"; }
fail() { echo "FAIL  $1: $2"; fails=$((fails + 1)); }
commit() { git -C "$repo" add -A && git -C "$repo" -c user.name=t -c user.email=t@example.invalid commit -q -m "$1"; }
put() { mkdir -p "$(dirname "$repo/$1")" && : > "$repo/$1"; }

git init -q "$repo"
put crates/a/src/lib.rs
commit "no test targets"
git -C "$repo" tag bare
for f in crates/a/tests/x.rs crates/a/tests/validation/main.rs crates/b/tests/y/main.rs crates/b/tests/y/helper.rs \
  crates/b/tests/x.rs; do put "$f"; done
commit "test targets"

# check_suite NAME COMMIT EXIT OUTPUT: windows_suite.sh exits EXIT and prints exactly OUTPUT.
check_suite() {
  out=$(sh "$here/windows_suite.sh" "$repo" "$2" 2>/dev/null); rc=$?
  if [ "$rc" = "$3" ] && [ "$out" = "$4" ]; then ok "$1"; else fail "$1" "exit $rc (want $3), output: $out (want: $4)"; fi
}
put crates/c/tests/z.rs
check_suite "suite names each target once, validation left out" HEAD 0 \
  "cargo test --workspace --locked --lib --bins --test x --test y --no-fail-fast"
check_suite "suite with no test targets names none" bare 0 "cargo test --workspace --locked --lib --bins --no-fail-fast"
check_suite "suite of a commit that cannot be read" no-such-commit 2 ""
rm "$repo/crates/c/tests/z.rs"

# check_result NAME EXITS CARGO_TEST EXIT TEXT: with exits.txt holding EXITS (none when EXITS is -) and cargo-test.txt
# holding CARGO_TEST, windows_result.sh exits EXIT, prints TEXT and prints no carriage return.
cr=$(printf '\r')
n=0
check_result() {
  n=$((n + 1)); d=$t/out-$n
  mkdir -p "$d"
  [ "$2" = - ] || printf '%b' "$2" > "$d/exits.txt"
  printf '%b' "$3" > "$d/cargo-test.txt"
  out=$(sh "$here/windows_result.sh" "$d" abc123def456 host 2>&1); rc=$?
  case "$out" in *"$cr"*) fail "$1" "output holds a carriage return: $out"; return ;; esac
  if [ "$rc" = "$4" ] && printf '%s\n' "$out" | grep -Fq -- "$5"; then ok "$1"
  else fail "$1" "exit $rc (want $4), output: $out (want: $5)"; fi
}
check_result "result 0 with a Windows line ending passes" 'cargo_test=0\r\n' '' 0 \
  "windows_run: abc123def456 on host: cargo test exit 0"
check_result "result 101 fails and names the failing test" 'cargo_test=101\r\n' 'test a::b ... ok\r\ntest a::b ... FAILED\r\n' 1 \
  "test a::b ... FAILED"
check_result "result negative Windows status fails" 'cargo_test=-1073741819\r\n' '' 1 \
  "windows_run: abc123def456 on host: cargo test exit -1073741819"
check_result "result with no exits.txt was not made" - '' 2 \
  "windows_run: abc123def456 on host: no result came back"
check_result "result with an empty code was not made" 'cargo_test=\r\n' '' 2 \
  "windows_run: abc123def456 on host: no result came back (exits.txt holds no cargo test exit code)"
check_result "result with a code that is no number was not made" 'cargo_test=abc\r\n' '' 2 \
  "windows_run: abc123def456 on host: no result came back (exits.txt holds no cargo test exit code)"
check_result "result with a failed git fetch was not made" 'git_init=0\r\ngit_fetch=128\r\n' '' 2 \
  "windows_run: abc123def456 on host: the run was not made (git_fetch exited 128; output in"
check_result "result with a failed cargo fetch was not made" \
  'git_init=0\r\ngit_fetch=0\r\ngit_checkout=0\r\ncargo_fetch=101\r\n' '' 2 \
  "windows_run: abc123def456 on host: the run was not made (cargo_fetch exited 101; output in"
check_result "result 101 after a clean setup fails" \
  'git_init=0\r\ngit_fetch=0\r\ngit_checkout=0\r\ncargo_fetch=0\r\ncargo_test=101\r\n' '' 1 \
  "windows_run: abc123def456 on host: cargo test exit 101"

# check_accept NAME STUB_EXIT EXIT LINE CALLED REPORT [RUN]: in the repository, with the stub run exiting STUB_EXIT,
# accept_run.sh for RUN (default windows) exits EXIT and prints LINE last; the stub was called when CALLED is yes; with REPORT yes the
# report exists beforehand and ends with LINE afterwards, with REPORT no it is still absent.
printf '%s\n' ': > "$STUB_MARK"; exit "$STUB_EXIT"' > "$t/stub.sh"
check_accept() {
  report=$t/report.txt mark=$t/called
  rm -f "$report" "$mark"
  [ "$6" = no ] || printf 'head\n' > "$report"
  out=$(cd "$repo" && STUB_MARK=$mark STUB_EXIT=$2 RUN_STUB="sh $t/stub.sh" sh "$here/accept_run.sh" "$report" "${7:-windows}" 2>&1)
  rc=$?
  called=no; [ -f "$mark" ] && called=yes
  if [ "$6" = yes ]; then got=$(tail -n 1 "$report"); else got=no; [ -f "$report" ] && got=yes; fi
  want=$4; [ "$6" = no ] && want=no
  if [ "$rc" = "$3" ] && [ "$(printf '%s\n' "$out" | tail -n 1)" = "$4" ] && [ "$called" = "$5" ] && [ "$got" = "$want" ]
  then ok "$1"
  else fail "$1" "exit $rc (want $3), stub called $called (want $5), report $got (want $want), output: $out (want last: $4)"; fi
}
sha=$(git -C "$repo" rev-parse HEAD)
short=$(printf '%s' "$sha" | cut -c1-12)
prefix="windows: Windows run green at the commit $sha"
check_accept "accept passes on a green run" 0 0 "$prefix: PASS" yes yes
check_accept "accept fails when tests fail there" 1 1 \
  "$prefix: FAIL (tests failed there: target/windows-run/$short/out/cargo-test.txt)" yes yes
check_accept "the accept line is NOT RUN when the run is not made" 2 3 \
  "$prefix: NOT RUN (the run could not be made; windows_run.sh said why above)" yes yes
check_accept "accept makes no report that is missing" 0 0 "$prefix: PASS" yes no
linux="linux: Linux run green at the commit $sha"
check_accept "the Linux line passes on a green run" 0 0 "$linux: PASS" yes yes linux
check_accept "the Linux line fails when tests fail there" 1 1 \
  "$linux: FAIL (tests failed there: target/linux-run/$short/out/cargo-test.txt)" yes yes linux
check_accept "the Linux line is NOT RUN when the run is not made" 2 3 \
  "$linux: NOT RUN (the run could not be made; linux_run.sh said why above)" yes yes linux
put stray.txt
check_accept "accept does not run a checkout with changes" 0 3 \
  "$prefix: NOT RUN (the checkout holds changes HEAD does not: the machine clones the commit, not the folder)" no yes

rm -r "$t"
[ "$fails" = 0 ] && echo "windows_run_tests: all passed" || { echo "windows_run_tests: $fails failed"; exit 1; }
