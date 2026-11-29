//! Shared libtest subprocess selection; tests/support.rs, tests/kill_gate.rs and
//! tests/path_kill_shim.rs each launch a real ignored worker through it.

use std::io;
use std::process::Command;

/// Builds a child of the current test executable, selecting exactly one ignored entry point.
/// Callers supply their own environment and inspect the outcome; no process-global state changes.
pub fn test_child(entry_point: &str) -> io::Result<Command> {
    let mut command = Command::new(std::env::current_exe()?);
    command.args(["--exact", entry_point, "--ignored", "--nocapture"]);
    Ok(command)
}
