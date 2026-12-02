//! The folder step's second trigger, for one old-named file, decided from what is on disk.

use super::FileAction;

/// `old_there`: the old-named file exists; `new_there`: the new-named file beside it exists.
pub(crate) fn decide_file_action(old_there: bool, new_there: bool) -> FileAction {
    match (old_there, new_there) {
        (true, false) => FileAction::Rename,
        (true, true) => FileAction::LeaveOld,
        (false, _) => FileAction::Nothing,
    }
}
