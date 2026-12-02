//! read_path_facts: Reads the PATH half of install's facts: the first `ccwuji` on PATH, and where `~/.local/bin`
//! is on it. Reads files, never runs them.
//! No sibling test: it touches the disk; the install integration tests in install/integration/ cover it (placement:
//! a `ccwuji` under a fake prefix on PATH, `~/.local/bin` on PATH or not).

use std::fs;
use std::path::Path;

use crate::path::{file_has_marker, first_on_path, is_this_build, path_entries, WUJI_MARKER};

use super::{dir_position, InstallEnv, InstallPaths, PathFacts};

/// The PATH facts for `env`: the first `ccwuji` over `env.path` (empty and relative entries under `env.cwd`), as
/// PATH names it with whether it is this Wuji build (is_this_build against `env.exe`; false when the binary's path
/// is unknown); and the index of the first entry equal to `paths.bin_dir`, ignoring case on Windows, whose folder
/// names ignore case.
pub fn read_path_facts(env: &InstallEnv, paths: &InstallPaths) -> PathFacts {
    let path = env.path.as_deref();
    let this_build = |candidate: &Path| {
        env.exe.as_ref().is_some_and(|exe| {
            is_this_build(candidate, exe, &|p| fs::canonicalize(p).ok(), &|p| file_has_marker(p, &WUJI_MARKER))
        })
    };
    PathFacts {
        first_ccwuji: first_on_path("ccwuji", path, &env.cwd).map(|found| {
            let is = this_build(&found);
            (found, is)
        }),
        bin_at: dir_position(&paths.bin_dir, &path_entries(path, &env.cwd), cfg!(windows)),
    }
}
