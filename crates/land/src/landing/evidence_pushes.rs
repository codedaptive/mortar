//! evidence_pushes: the evidence refs publish's push carries with the branch.
//! No unit test: it lists local refs with git. Covered by the publish_zit test evidence.rs
//! publish_checked_publishes_with_both_records_and_the_remote_holds_them (the bare remote holds the tip's and the
//! squash's records at the local ids) and by every publish_zit test that pushes with no records (none listed).

use crate::evidence::evidence_prefix;
use crate::landing::LandingState;
use gitio::{Git, GitError, Oid};
use std::iter::once;

/// Every local ref under evidence_prefix of the batch tip (the newest member's integration), then under that of each
/// member's squash in landing order, as (refname, id) in git's order within each prefix. A ref already listed (a
/// fast-forward's tip is its squash) is listed once.
pub(crate) fn evidence_pushes(git: &Git, state: &LandingState) -> Result<Vec<(String, Oid)>, GitError> {
    let commits = once(&state.newest.integration).chain(state.members().map(|member| &member.squash));
    let mut pushes: Vec<(String, Oid)> = Vec::new();
    for commit in commits {
        for (oid, refname) in git.list_refs(&evidence_prefix(commit))? {
            if !pushes.iter().any(|(listed, _)| *listed == refname) {
                pushes.push((refname, oid));
            }
        }
    }
    Ok(pushes)
}
