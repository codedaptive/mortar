//! A git carrying MORTAR_OP in its env: the caller's git with MORTAR_OP naming the op. Only land's two pushes use it
//! (crates/land/src/landing/push_landing.rs, crates/land/src/backup/backup.rs); apply does not: it passes the op
//! label (op_label) to update_refs_labelled.

use gitio::Git;

use super::MORTAR_OP_ENV;

/// A clone of `git` with `(MORTAR_OP, op_id)` appended as the last entry of its env; `git` is not changed.
///
/// land pushes with this git inside an open intent so the guard hook sees MORTAR_OP; a push that passes op_label
/// to push_labelled carries the same variable without it.
pub fn op_git(git: &Git, op_id: &str) -> Git {
    let mut op = git.clone();
    op.env.push((MORTAR_OP_ENV.into(), op_id.into()));
    op
}
