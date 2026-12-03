//! The refs step's op kind.

/// The kind of the refs step's op; only that step writes it, under the `rename` lock.
pub(crate) const RENAME_REFS_KIND: &str = "rename-refs";
