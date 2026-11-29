//! stdout_ok: the stdout of a git child that succeeded; it panics with the child's stderr otherwise.
use std::process::Output;

pub fn stdout_ok(output: Output) -> Vec<u8> {
    assert!(output.status.success(), "git failed ({}): {}", output.status, String::from_utf8_lossy(&output.stderr));
    output.stdout
}
