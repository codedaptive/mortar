//! with_path_warning: `ccwuji guard install`'s installed report with the PATH warning as its last line and its next
//! to put this binary on PATH as `ccwuji`. Only install_outcome calls it, on an installed outcome, so
//! `ccwuji guard status`, refusals and failures never carry the warning.

use crate::report::Report;

/// The next step with a warning: the guard hooks run `ccwuji` by name (land's hook script), so they need this
/// binary first on PATH under that name. The warning line names this binary's path.
const NEXT: &str = "put this binary on PATH as ccwuji";

/// Some appends the warning to `report.lines`, so plain output prints it before `next:` and --json carries it in
/// lines, and sets `next` to NEXT; None returns the report unchanged.
pub fn with_path_warning(mut report: Report, warning: Option<String>) -> Report {
    if let Some(warning) = warning {
        report.lines.push(warning);
        report.next = NEXT.to_string();
    }
    report
}
