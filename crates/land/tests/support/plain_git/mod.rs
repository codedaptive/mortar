//! Plain git for the ZIT fixtures of after_publish_zit, landing_zit, publish_zit and commit_files_zit, each target
//! including this folder as its `plain_git` module: git run as a program through std::process::Command, never through
//! gitio, with config isolated and a fixed identity and date, so every object a fixture makes is the same on every
//! run. set_identity writes the same identity into the repository's config for land's own commits; a
//! GIT_AUTHOR_* or GIT_COMMITTER_* variable in the test's environment overrides it there.

mod commit;
mod git_env;
mod oid_out;
mod plain;
mod set_identity;
mod tree;

pub use commit::commit;
pub use git_env::git_env;
pub use plain::plain;
pub use set_identity::set_identity;
pub use tree::tree;
