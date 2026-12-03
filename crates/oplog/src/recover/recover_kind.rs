//! Settles the open intents of one kind, as recover settles any intent, and leaves the rest open.
//! No unit test: it reads the log, runs git and appends to the log; intents_of_kind_tests covers the filter,
//! decide_recovery_tests and recovery_close_valued_tests the decisions. Covered by
//! crates/oplog/tests/oplog/rename_kill.rs (rename_kill_repeat_settles_only_rename_intents: a killed refs op
//! settled failed, another kind left open).

use std::path::Path;

use gitio::Git;

use super::{intents_of_kind, recoverable_intents, settle_intent, settled_or_first_error};
use crate::store::{read_marked_log, OpRecord, OplogError};

/// Settles each open, unmarked intent of `kind` and leaves every other open intent as it is. The closing
/// records appended, in log order; after settling every other intent of `kind`, the first error met.
pub(crate) fn recover_kind(git: &Git, common: &Path, kind: &str) -> Result<Vec<OpRecord>, OplogError> {
    let results = intents_of_kind(recoverable_intents(&read_marked_log(common)?.records), kind)
        .iter()
        .map(|intent| settle_intent(git, common, intent))
        .collect();
    settled_or_first_error(results)
}
