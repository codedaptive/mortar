//! tree_with_paths_answer_from_vcs: ccvcslib's answer to question 59 (`tree_with_paths`) as
//! Git::tree_with_paths_answered's.

use crate::{GitError, Oid, TreeWithPathsAnswerError, TreeWithPathsRefusal};
use ccvcslib::{TreeWithPathsOutcome, VcsError};

/// The starts of the messages ccvcslib v0.4.1 gives, with no exit status, when question 59 cannot use what git
/// answered or refuses an id before git runs: "not a revision id" (check_full_revision_id.rs), "write-tree answered
/// no tree id" (reply_tree_id.rs), "empty answer" (reply_error.rs, which reply_line.rs asks for an empty
/// write-tree answer), "ls-tree record" (parse_tree_entry.rs, ls_tree_record_bytes.rs) and "temporary index"
/// (temp_index.rs, an index path that is not UTF-8). ccvcslib
/// gives a git killed by a signal the same shape (Failed, no exit status, git's stderr as the message), so only these
/// words tell the two apart.
const UNREADABLE_STARTS: [&str; 5] =
    ["write-tree answered no tree id", "ls-tree record", "empty answer", "temporary index", "not a revision id"];

/// Tree as its Oid (an id Oid::parse refuses is Unreadable with that refusal's words); Refused as Refused, each path
/// as a PathBuf, variant for variant. Failed with no exit status and a message starting with one of
/// UNREADABLE_STARTS is Unreadable with that message; every other error is Git, as GitError::from reads it.
pub(crate) fn tree_with_paths_answer_from_vcs(
    answer: Result<TreeWithPathsOutcome, VcsError>,
) -> Result<Oid, TreeWithPathsAnswerError> {
    match answer {
        Ok(TreeWithPathsOutcome::Tree(tree)) => {
            Oid::parse(&tree.0).map_err(|refusal| TreeWithPathsAnswerError::Unreadable { message: refusal.stderr })
        }
        Ok(TreeWithPathsOutcome::Refused(refusal)) => Err(TreeWithPathsAnswerError::Refused(refusal_from_vcs(refusal))),
        Err(VcsError::Failed(failure))
            if failure.exit_status.is_none()
                && UNREADABLE_STARTS.iter().any(|start| failure.message.starts_with(start)) =>
        {
            Err(TreeWithPathsAnswerError::Unreadable { message: failure.message })
        }
        Err(error) => Err(TreeWithPathsAnswerError::Git(GitError::from(error))),
    }
}

/// ccvcslib's refusal as gitio's, each String path as a PathBuf.
fn refusal_from_vcs(refusal: ccvcslib::TreeWithPathsRefusal) -> TreeWithPathsRefusal {
    use ccvcslib::TreeWithPathsRefusal as Vcs;
    match refusal {
        Vcs::Unusable { path } => TreeWithPathsRefusal::Unusable { path: path.into() },
        Vcs::NotAsStored { path } => TreeWithPathsRefusal::NotAsStored { path: path.into() },
        Vcs::Overlap { folder, inner } => TreeWithPathsRefusal::Overlap { folder: folder.into(), inner: inner.into() },
        Vcs::FolderInFrom { path } => TreeWithPathsRefusal::FolderInFrom { path: path.into() },
        Vcs::FolderInBase { path } => TreeWithPathsRefusal::FolderInBase { path: path.into() },
    }
}
