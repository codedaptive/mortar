//! dir_position: Where a folder stands among PATH's entries.

use std::path::{Path, PathBuf};

/// The index of the first entry equal to `dir`, or None when no entry is. Entries compare as paths, component by
/// component, so a trailing separator does not count; with `ignore_case` (Windows, whose folder names ignore case)
/// each component's text is compared lowercased.
pub fn dir_position(dir: &Path, entries: &[PathBuf], ignore_case: bool) -> Option<usize> {
    if !ignore_case {
        return entries.iter().position(|entry| entry == dir);
    }
    let folded = |path: &Path| -> Vec<String> {
        path.components().map(|part| part.as_os_str().to_string_lossy().to_lowercase()).collect()
    };
    let want = folded(dir);
    entries.iter().position(|entry| folded(entry) == want)
}
