//! missing_names: which of the rule's names a commit's evidence lacks. missing_names_tests covers it.

use crate::evidence::EvidenceEntry;

/// Each of `names`, in their order, that no readable record in `entries` carries; an unreadable entry never counts.
pub fn missing_names(names: &[String], entries: &[EvidenceEntry]) -> Vec<String> {
    names
        .iter()
        .filter(|name| {
            !entries.iter().any(|entry| matches!(entry, EvidenceEntry::Record(record) if record.name == **name))
        })
        .cloned()
        .collect()
}
