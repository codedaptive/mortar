//! The after_publish ZITs' git shims, unix only: each a `git` script in its own folder in the fixture repository's
//! .git that runs the real git, put first on a child's PATH.
//!
//! shims.rs is itself loaded by a path attribute, so each child names its file under shims/ in one.

#[path = "shims/after_publish_in_child.rs"]
mod after_publish_in_child;
#[path = "shims/child_git.rs"]
mod child_git;
#[path = "shims/in_child.rs"]
mod in_child;
#[path = "shims/runner.rs"]
mod runner;
#[path = "shims/shim_folder.rs"]
mod shim_folder;
#[path = "shims/traced_calls.rs"]
mod traced_calls;
#[path = "shims/tracer.rs"]
mod tracer;
#[path = "shims/write_outcome.rs"]
mod write_outcome;

pub use after_publish_in_child::after_publish_in_child;
pub use runner::runner;
pub use traced_calls::traced_calls;
pub use tracer::tracer;
