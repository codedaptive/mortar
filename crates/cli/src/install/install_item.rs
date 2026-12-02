//! One line of install's or uninstall's report.
//! A bare type; item_line_tests and item_json_tests exercise it.

use std::path::PathBuf;

/// `action`: placed, replaced, unchanged, written, wiring skipped, not on PATH, removed, moved, left,
/// gone or skipped. `path`: what it is about, empty when it is about no one path. `to`: where a moved item went,
/// None for every other action. `note`: why, or empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallItem {
    pub action: String,
    pub path: PathBuf,
    pub to: Option<PathBuf>,
    pub note: String,
}
