//! What the folder step does with one old-named file in a git dir.
//! A bare type; decide_file_action_tests exercises each variant.

/// Rename: give the old file the new name. LeaveOld: a new-named file is beside it, so the old one stays and is
/// reported. Nothing: no old file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileAction {
    Rename,
    LeaveOld,
    Nothing,
}
