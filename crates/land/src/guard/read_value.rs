//! read_value: one side of a reference-transaction line. No sibling unit test: guard_decide_tests covers it through
//! guard_decide (oids, `ref:<target>`, an empty `ref:` target, short and uppercase ids).

use gitio::Oid;

use super::hook_value::HookValue;

/// An oid, or `ref:` with a non-empty target; anything else is unreadable.
pub(crate) fn read_value(field: &str) -> Option<HookValue> {
    match field.strip_prefix("ref:") {
        Some(target) => (!target.is_empty()).then_some(HookValue::Symbolic),
        None => Oid::parse(field).ok().map(HookValue::Oid),
    }
}
