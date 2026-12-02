//! The rename's move, step 1: the store folder and the old-named files beside the git dirs.
//! No unit test: it renames a folder and files on disk. decide_folder_action_tests covers the decision.
//! Covered by the crate's integration tests: tests/oplog/rename_layout.rs (a store laid out before the rename moves
//! and stays usable; both folders refuse with nothing changed; old files beside new ones are left and reported)
//! and tests/oplog/rename_race.rs (two runs at once, one moves and the other goes on as moved).

use std::fs;
use std::path::Path;

use super::{
    decide_folder_action, move_old_files, FolderAction, FolderMoved, RenameError, NEW_STORE_FOLDER,
    OLD_STORE_FOLDER,
};

/// Renames `<common>/<old store folder>` to `<common>/<new store folder>` when only the old one is there, then
/// renames the old-named files (move_old_files). Takes no lock and creates nothing new. Both folders there:
/// BothFolders, before anything else, nothing changed. A rename that fails because a racing run already moved the
/// folder counts as moved.
pub fn move_store_folder(common: &Path) -> Result<FolderMoved, RenameError> {
    let old = common.join(OLD_STORE_FOLDER);
    let new = common.join(NEW_STORE_FOLDER);
    // The new folder is looked at first, so a racing run's rename between the two looks reads as Nothing, never
    // as BothThere.
    let new_there = new.exists();
    let folder = match decide_folder_action(old.is_dir(), new_there) {
        FolderAction::BothThere => return Err(RenameError::BothFolders { old, new }),
        FolderAction::Nothing => false,
        FolderAction::Move => match fs::rename(&old, &new) {
            Ok(()) => true,
            Err(_) if !old.exists() && new.exists() => true,
            Err(source) => return Err(RenameError::Io { path: old, source }),
        },
    };
    Ok(FolderMoved { folder, ..move_old_files(common)? })
}
