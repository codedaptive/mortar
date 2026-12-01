mod fixture;
mod fixture_new;
mod fixture_drop;
mod run;
mod write;
mod blob;
mod tree_names;
// Unix only: writes a /bin/sh formatter script with its exec bit (testkit's write_git_shim).
#[cfg(unix)]
mod formatter_script;
// Unix only: writes a /bin/sh hook script with its exec bit (testkit's write_git_shim).
#[cfg(unix)]
mod hook_script;
mod assert_snapshot_written;
// Unix only: releases FIFOs, which Windows does not have.
#[cfg(unix)]
mod fifo_hang_guard;
mod fixture_target;
// Unix only: runs a child behind a git shim script (testkit's write_git_path_shim).
#[cfg(unix)]
mod shim_child;
// Unix only: the child's half of shim_child, which needs a git shim script.
#[cfg(unix)]
mod write_child_outcome;
// Unix only: the child's half of shim_child, which needs a git shim script.
#[cfg(unix)]
mod child_repo;
mod run_with_input;

// Unix only: FIFOs, which Windows does not have.
#[cfg(unix)]
pub use fifo_hang_guard::fifo_hang_guard;
pub use fixture_target::fixture_target;
// Unix only: a git shim script (testkit's write_git_path_shim).
#[cfg(unix)]
pub use shim_child::shim_child;
// Unix only: the child's half of shim_child, which needs a git shim script.
#[cfg(unix)]
pub use write_child_outcome::write_child_outcome;
// Unix only: the child's half of shim_child, which needs a git shim script.
#[cfg(unix)]
pub use child_repo::child_repo;
pub use run_with_input::run_with_input;

// Unix only: a /bin/sh formatter script with its exec bit (testkit's write_git_shim).
#[cfg(unix)]
pub use formatter_script::formatter_script;
// Unix only: a /bin/sh hook script with its exec bit (testkit's write_git_shim).
#[cfg(unix)]
pub use hook_script::hook_script;
pub use assert_snapshot_written::assert_snapshot_written;

pub use fixture::Fixture;
pub use run::run;
pub use write::write;
pub use blob::blob;
pub use tree_names::tree_names;
