//! oid_from_revision: a ccvcslib revision id as gitio's Oid.

use crate::{GitError, Oid};
use ccvcslib::Revision;

/// The revision's text read by `Oid::parse`; a text that is not a 40- or 64-char lowercase hex id is its refusal.
pub(crate) fn oid_from_revision(revision: Revision) -> Result<Oid, GitError> {
    Oid::parse(&revision.0)
}
