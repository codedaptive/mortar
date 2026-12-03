//! saved_part: what a save says it saved (SPEC-cli 02, "What it says it saved"), the lines and the `saved` --json
//! value shared by save_report and join's save_part. saved_part_tests covers it.

use oplog::write_json_string;
use snapshot::{SavedChange, SavedPath};

use crate::report::OutValue;

/// One line per path in the order given (snapshot gives path order): `added <path>`, `modified <path>` or
/// `deleted <path>`; and OutValue::Raw of one `{"path":..,"change":..}` object per path, in the same order.
pub fn saved_part(saved: &[SavedPath]) -> (Vec<String>, OutValue) {
    let (mut lines, mut items) = (Vec::new(), Vec::new());
    for entry in saved {
        let change = match entry.change {
            SavedChange::Added => "added",
            SavedChange::Modified => "modified",
            SavedChange::Deleted => "deleted",
        };
        let path = entry.path.display().to_string();
        lines.push(format!("{change} {path}"));
        let mut item = String::from("{\"path\":");
        write_json_string(&mut item, &path);
        item.push_str(",\"change\":\"");
        item.push_str(change);
        item.push_str("\"}");
        items.push(item);
    }
    (lines, OutValue::Raw(items))
}
