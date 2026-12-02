//! The ref prefix before the rename.

/// The ref prefix before the rename; NEW_REFS is the one after. The trailing slash keeps `refs/mortar/` from
/// matching `refs/mortar-backup/`.
pub(crate) const OLD_REFS: &str = "refs/mortar/";
