//! CommitFilesAnswer: what commit_files_with_commit_hooks did. A bare type;
//! tests/commit_files_zit reads both variants: Committed in committing.rs, commit_hooks.rs and kills.rs; Same in
//! commit_hooks.rs and kills.rs.

use gitio::Oid;

/// The answer of commit_files_with_commit_hooks when not refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommitFilesAnswer {
    /// One commit holding the named paths on top of integration's tip; integration and the landing state now name it,
    /// so publish pushes it with the landing and back_out drops it with the landing.
    Committed {
        /// The commit integration was moved to.
        commit: Oid,
    },
    /// The named paths already stood in integration's tip as in the folder: no commit, no op, nothing moved.
    Same,
}
