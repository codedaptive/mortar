//! decide_file_action: old only renames, both leaves the old one, new only and neither do nothing.

use super::{decide_file_action, FileAction};

#[test]
fn each_layout_decides_its_action() {
    let rows = [
        ("old only", true, false, FileAction::Rename),
        ("new only", false, true, FileAction::Nothing),
        ("both", true, true, FileAction::LeaveOld),
        ("neither", false, false, FileAction::Nothing),
    ];
    for (case, old_there, new_there, expected) in rows {
        assert_eq!(decide_file_action(old_there, new_there), expected, "{case}");
    }
}
