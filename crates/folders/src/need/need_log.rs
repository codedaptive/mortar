//! What need_records reads from needs.jsonl.
//! A bare type; parse_need_log_tests exercises it.
//! Public: need_records returns it.

use super::NeedRecord;

/// The records of every line that parses, in file order, and the count of non-blank lines that do not.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NeedLog {
    pub records: Vec<NeedRecord>,
    pub unreadable: usize,
}
