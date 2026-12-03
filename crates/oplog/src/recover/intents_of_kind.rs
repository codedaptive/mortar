//! The open intents of one kind, out of those recover would settle.

use crate::store::ValuedRecord;

/// Each intent whose record's kind is exactly `kind`, in the order given; every other is dropped.
pub(crate) fn intents_of_kind(intents: Vec<ValuedRecord>, kind: &str) -> Vec<ValuedRecord> {
    intents.into_iter().filter(|i| i.record.kind == kind).collect()
}
