#!/bin/sh
# accept_run.sh: one of make accept's last two steps, the Windows run or the Linux run at HEAD of the checkout it runs
# in (SPEC-platforms, "make accept"). It prints one line, `<run>: <Run> run green at the commit <commit>: <outcome>`,
# as the last line on stdout, and appends it to <report> when that file exists (it never makes a report that holds
# only this line). <run> is windows or linux. Outcomes:
#   PASS                     <run>_run.sh exited 0                                                    exit 0
#   FAIL (tests failed there: target/<run>-run/<short>/out/cargo-test.txt)
#                            <run>_run.sh exited 1                                                    exit 1
#   NOT RUN (<why>)          <run>_run.sh exited otherwise, or it was not run: the checkout holds     exit 3
#                            changes HEAD does not (the machine clones the commit, not the folder),
#                            or this is not a git checkout
# Usage, from the checkout's top: sh scripts/accept_run.sh <report> <windows|linux>
# RUN_STUB, when set, is the command run with the commit as its one argument, split on spaces (the script test sets
# a stub); unset, it is sh scripts/<run>_run.sh.
set -u
report=$1
run=$2
here=$(dirname "$0")
case "$run" in
  windows) label="windows: Windows run" ;;
  linux) label="linux: Linux run" ;;
  *) printf '%s\n' "accept_run: the run is windows or linux, not '$run'"; exit 2 ;;
esac

# say COMMIT OUTCOME EXIT: prints the line, appends it to an existing report, and exits.
say() {
  line="$label green at the commit $1: $2"
  if [ -f "$report" ]; then printf '%s\n' "$line" >> "$report"; fi
  printf '%s\n' "$line"
  exit "$3"
}

commit=$(git rev-parse --verify --quiet HEAD 2>/dev/null) || say "not known" "NOT RUN (not run in a git checkout with a commit)" 3
# A sparse jj folder shows the files it does not hold as deleted to git, so jj answers there, for the files it holds.
# Elsewhere git status answers, untracked files included, as the drive's commit line counts them.
if [ -d .jj ] && command -v jj >/dev/null 2>&1; then
  changes=$(jj diff --summary -r @) || changes="jj diff failed"
else
  changes=$(git status --porcelain) || changes="git status failed"
fi
[ -z "$changes" ] ||
  say "$commit" "NOT RUN (the checkout holds changes HEAD does not: the machine clones the commit, not the folder)" 3

rc=0
if [ -n "${RUN_STUB:-}" ]; then
  $RUN_STUB "$commit" || rc=$?
else
  sh "$here/${run}_run.sh" "$commit" || rc=$?
fi
short=$(printf '%s' "$commit" | cut -c1-12)
case "$rc" in
  0) say "$commit" "PASS" 0 ;;
  1) say "$commit" "FAIL (tests failed there: target/$run-run/$short/out/cargo-test.txt)" 1 ;;
  *) say "$commit" "NOT RUN (the run could not be made; ${run}_run.sh said why above)" 3 ;;
esac
