//! The refs step's op kind. Tested by rename_refs_kind_tests.

/// The kind of the refs step's op; only that step writes it, under the `rename` lock.
pub(crate) const RENAME_REFS_KIND: &str = "rename-refs";
