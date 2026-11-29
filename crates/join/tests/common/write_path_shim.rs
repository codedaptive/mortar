//! Writes a shim named `git` into a directory meant to go first on a test child's PATH.

use super::real_git;
use std::path::{Path, PathBuf};

/// Creates `dir` and writes `dir/git`: a POSIX sh prelude, then `body`. Returns `dir`.
///
/// The prelude sets `REAL_GIT` to the real git's absolute path, and `$sub` and `$after` to the
/// subcommand and the token after it, skipping leading options (`-C <dir>` and `-c <k=v>` take two
/// tokens, any other `-...` one), so the shim works under `git -C <dir> <sub>` and `git -c k=v <sub>`.
/// Both are empty when there is no subcommand. The body must call real git as `"$REAL_GIT"`, never
/// bare `git`, which would find this shim again and loop; a typical body ends `exec "$REAL_GIT" "$@"`.
pub fn write_path_shim(dir: &Path, body: &str) -> PathBuf {
    let real = real_git();
    let real = real.to_str().unwrap_or_else(|| panic!("real git path is not UTF-8: {}", real.display()));
    assert!(!real.contains('\''), "real git path holds a single quote: {real}");
    let script = format!("#!/bin/sh\nset -eu\nREAL_GIT='{real}'\n{PRELUDE}{body}");
    std::fs::create_dir_all(dir).unwrap_or_else(|error| panic!("create {}: {error}", dir.display()));
    let shim = dir.join("git");
    testkit::write_git_shim(&shim, script.as_bytes())
        .unwrap_or_else(|error| panic!("write {}: {error}", shim.display()));
    dir.to_path_buf()
}

// Walks "$@" without shifting it, so the body still sees every argument.
const PRELUDE: &str = r#"sub=''
after=''
shim_skip=0
shim_found=0
for shim_arg in "$@"; do
  if [ "$shim_found" = 1 ]; then after=$shim_arg; break; fi
  if [ "$shim_skip" = 1 ]; then shim_skip=0; continue; fi
  case "$shim_arg" in
    -C|-c) shim_skip=1 ;;
    -*) ;;
    *) sub=$shim_arg; shim_found=1 ;;
  esac
done
"#;
