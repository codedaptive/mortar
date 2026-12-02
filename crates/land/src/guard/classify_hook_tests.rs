//! classify_hook: missing, exact old and new guard scripts, and foreign or edited scripts.

use super::classify_hook::classify_hook;
use super::HookState;

#[test]
fn classify_hook_cases() {
    let cases: &[(&str, &str, Option<&[u8]>, HookState)] = &[
        ("missing", "pre-push", None, HookState::Missing),
        ("old", "pre-push", Some(b"#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\n"), HookState::Wuji),
        ("new", "pre-push", Some(b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n"), HookState::Wuji),
        ("user", "pre-push", Some(b"#!/bin/sh\necho user\n"), HookState::Foreign),
        ("other hook", "pre-push", Some(b"#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n"), HookState::Foreign),
        ("other old hook", "pre-push", Some(b"#!/bin/sh\nexec mortar guard-hook reference-transaction \"$@\"\n"), HookState::Foreign),
        ("edited new", "pre-push", Some(b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\nX"), HookState::Foreign),
        ("edited old", "pre-push", Some(b"#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\nX"), HookState::Foreign),
        ("empty", "pre-push", Some(b""), HookState::Foreign),
    ];
    for (case, name, bytes, expected) in cases {
        assert_eq!(classify_hook(name, *bytes), *expected, "{case}");
    }
}
