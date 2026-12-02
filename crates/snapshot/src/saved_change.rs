//! SavedChange: how a saved path changed against the commit's parent. A declaration only; saved_list_tests and
//! refused_paths_tests use it, and tests/snapshot/save_rule_cases.rs reads it.

/// Added: in the new tree only; Modified: in both, with a different entry; Deleted: in the parent's tree only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SavedChange {
    Added,
    Modified,
    Deleted,
}
