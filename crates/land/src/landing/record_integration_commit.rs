//! record_integration_commit: moves integration to the commit commit_files_with_commit_hooks made, inside the landing
//! in flight. No unit test: it runs git, writes the landing state and writes the op log; landing_applied_tests
//! covers its reading of the apply. The commit_files_zit tests cover it through commit_files_with_commit_hooks:
//! tests/commit_files_zit/committing.rs, kills.rs and commit_hooks.rs.

use crate::landing::{
    integration_op, landing_applied, write_landing_state, CommitFilesError, CommitFilesStart, LandError,
    LandingMember, LandingState,
};
use gitio::{Git, Oid};
use oplog::{apply, new_op_id, unix_now};

/// In this order: writes the landing state with `commit` as pending; applies one `land-commit-files` op, with the
/// newest member's change ID and `actor`, moving `start.integration_ref` from `start.tip` to `commit`; then writes
/// the state with `commit` as the newest member's integration and no pending. Stops at the first failure, as Land:
/// a state write as State, the apply as landing_applied answers it.
pub(crate) fn record_integration_commit(
    git: &Git,
    start: CommitFilesStart,
    commit: &Oid,
    actor: &str,
) -> Result<(), CommitFilesError> {
    let CommitFilesStart { integration_ref, tip, common, resolved } = start;
    write_landing_state(&common, &LandingState { pending: Some(commit.clone()), ..resolved.clone() })
        .map_err(LandError::State)
        .map_err(CommitFilesError::Land)?;
    let op = integration_op(
        "land-commit-files",
        &integration_ref,
        &tip,
        commit,
        &resolved.newest.change_id,
        new_op_id(),
        actor,
        unix_now(),
    );
    landing_applied(apply(git, &common, &op)).map_err(CommitFilesError::Land)?;
    let newest = LandingMember { integration: commit.clone(), ..resolved.newest };
    write_landing_state(&common, &LandingState { newest, pending: None, ..resolved })
        .map_err(LandError::State)
        .map_err(CommitFilesError::Land)
}
