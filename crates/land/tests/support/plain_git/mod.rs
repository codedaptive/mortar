//! Plain git for the ZIT fixtures of after_publish_zit, landing_zit, publish_zit, commit_files_zit, evidence_zit and
//! guard_zit, each target including this folder as its `plain_git` module: git run through testkit::raw_git, never through
//! gitio, with a fixed identity and date, so every object a fixture makes is the same on every run. set_identity turns
//! commit signing off in the repository's config for land's own commits, which take TestRepo's configured identity
//! unless their environment names one.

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
