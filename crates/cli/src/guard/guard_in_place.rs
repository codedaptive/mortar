//! Whether the guard as guard_status found it is the guard the config asks for.

use land::{GuardState, HookState, LandRefs};

/// True when both hooks are Wuji's own and guard.json names exactly `refs`; false when a hook is missing or
/// foreign, guard.json is missing, or it names other branches or another remote.
pub fn guard_in_place(state: &GuardState, refs: &LandRefs) -> bool {
    state.reference_transaction == HookState::Wuji
        && state.pre_push == HookState::Wuji
        && state.refs.as_ref() == Some(refs)
}
