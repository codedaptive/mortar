//! pathext_candidates: the file names Windows tries for a program name in one PATH entry, as cmd and PowerShell
//! try them (SPEC-platforms, On Windows 5). Pure: it reads no file system, and PATHEXT is passed in.

use std::ffi::OsStr;

/// The list cmd uses when PATHEXT is unset or lists no extension.
const DEFAULT_PATHEXT: [&str; 4] = [".COM", ".EXE", ".BAT", ".CMD"];

/// The names to try for `name` in one PATH entry, in order. The extensions are PATHEXT's items (split on ';', empty
/// items skipped, read lossily), or DEFAULT_PATHEXT when it lists none. A name that already ends in one of them,
/// compared case-insensitively, is tried as given only; any other name is tried with each extension appended, and
/// never as given.
pub fn pathext_candidates(name: &str, pathext: Option<&OsStr>) -> Vec<String> {
    let listed: Vec<String> = pathext
        .map(|value| value.to_string_lossy().split(';').filter(|ext| !ext.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default();
    let extensions = if listed.is_empty() { DEFAULT_PATHEXT.map(str::to_owned).to_vec() } else { listed };
    let lower_name = name.to_lowercase();
    if extensions.iter().any(|ext| lower_name.ends_with(&ext.to_lowercase())) {
        return vec![name.to_owned()];
    }
    extensions.iter().map(|ext| format!("{name}{ext}")).collect()
}
