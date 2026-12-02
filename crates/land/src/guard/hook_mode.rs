//! HOOK_MODE: the mode the guard gives each hook it writes. A const only.

/// Hooks must run, so on unix they are owner-writable and executable by all; Windows has no mode to set.
pub(crate) const HOOK_MODE: u32 = 0o755;
