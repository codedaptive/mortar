//! The old scripts must match exactly what the pre-rename guard wrote.

use super::old_guard_hook_script::old_guard_hook_script;

#[test]
fn old_guard_hook_script_for_both_hooks() {
    for (name, expected) in [
        ("reference-transaction", "#!/bin/sh\nexec mortar guard-hook reference-transaction \"$@\"\n"),
        ("pre-push", "#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\n"),
    ] {
        assert_eq!(old_guard_hook_script(name), expected, "{name}");
    }
}
