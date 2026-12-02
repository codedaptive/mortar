//! Whether a failed rename of the store folder lost a race to another run.

/// Looked at after the rename failed: true when a racing run already moved the folder (the old one is gone and the
/// new one is there), so the folder counts as moved; false for any other layout, where the failure stands.
pub(crate) fn rename_lost_race(old_there: bool, new_there: bool) -> bool {
    !old_there && new_there
}
