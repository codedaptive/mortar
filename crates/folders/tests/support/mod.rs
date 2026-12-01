mod fixture;
mod fixture_new;
mod run_output;
mod run;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
mod shim_child;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
mod git_words;
// Unix only: a git shim script (an exec bit); its only callers are gated with it.
#[cfg(unix)]
mod assert_child_passed;
mod write;
mod setup;
mod assert_ordinary;
mod assert_branch_op;

pub use fixture::Fixture;
pub use run_output::run_output;
pub use run::run;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
pub use shim_child::shim_child;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
pub use git_words::GIT_WORDS;
// Unix only: a git shim script (an exec bit); its only callers are gated with it.
#[cfg(unix)]
pub use assert_child_passed::assert_child_passed;
pub use write::write;
pub use setup::setup;
pub use assert_ordinary::assert_ordinary;
pub use assert_branch_op::assert_branch_op;
