//! decide_folder_action: old only moves, both refuses, new only and neither do nothing.

use super::{decide_folder_action, FolderAction};

#[test]
fn each_layout_decides_its_action() {
    let rows = [
        ("old only", true, false, FolderAction::Move),
        ("new only", false, true, FolderAction::Nothing),
        ("both", true, true, FolderAction::BothThere),
        ("neither", false, false, FolderAction::Nothing),
    ];
    for (case, old_there, new_there, expected) in rows {
        assert_eq!(decide_folder_action(old_there, new_there), expected, "{case}");
    }
}
