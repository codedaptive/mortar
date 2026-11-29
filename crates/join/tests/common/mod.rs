//! Shared support for join's integration tests: real git on PATH, PATH shims and repository identity.
// Each test target uses only some of these helpers, so the rest would warn as unused there.
#![allow(dead_code, unused_imports)]

mod git_committer;
mod path_with;
mod real_git;
mod replay_fallback_shim;
mod set_repo_identity;
mod write_path_shim;

pub use git_committer::git_committer;
pub use path_with::path_with;
pub use real_git::real_git;
pub use replay_fallback_shim::REPLAY_FALLBACK_SHIM;
pub use set_repo_identity::set_repo_identity;
pub use write_path_shim::write_path_shim;
