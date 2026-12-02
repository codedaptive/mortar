//! HookState::Mortar: the old name of HookState::Wuji, kept for cli until rename set 2. A const only.

use super::HookState;

impl HookState {
    /// The old name of HookState::Wuji; removed in rename set 2.
    #[allow(non_upper_case_globals)]
    pub const Mortar: HookState = HookState::Wuji;
}
