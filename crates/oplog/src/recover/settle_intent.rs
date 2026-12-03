//! Settles one open intent: reads each move's ref, decides by decide_recovery, closes the intent with its
//! values and appends the record.
//! No unit test (it runs git and appends the log). Its parts: decide_recovery_tests,
//! recovery_close_valued_tests. Whole, through recover: tests/oplog/refined_recovery.rs, crash.rs,
//! values_recover.rs.

use std::path::Path;

use gitio::Git;

use super::{decide_recovery, recovery_close_valued};
use crate::store::{
    append_valued_record, read_ref_value, unix_now, OpRecord, OplogError, ValuedRecord,
};

/// Reads each move's ref, closes the intent by the decision with its values and appends the record.
pub(crate) fn settle_intent(
    git: &Git,
    common: &Path,
    intent: &ValuedRecord,
) -> Result<OpRecord, OplogError> {
    let refs = intent
        .record
        .moves
        .iter()
        .map(|m| Ok((m.clone(), read_ref_value(git, &m.refname)?)))
        .collect::<Result<Vec<_>, OplogError>>()?;
    let closing = recovery_close_valued(intent, decide_recovery(&refs), unix_now())?;
    append_valued_record(common, &closing.record, &closing.values)?;
    Ok(closing.record)
}
