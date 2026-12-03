//! refusing_pattern: which save_refuse pattern, if any, refuses a path (SPEC-cli 01, `save_refuse`). Its tests are
//! in refusing_pattern_tests.rs.

use crate::wildmatch::wildmatch;
use std::path::Path;

/// The pattern in `refuse` that refuses `path` (from the folder's top, `/`-separated as git gives it), as written,
/// or None. The list is read in order and the last pattern whose wildmatch matches the path decides: a pattern
/// starting with `!` is negated and matches by the rest, so when it is last the path is not refused; `\!` is a
/// literal `!` and not a negation. No match: None.
pub(crate) fn refusing_pattern<'a>(refuse: &'a [String], path: &Path) -> Option<&'a str> {
    let text = path.as_os_str().as_encoded_bytes();
    refuse.iter().rev().find_map(|pattern| match pattern.strip_prefix('!') {
        Some(negated) => wildmatch(negated.as_bytes(), text).then_some(None),
        None => wildmatch(pattern.as_bytes(), text).then_some(Some(pattern.as_str())),
    })
    .flatten()
}
