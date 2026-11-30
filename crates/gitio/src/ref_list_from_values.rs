//! ref_list_from_values: ccvcslib's ref values as gitio's (id, name) list.

use crate::oid_from_revision::oid_from_revision;
use crate::{GitError, Oid};
use ccvcslib::RefValue;

/// One (id, name) per value, in the order given; the first id that is not an object id is its refusal.
pub(crate) fn ref_list_from_values(values: Vec<RefValue>) -> Result<Vec<(Oid, String)>, GitError> {
    values.into_iter().map(|value| Ok((oid_from_revision(value.id)?, value.name))).collect()
}
