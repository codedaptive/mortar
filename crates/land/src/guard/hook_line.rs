//! HookLine: one readable hook input line, as the ref it moves and from what to what. A bare type;
//! guard_decide_with_evidence_tests exercises it.

use super::hook_value::HookValue;

/// `refname` moves from `old` to `new`. For a pre-push line, `refname` is the remote ref, `old` the remote oid and
/// `new` the local oid, each an oid.
pub(crate) struct HookLine<'a> {
    pub(crate) refname: &'a str,
    pub(crate) old: HookValue,
    pub(crate) new: HookValue,
}
