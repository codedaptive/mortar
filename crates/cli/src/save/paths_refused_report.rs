//! paths_refused_report: the report of a save or a join the save rule refused (snapshot's SaveError::PathsRefused;
//! SPEC-cli 02, "What may be saved" and join by the same rule). paths_refused_report_tests covers it.

use oplog::write_json_string;
use snapshot::RefusedPath;

use crate::report::{with_moved_first, ExitCode, OutValue, Report};

/// The next step of every refusal, save's and join's alike: join has no --path, so it too names save's.
const NEXT: &str = "ccwuji need <path> when the request needs it, ccwuji save \"<sentence>\" --path <path> to save it \
                    as it is, or take it out of the folder";

/// Exit Refused, outcome "refused", owned by this request. Lines: `moved` first when given (moved_before's line for
/// what the steps before the check moved), then `refused: <path> (<why>)` per path in the order given, then that
/// nothing was committed, the branch did not move and the work is kept in the snapshot ref: the same lines for save
/// and join (SPEC-cli 02: a refused join gives "the same lines and next steps"). One --json field, `refused_paths`:
/// a `{"path":..,"why":..}` object per path, in the same order.
pub fn paths_refused_report(verb: &str, paths: &[RefusedPath], moved: Option<&str>) -> Report {
    let mut lines: Vec<String> =
        paths.iter().map(|refused| format!("refused: {} ({})", refused.path.display(), refused.why)).collect();
    lines.push("nothing was committed and the branch did not move; the work is kept in the snapshot ref".to_string());
    let items = paths
        .iter()
        .map(|refused| {
            let mut item = String::from("{\"path\":");
            write_json_string(&mut item, &refused.path.display().to_string());
            item.push_str(",\"why\":");
            write_json_string(&mut item, &refused.why);
            item.push('}');
            item
        })
        .collect();
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: with_moved_first(moved, lines),
        owner: Some("this request".to_string()),
        next: NEXT.to_string(),
        fields: vec![("refused_paths".to_string(), OutValue::Raw(items))],
    }
}
