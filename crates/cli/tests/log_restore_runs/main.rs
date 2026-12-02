//! log, restore and the Git version floor through the built ccwuji binary, against throwaway repositories
//! with real Git.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod run_log_tests;
mod run_restore_tests;
mod run_restore_repeat_tests;
// The rename tests share this declared integration target.
#[cfg(unix)]
#[path = "../rename_runs/mod.rs"]
mod rename_runs;
// A git shim script: every test runs ccwuji under testkit's #!/bin/sh git shim as `git`.
#[cfg(unix)]
mod run_git_floor_tests;
