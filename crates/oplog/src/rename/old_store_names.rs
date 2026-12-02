//! The names the store had before the rename, and the names they move to. The one place in the rename module
//! that spells the old names; every step reads them from here.

/// The store folder under the git common dir, before and after.
pub(crate) const OLD_STORE_FOLDER: &str = "mortar";
pub(crate) const NEW_STORE_FOLDER: &str = "wuji";

/// The files in the store's git dir and each worktree's git dir, (old name, new name), in the order the folder
/// step looks at them: the folder record, the join record, the pending commit files.
pub(crate) const OLD_NEW_FILES: [(&str, &str); 3] = [
    ("mortar-folder.json", "wuji-folder.json"),
    ("mortar-join.json", "wuji-join.json"),
    ("mortar-commit-files-pending", "wuji-commit-files-pending"),
];

/// The ref prefixes, before and after. The trailing slash keeps `refs/mortar/` from matching
/// `refs/mortar-backup/`.
pub(crate) const OLD_REFS: &str = "refs/mortar/";
pub(crate) const NEW_REFS: &str = "refs/wuji/";
pub(crate) const OLD_BACKUP_REFS: &str = "refs/mortar-backup/";
pub(crate) const NEW_BACKUP_REFS: &str = "refs/wuji-backup/";

/// The refs step's op reason, as its log record says.
pub(crate) const RENAME_REFS_REASON: &str =
    "the rename's move: refs/mortar/* and refs/mortar-backup/* to refs/wuji/* and refs/wuji-backup/*";
