#!/bin/sh
# windows_suite.sh: prints the one cargo command the Windows run runs at a commit: the unit and integration groups,
# that is every crate's library and binaries, and each test target in a crate's tests/ except `validation`, drawn as
# scripts/test_one.sh draws them (crates/<c>/tests/<t>.rs and crates/<c>/tests/<t>/main.rs), sorted, each name once.
# It reads the commit's tree, not the working tree, since the machine clones the commit.
# Usage: sh scripts/windows_suite.sh <repo> <commit>
# Exit 0 with the line printed; 2 when the commit cannot be read in <repo>.
set -u
repo=$1
sha=$(git -C "$repo" rev-parse --verify --quiet "$2^{commit}") || exit 2
files=$(git -C "$repo" ls-tree -r --name-only "$sha" crates) || exit 2
targets=$(printf '%s\n' "$files" \
  | sed -n -e 's|^crates/[^/]*/tests/\([^/]*\)\.rs$|\1|p' -e 's|^crates/[^/]*/tests/\([^/]*\)/main\.rs$|\1|p' \
  | grep -v '^validation$' | LC_ALL=C sort -u | sed 's/^/--test /' | tr '\n' ' ')
printf '%s\n' "cargo test --workspace --locked --lib --bins ${targets}--no-fail-fast"
