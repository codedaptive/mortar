//! commit_files_with_commit_hooks: commits named paths of the integration folder onto integration, inside the landing
//! in flight, with the repository's pre-commit and commit-msg hooks run on the commit by Git::commit_with_hooks, as
//! `git commit` runs them. It takes no lock: the caller holds `land` and has run recover, as for land_batch and
//! publish.
//! No unit test: it runs git and the hooks, reads and writes the landing state and writes the op log;
//! decide_commit_files_tests and resolve_landing_state_tests cover its decisions. The commit_files_zit tests cover
//! it in a throwaway repository: commit_hooks::refusing_hooks_leave_landing_and_index_unchanged,
//! commit_hooks::commit_msg_rewrite_becomes_the_committed_message,
//! commit_hooks::same_content_skips_refusing_pre_commit, commit_hooks::absolute_path_is_refused_without_writes,
//! committing::named_commit_is_published_without_the_unnamed_edit,
//! committing::back_out_drops_the_landing_and_named_commit,
//! committing::append_after_commit_files_uses_the_named_commit_as_parent,
//! refusals::without_a_landing_nothing_is_written, refusals::folder_off_tip_is_refused_without_writes,
//! kills::killed_before_update_ref_recovers_failed_then_repeat_moves_once and
//! kills::killed_after_update_ref_recovers_done_repeats_same_and_publishes.

use crate::landing::{
    decide_commit_files, integration_op, landing_applied, read_landing_state, write_landing_state, CommitFilesAnswer,
    CommitFilesError, HookedCommitFilesCommitError, LandError, LandingMember, LandingState,
};
use crate::squash::{read_tip, LandRefs};
use gitio::Git;
use oplog::{apply, new_op_id, unix_now};
use snapshot::CommitPathsOutcome;
use std::path::PathBuf;

/// `git` is rooted at the integration folder (`git.repo`). Reads integration's tip, the landing state and the folder's
/// HEAD commit; decide_commit_files refuses with nothing written when no landing is in flight (NotLanding),
/// integration is not at the commit the state names (NotLanded) or the folder's HEAD is not at the tip
/// (FolderOffTip). The commit is snapshot's commit_paths: one commit of the tip's tree with `paths`
/// (relative to the folder) as the folder has them, its message `message`, with the pre-commit and commit-msg hooks
/// run as `git commit` would run them. When the paths as the folder has them equal the tip's tree, the answer is
/// Same: no hooks run and nothing moves (no commit, no ref, no op, no landing-state write; snapshot may still store
/// blobs of the folder's files). A refusing hook is Refused, carrying the hook's name, its exit code (128 plus the
/// signal for a hook killed by one) and its output, with no commit, no landing-state write, no op, integration
/// unmoved and the folder's index untouched. The committed message is the one commit-msg leaves.
/// Committed { commit }: the landing state names the commit as pending, one `land-commit-files` op with the newest
/// member's change ID moves integration from the tip to it, and the state then names it as the newest member's
/// integration. Every other refusal is a CommitFilesError inside CommitFiles: snapshot's Paths(e) as
/// CommitFiles(CommitFilesError::Paths(e)), the mapping hooked_commit_files_commit_error_from_failure makes. A run
/// killed before the last landing-state write leaves the pending commit, which land_batch, back_out, publish and a
/// repeat take as integration only when the op moved integration to it (resolve_landing_state).
pub fn commit_files_with_commit_hooks(
    git: &Git,
    refs: &LandRefs,
    paths: &[PathBuf],
    message: &str,
    actor: &str,
) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError> {
    let integration_ref = format!("refs/heads/{}", refs.integration_branch);
    let tip = read_tip(git, &integration_ref).map_err(LandError::Squash).map_err(CommitFilesError::Land)?;
    let common = git.common_dir().map_err(LandError::Git).map_err(CommitFilesError::Land)?;
    let state = read_landing_state(&common).map_err(LandError::State).map_err(CommitFilesError::Land)?;
    let (_, folder) = git.head(&git.repo).map_err(LandError::Git).map_err(CommitFilesError::Land)?;
    let resolved = decide_commit_files(state, &tip, folder.as_ref())?;
    let commit = match snapshot::commit_paths(&git.repo, &tip, paths, message)
        .map_err(HookedCommitFilesCommitError::from)?
    {
        CommitPathsOutcome::Same => return Ok(CommitFilesAnswer::Same),
        CommitPathsOutcome::Committed { commit, .. } => commit,
    };
    write_landing_state(&common, &LandingState { pending: Some(commit.clone()), ..resolved.clone() })
        .map_err(LandError::State)
        .map_err(CommitFilesError::Land)?;
    let op = integration_op(
        "land-commit-files",
        &integration_ref,
        &tip,
        &commit,
        &resolved.newest.change_id,
        new_op_id(),
        actor,
        unix_now(),
    );
    landing_applied(apply(git, &common, &op)).map_err(CommitFilesError::Land)?;
    let newest = LandingMember { integration: commit.clone(), ..resolved.newest };
    write_landing_state(&common, &LandingState { newest, pending: None, ..resolved })
        .map_err(LandError::State)
        .map_err(CommitFilesError::Land)?;
    Ok(CommitFilesAnswer::Committed { commit })
}
