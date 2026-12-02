//! The old-named files the folder step moves, with their new names.

/// The files in the store's git dir and each worktree's git dir, (old name, new name), in the order the folder
/// step looks at them: the folder record, the join record, the pending commit files.
pub(crate) const OLD_NEW_FILES: [(&str, &str); 3] = [
    ("mortar-folder.json", "wuji-folder.json"),
    ("mortar-join.json", "wuji-join.json"),
    ("mortar-commit-files-pending", "wuji-commit-files-pending"),
];
