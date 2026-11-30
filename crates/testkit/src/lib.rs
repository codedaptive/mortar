//! Shared test-only repository and child-process support.
//! Consumers use this crate only through dev-dependencies; no production crate is linked here.

mod kill_point;
mod path_with_first;
mod raw_git;
mod read_git_path_verb_kill_count;
mod raw_git_opts;
mod raw_git_output;
mod real_git;
mod run_with_kill_gate;
mod test_child;
mod write_git_kill_shim;
mod write_git_path_first_call_kill_shim;
mod write_git_path_kill_shim;
mod write_git_path_shim;
mod write_git_path_verb_kill_shim;
mod test_repo;
mod test_repo_close;
mod test_repo_new;
mod write_git_shim;

pub use kill_point::KillPoint;
pub use path_with_first::path_with_first;
pub use raw_git::raw_git;
pub use read_git_path_verb_kill_count::read_git_path_verb_kill_count;
pub use raw_git_opts::RawGitOpts;
pub use raw_git_output::raw_git_output;
pub use real_git::real_git;
pub use run_with_kill_gate::run_with_kill_gate;
pub use test_child::test_child;
pub use write_git_kill_shim::write_git_kill_shim;
pub use write_git_path_first_call_kill_shim::write_git_path_first_call_kill_shim;
pub use write_git_path_kill_shim::write_git_path_kill_shim;
pub use write_git_path_shim::write_git_path_shim;
pub use write_git_path_verb_kill_shim::write_git_path_verb_kill_shim;
pub use test_repo::TestRepo;
pub use write_git_shim::write_git_shim;
