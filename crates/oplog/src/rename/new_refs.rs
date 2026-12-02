//! The ref prefix after the rename.

/// The ref prefix after the rename; OLD_REFS is the one before. The trailing slash keeps `refs/wuji/` from
/// matching `refs/wuji-backup/`.
pub(crate) const NEW_REFS: &str = "refs/wuji/";
