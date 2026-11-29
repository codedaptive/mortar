//! Shared support for join's integration tests: the replay-tracing shim body and git's own committer identity.
// Each test target uses only some of these helpers, so the rest would warn as unused there.
#![allow(dead_code, unused_imports)]

mod git_committer;
mod replay_fallback_shim;

pub use git_committer::git_committer;
pub use replay_fallback_shim::REPLAY_FALLBACK_SHIM;
