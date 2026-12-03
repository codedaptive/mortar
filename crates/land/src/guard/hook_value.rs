//! HookValue: one side of a reference-transaction line. A bare type; guard_decide_tests exercises both variants.

use gitio::Oid;

/// An object ID, or a symbolic value.
pub(crate) enum HookValue {
    Oid(Oid),
    /// `ref:<target>`; the target is not kept, since no intent can list a symbolic move.
    Symbolic,
}
