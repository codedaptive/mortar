//! requests_made: how many request branches the op log records folders making in one zone.
//! Pure; tested by requests_made_tests.

use std::collections::BTreeSet;

use oplog::{OpPhase, OpRecord};

/// The "requests made" of a zone (SPEC-cli 05 stats row): the distinct refnames under `refs/heads/req/<zone>/` that
/// a done "folder-branch" op creates (old None). Folders holds it because folders makes those branches:
/// plan/branch_op.rs builds the "folder-branch" op, one move to `refs/heads/<branch>` with old None. make/make_branch.rs
/// makes a branch again after it was deleted, logging a second such op for it, which the set counts
/// once. The trailing slash keeps zone "a" from counting `req/ab/`.
pub fn requests_made(ops: &[OpRecord], zone: &str) -> u64 {
    let prefix = format!("refs/heads/req/{zone}/");
    let made = ops
        .iter()
        .filter(|op| op.phase == OpPhase::Done && op.kind == "folder-branch")
        .flat_map(|op| op.moves.iter())
        .filter(|refmove| refmove.old.is_none() && refmove.refname.starts_with(&prefix))
        .map(|refmove| refmove.refname.as_str())
        .collect::<BTreeSet<_>>()
        .len();
    // A count past u64 cannot happen on a 64-bit or smaller usize; the cap keeps the conversion total without a cast.
    u64::try_from(made).unwrap_or(u64::MAX)
}
