//! read_line: the fields of one hook input line. No sibling unit test: guard_decide_tests covers it through
//! guard_decide (lines with too few fields refused as unreadable), and guard_decide_with_evidence_tests through
//! guard_decide_with_evidence.

/// Exactly N space-separated, non-empty fields; anything else is unreadable.
pub(crate) fn read_line<const N: usize>(line: &str) -> Option<[&str; N]> {
    let fields: [&str; N] = line.split(' ').collect::<Vec<_>>().try_into().ok()?;
    fields.iter().all(|f| !f.is_empty()).then_some(fields)
}
