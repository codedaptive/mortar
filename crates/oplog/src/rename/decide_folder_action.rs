//! The folder step's trigger, decided from what is on disk.

use super::FolderAction;

/// `old_there`: the old store folder is a directory; `new_there`: the new store folder exists.
pub(crate) fn decide_folder_action(old_there: bool, new_there: bool) -> FolderAction {
    match (old_there, new_there) {
        (true, false) => FolderAction::Move,
        (true, true) => FolderAction::BothThere,
        (false, _) => FolderAction::Nothing,
    }
}
