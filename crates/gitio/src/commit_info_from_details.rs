//! commit_info_from_details: ccvcslib's answer to question 39 (`commit_details`) as gitio's CommitInfo.

use crate::oid_from_revision::oid_from_revision;
use crate::{CommitInfo, GitError, Person};
use ccvcslib::CommitDetails;

/// The tree and parents (in order) as Oids, the author's name, email and date as ccvcslib hands them over (the date
/// always Some, an empty one included), and the message unchanged; the committer is dropped. A tree or parent that is not an id is oid_from_revision's
/// refusal.
pub(crate) fn commit_info_from_details(details: CommitDetails) -> Result<CommitInfo, GitError> {
    Ok(CommitInfo {
        tree: oid_from_revision(details.tree)?,
        parents: details.parents.into_iter().map(oid_from_revision).collect::<Result<_, _>>()?,
        author: Person { name: details.author.name, email: details.author.email, date: Some(details.author.date) },
        message: details.message,
    })
}
