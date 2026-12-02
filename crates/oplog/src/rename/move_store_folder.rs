//! The rename's move, step 1: the store folder and the old-named files beside the git dirs.
//! No unit test: it renames a folder and files on disk. decide_folder_action_tests covers the decision before the
//! rename and rename_lost_race_tests the decision after a failed one. Covered by the crate's integration tests:
//! tests/oplog/rename_layout.rs (a store laid out before the rename moves and stays usable; both folders refuse with
//! nothing changed; old files beside new ones are left and reported) and tests/oplog/rename_race.rs (two runs at
//! once: both folder steps succeed, the store ends under the new folder and the refs move is done once).

use std::fs;
use std::path::Path;

use super::{
    decide_folder_action, move_old_files, rename_lost_race, FolderAction, FolderMoved, RenameError,
    NEW_STORE_FOLDER, OLD_STORE_FOLDER,
};

/// Renames `<common>/<old store folder>` to `<common>/<new store folder>` when only the old one is there, then
/// renames the old-named files (move_old_files). Takes no lock. Both folders there:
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
            Err(_) if rename_lost_race(old.exists(), new.exists()) => true,
            Err(source) => return Err(RenameError::Io { path: old, source }),
        },
    };
    Ok(FolderMoved { folder, ..move_old_files(common)? })
}
