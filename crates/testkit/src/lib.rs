//! Shared test-only repository and child-process support.
//! Consumers use this crate only through dev-dependencies; no production crate is linked here.
//! The git shims and the kill gate are Unix only: each shim is a #!/bin/sh script that must run as
//! `git`, which Windows cannot do (it runs only an executable git.exe), and the kill gate reads a
//! Unix signal.

mod kill_point;
mod path_with_first;
mod raw_git;
mod read_git_path_verb_kill_count;
mod raw_git_opts;
mod raw_git_output;
mod real_git;
#[cfg(unix)]
mod run_with_kill_gate;
mod strip_verbatim_prefix;
#[cfg(test)]
mod strip_verbatim_prefix_tests;
mod test_child;
#[cfg(unix)]
mod write_git_path_first_call_kill_shim;
#[cfg(unix)]
mod write_git_path_kill_shim;
#[cfg(unix)]
mod write_git_path_shim;
#[cfg(unix)]
mod write_git_path_verb_kill_shim;
mod test_repo;
mod test_repo_close;
mod test_repo_new;
#[cfg(unix)]
mod write_git_shim;

pub use kill_point::KillPoint;
pub use path_with_first::path_with_first;
pub use raw_git::raw_git;
pub use read_git_path_verb_kill_count::read_git_path_verb_kill_count;
pub use raw_git_opts::RawGitOpts;
pub use raw_git_output::raw_git_output;
pub use real_git::real_git;
#[cfg(unix)]
pub use run_with_kill_gate::run_with_kill_gate;
pub use strip_verbatim_prefix::strip_verbatim_prefix;
pub use test_child::test_child;
#[cfg(unix)]
pub use write_git_path_first_call_kill_shim::write_git_path_first_call_kill_shim;
#[cfg(unix)]
pub use write_git_path_kill_shim::write_git_path_kill_shim;
#[cfg(unix)]
pub use write_git_path_shim::write_git_path_shim;
#[cfg(unix)]
pub use write_git_path_verb_kill_shim::write_git_path_verb_kill_shim;
pub use test_repo::TestRepo;
#[cfg(unix)]
pub use write_git_shim::write_git_shim;
