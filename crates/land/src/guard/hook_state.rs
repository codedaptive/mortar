//! HookState: what sits at one of the guard's hook paths. A bare type; classify_hook_tests exercises each state.
//! tests/land_rit/guard_installation.rs asserts Missing, Wuji and Foreign through guard_status.

/// Missing: no file. Wuji: exactly the script the guard writes for that hook, or the one it wrote before the
/// rename. Foreign: anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookState {
    Missing,
    Wuji,
    Foreign,
}
