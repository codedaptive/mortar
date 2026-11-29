//! Passes TESTKIT_REAL_GIT on to `command`, whose environment is cleared, when this process has it; it adds nothing
//! when the variable is unset.
use std::process::Command;

pub fn pass_testkit_real_git(command: &mut Command) {
    if let Some(real_git) = std::env::var_os("TESTKIT_REAL_GIT") {
        command.env("TESTKIT_REAL_GIT", real_git);
    }
}
