//! item_line: action, then the path when there is one, then ": " and the note when there is one.

use std::path::PathBuf;

use super::{item_line, InstallItem};

fn item(action: &str, path: &str, note: &str) -> InstallItem {
    InstallItem { action: action.to_string(), path: PathBuf::from(path), to: None, note: note.to_string() }
}

#[test]
fn action_path_and_note() {
    assert_eq!(item_line(&item("not on PATH", "/h/.local/bin", "ccwuji cannot be found by name")), "not on PATH /h/.local/bin: ccwuji cannot be found by name");
}

#[test]
fn no_note_is_action_and_path() {
    assert_eq!(item_line(&item("removed", "/h/.local/bin/ccwuji", "")), "removed /h/.local/bin/ccwuji");
}

#[test]
fn no_path_is_action_and_note() {
    assert_eq!(item_line(&item("wiring skipped", "", "none picked")), "wiring skipped: none picked");
}

#[test]
fn neither_is_the_action_alone() {
    assert_eq!(item_line(&item("gone", "", "")), "gone");
}

#[test]
fn a_moved_item_names_where_it_went_before_the_note() {
    let moved = InstallItem {
        action: "moved".to_string(),
        path: PathBuf::from("/h/.local/bin/ccwuji.exe"),
        to: Some(PathBuf::from("/tmp/ccwuji-uninstalled-7-0.exe")),
        note: "Windows does not delete a running program; delete it once this run ends".to_string(),
    };
    assert_eq!(
        item_line(&moved),
        "moved /h/.local/bin/ccwuji.exe to /tmp/ccwuji-uninstalled-7-0.exe: Windows does not delete a running program; \
         delete it once this run ends"
    );
}
