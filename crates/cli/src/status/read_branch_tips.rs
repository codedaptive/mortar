//! read_branch_tips: where a request's branch and its zone's branch stand, for `ccwuji need` (status reads them with
//! read_tips).
//! No unit test: it runs git; missing_branch_report_tests covers the refusal it gives. The integration
//! tests crates/cli/tests/status_need_runs/{status,need}.rs cover, with the ccwuji binary as a child process in a
//! request folder made by the landing verbs in a throwaway repository (tests running real git set
//! GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1):
//! - status in a clean, saved and joined folder reads both tips and gives next "wait for the zone's tests";
//! - saved with work of its own and not joined, status gives next ccwuji join;
//! - with the zone moved on, status says the zone has commits this request has not taken in and gives next ccwuji join;
//! - a missing request branch or a missing zone branch: status (and need) refuse with missing_branch_report's wording,
//!   exit 3, nothing changed.

use folders::plan::request_branch;
use gitio::{Git, Oid};

use super::{branchless_request_line, read_tips};
use crate::report::{failure_report, Report};

/// The request branch's full name, its tip and the zone branch's tip (read_tips of request_branch). A missing
/// branch is missing_branch_report for `verb`; a name the plan refuses is failure_report in the cli's words
/// (branchless_request_line, never the plan's own text); a git failure is failure_report. Reads only: it moves no
/// ref.
pub fn read_branch_tips(git: &Git, zone: &str, request: &str, verb: &str) -> Result<(String, Oid, Oid), Report> {
    read_tips(
        git,
        &request_branch(zone, request).map_err(|_| failure_report(verb, &branchless_request_line(request, zone)))?,
        zone,
        verb,
    )
}
