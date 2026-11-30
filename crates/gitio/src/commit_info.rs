//! CommitInfo: what one commit holds. A declaration only; commit_info_from_details_tests exercises it.

use crate::{Oid, Person};

/// A commit's tree, its parents in stored order (none for a root commit), its author and its full message: every
/// stored byte after the headers' blank line, not trimmed, or empty for a commit whose headers end the object. A
/// commit whose `encoding` header names an encoding other than UTF-8 has its message re-encoded to UTF-8 as git log
/// does (left as stored where git does not know the encoding). A message that is still not UTF-8 is refused by
/// Git::commit_info, as is one holding a NUL under such an `encoding` header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitInfo {
    pub tree: Oid,
    pub parents: Vec<Oid>,
    /// The author as git's own reader splits the author line (`git log --date=raw`'s `%an`, `%ae`, `%ad`), unmapped
    /// by .mailmap and re-encoded under the commit's `encoding` header as the message is; the date is always Some.
    /// A line git reads leniently is answered as git reads it: a line with no date gives an empty date, which
    /// GIT_AUTHOR_DATE cannot hand back, and a line with no `<` gives an empty name, email and date. For a line in
    /// the form git writes (`<name> <<email>> <seconds> <+|-hhmm>`) with no such re-encoding, the fields are the stored
    /// bytes, so passed as commit_tree's author it sets GIT_AUTHOR_NAME, GIT_AUTHOR_EMAIL and GIT_AUTHOR_DATE to the
    /// same values.
    pub author: Person,
    pub message: String,
}
