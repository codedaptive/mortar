//! What the folder step does with the store folder.
//! A bare type; decide_folder_action_tests exercises each variant.

/// Move: rename the old folder to the new name. BothThere: refuse, nothing changed. Nothing: no old folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FolderAction {
    Move,
    BothThere,
    Nothing,
}
