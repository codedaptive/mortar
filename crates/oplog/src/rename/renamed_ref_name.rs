//! The name an old ref moves to in the refs step.

use super::{NEW_BACKUP_REFS, NEW_REFS, OLD_BACKUP_REFS, OLD_REFS};

/// OLD_REFS to NEW_REFS (`refs/mortar/X` to `refs/wuji/X`), OLD_BACKUP_REFS to NEW_BACKUP_REFS
/// (`refs/mortar-backup/X` to `refs/wuji-backup/X`); None for any other name.
pub(crate) fn renamed_ref_name(old: &str) -> Option<String> {
    [(OLD_REFS, NEW_REFS), (OLD_BACKUP_REFS, NEW_BACKUP_REFS)]
        .iter()
        .find_map(|(from, to)| old.strip_prefix(from).map(|rest| format!("{to}{rest}")))
}
