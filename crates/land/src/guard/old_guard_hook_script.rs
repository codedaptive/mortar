//! old_guard_hook_script: the text of a hook the guard wrote before the rename.

/// The script for hook `name` as the guard wrote it before the rename, byte for byte. classify_hook counts it as
/// Wuji's own and the rename's hook step (rewrite_old_guard_hooks) replaces it with guard_hook_script's text.
pub(crate) fn old_guard_hook_script(name: &str) -> String {
    format!("#!/bin/sh\nexec mortar guard-hook {name} \"$@\"\n")
}
