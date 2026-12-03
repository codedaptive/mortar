//! refused_paths: the save check over a save's changed paths (SPEC-snapshot WO-snapshot-3, "The save check";
//! SPEC-cli 02). Its tests are in refused_paths_tests.rs; tests/snapshot/save_rule_cases.rs gets its refusals through
//! save and save_from_snapshot.

use crate::at_or_under::at_or_under;
use crate::refusing_pattern::refusing_pattern;
use crate::{RefusedPath, SaveRule, SavedChange, SavedPath};

/// The paths of `saved` that `rule` refuses, in `saved`'s order. A path at or under a `named` path passes. Else, when
/// `allowed` is not empty and the path is not at or under it, the why is "outside the request's paths" (this check
/// comes first). Else an added or modified path that refusing_pattern refuses has the why "matches <pattern>"; a
/// deletion is never checked against the patterns. Every other path passes.
pub(crate) fn refused_paths(rule: &SaveRule, saved: &[SavedPath]) -> Vec<RefusedPath> {
    saved
        .iter()
        .filter(|entry| !at_or_under(&entry.path, &rule.named))
        .filter_map(|entry| {
            let why = if !rule.allowed.is_empty() && !at_or_under(&entry.path, &rule.allowed) {
                "outside the request's paths".to_string()
            } else if entry.change == SavedChange::Deleted {
                return None;
            } else {
                format!("matches {}", refusing_pattern(&rule.refuse, &entry.path)?)
            };
            Some(RefusedPath { path: entry.path.clone(), why })
        })
        .collect()
}
