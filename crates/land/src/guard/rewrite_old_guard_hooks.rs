//! rewrite_old_guard_hooks: the rename's hook step. It runs git and does file I/O, so it has no unit test;
//! tests/guard_zit/rewrite.rs covers it.

use std::path::PathBuf;

use gitio::Git;

use super::rewrite_old_hooks_in::rewrite_old_hooks_in;
use super::GuardError;

/// The rename's hook step (SPEC-oplog "The rename's move", step 2): in the folder git runs hooks from
/// (core.hooksPath honoured), rewrites each guard hook whose text is exactly the script written before the rename
/// to today's script, and leaves every other hook as it is. Answers the rewritten paths in GUARD_HOOK_NAMES order,
/// empty when there was nothing to rewrite (then nothing is written). Takes no lock, writes no op and needs no
/// guard.json.
pub fn rewrite_old_guard_hooks(git: &Git) -> Result<Vec<PathBuf>, GuardError> {
    rewrite_old_hooks_in(&git.hooks_path().map_err(GuardError::Git)?)
}
