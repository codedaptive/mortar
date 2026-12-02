//! Rewrite exactly the old hooks, leaving all other bytes alone.

use super::fixture::{Fixture, NEW, OLD, USER};
use land::rewrite_old_guard_hooks;

/// Case name, each hook's bytes before, each hook's bytes after, and the hook indexes answered as rewritten.
type Case<'a> = (&'a str, [Option<&'a [u8]>; 2], [Option<&'a [u8]>; 2], &'a [usize]);

#[test]
fn rewrite_old_guard_hooks_cases() {
    let edited = b"#!/bin/sh\nexec mortar guard-hook pre-push \"$@\"\nX";
    let cases: &[Case] = &[
        ("both old", [Some(OLD[0]), Some(OLD[1])], [Some(NEW[0]), Some(NEW[1])], &[0, 1]),
        ("old and user", [Some(OLD[0]), Some(USER)], [Some(NEW[0]), Some(USER)], &[0]),
        ("user and old", [Some(USER), Some(OLD[1])], [Some(USER), Some(NEW[1])], &[1]),
        ("edited old", [None, Some(edited)], [None, Some(edited)], &[]),
        ("missing", [None, None], [None, None], &[]),
        ("already new", [Some(NEW[0]), Some(NEW[1])], [Some(NEW[0]), Some(NEW[1])], &[]),
    ];
    for (case, before, after, rewritten) in cases {
        let fixture = Fixture::new();
        for (index, bytes) in before.iter().enumerate() {
            if let Some(bytes) = bytes {
                fixture.write(index, bytes);
            }
        }
        let paths: Vec<_> = rewritten.iter().map(|index| fixture.path(*index)).collect();
        assert_eq!(rewrite_old_guard_hooks(&fixture.git).unwrap(), paths, "{case}");
        for (index, expected) in after.iter().enumerate() {
            assert_eq!(fixture.read(index).as_deref(), *expected, "{case}, hook {index}");
        }
        #[cfg(unix)]
        for index in *rewritten {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(fixture.path(*index)).unwrap().permissions().mode() & 0o777, 0o755, "{case}");
        }
        assert!(rewrite_old_guard_hooks(&fixture.git).unwrap().is_empty(), "{case}: repeat");
        for (index, expected) in after.iter().enumerate() {
            assert_eq!(fixture.read(index).as_deref(), *expected, "{case}: repeat hook {index}");
        }
        assert!(!fixture.repo.path.join(".git/wuji/guard.json").exists(), "{case}");
    }
}
