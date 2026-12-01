//! read_commit_files_start: what commit_files_with_commit_hooks reads, and whether it may commit, before it commits.
//! No unit test: it runs git and reads the landing state; decide_commit_files_tests covers its decision. The
//! commit_files_zit tests cover it through commit_files_with_commit_hooks: tests/commit_files_zit/refusals.rs,
//! committing.rs, kills.rs and commit_hooks.rs.

use crate::landing::{decide_commit_files, read_landing_state, CommitFilesError, CommitFilesStart, LandError};
use crate::squash::{read_tip, LandRefs};
use gitio::Git;

/// Reads integration's tip, the common dir, the landing state and the folder's (`git.repo`) HEAD, and answers the
/// state decide_commit_files resolves, writing nothing. A failed read is Land: the tip's as Squash, the common dir's
/// and HEAD's as Git, the state's as State; decide_commit_files's refusals come back as it makes them.
pub(crate) fn read_commit_files_start(git: &Git, refs: &LandRefs) -> Result<CommitFilesStart, CommitFilesError> {
    let integration_ref = format!("refs/heads/{}", refs.integration_branch);
    let tip = read_tip(git, &integration_ref).map_err(LandError::Squash).map_err(CommitFilesError::Land)?;
    let common = git.common_dir().map_err(LandError::Git).map_err(CommitFilesError::Land)?;
    let state = read_landing_state(&common).map_err(LandError::State).map_err(CommitFilesError::Land)?;
    let (_, folder) = git.head(&git.repo).map_err(LandError::Git).map_err(CommitFilesError::Land)?;
    let resolved = decide_commit_files(state, &tip, folder.as_ref())?;
    Ok(CommitFilesStart { integration_ref, tip, common, resolved })
}
