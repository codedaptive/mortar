//! Shared libtest subprocess selection; tests/support.rs, tests/kill_gate.rs, tests/path_kill_shim.rs,
//! tests/path_first_call_kill_shim.rs and tests/raw_git.rs each launch a real ignored worker through it.

use std::io;
use std::process::Command;

/// Builds a child of the current test executable, selecting exactly one ignored entry point.
/// Sets `TESTKIT_REAL_GIT` to this process's `real_git()`, so `real_git()` in the child finds the
/// same git whatever PATH the caller gives it; a caller that `env_clear()`s the command afterwards
/// must set it again. Callers supply the rest of the environment and inspect the outcome; no
/// process-global state changes.
pub fn test_child(entry_point: &str) -> io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command.args(["--exact", entry_point, "--ignored", "--nocapture"]);
    command.env("TESTKIT_REAL_GIT", crate::real_git());
    Ok(command)
}
