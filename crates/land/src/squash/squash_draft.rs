//! SquashDraft: everything a squash commit is made from besides its tree and parent, as compose_squash builds it
//! and record_squash commits it. A plain struct with no behaviour, so no unit test; squash_with_commit_hooks carries
//! it, covered in a throwaway repository by tests/squash_zit/squash_cases.rs, message_cases.rs,
//! commit_hook_cases.rs, resquash.rs and tests/withdraw_zit/withdraw_cases.rs.

use crate::squash::PriorSquash;
use oplog::ChangeId;

/// The squash ref, the commit already at it (None: absent), the change ID chosen, the trailer pairs, the composed
/// message with those trailers, and the request names in the order the message lists them.
pub(crate) struct SquashDraft {
    pub(crate) refname: String,
    pub(crate) prior: Option<PriorSquash>,
    pub(crate) change_id: ChangeId,
    pub(crate) trailers: Vec<(String, String)>,
    pub(crate) composed: String,
    pub(crate) requests: Vec<String>,
}
