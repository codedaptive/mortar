//! One widening as needs.jsonl records it: one line of the file.
//! A bare type; encode_need_line_tests and parse_need_log_tests exercise it.
//! Public: need_records returns it inside a NeedLog.

/// A path a folder was widened to. `time` is unix seconds, as the op log's `at`; `zone` and `request` name the
/// folder (`request` None for a zone folder); `path` is the clean path; `gap` is true when the folder's work order
/// does not name it; `actor` is who asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedRecord {
    pub time: u64,
    pub zone: String,
    pub request: Option<String>,
    pub path: String,
    pub gap: bool,
    pub actor: String,
}
