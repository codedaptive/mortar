//! run_status: `ccwuji status [--json]`, the agent verb that says where a request or attempt folder stands and
//! its next step.
//! No unit test: it runs git through read_status; status_report_tests and the other status unit tests
//! cover what it reports. The integration tests
//! crates/cli/tests/status_need_runs/{status,status_attempt_folder_tests}.rs cover, with the ccwuji binary as a child
//! process in a request folder made by the landing verbs in a throwaway repository (tests running real git set
//! GIT_CONFIG_GLOBAL=/dev/null and GIT_CONFIG_NOSYSTEM=1):
//! - in an attempt folder: exit 0, attempt k's own branch and snapshot, next ccwuji save or the wait for
//!   the harness, never join (status_attempt_folder_tests.rs);
//! - a zone folder is refused;
//! - any argument is exit 2;
//! - --json gives one object;
//! - status moves no ref and leaves the repository's files alone (refs, index and op log unchanged); its answer
//!   carries savings, so the binary's edge (entry/main_entry, through record_savings), with CODETEAM_SESSION set,
//!   appends one line carrying it to the user's savings.jsonl, outside the repository.
//!
//! crates/cli/tests/status_need_runs/status_partners_tests.rs covers a request folder's base, partners and
//! partner_moved members, after gaps and before savings, for a request cut with and without `--with`.
//!
//! crates/cli/tests/status_need_runs/savings.rs covers the "[ccwuji] tokens saved" line first in the plain answer, the
//! --json "savings" object with its baseline equal to git status plus git diff HEAD over the folder, the switch that
//! drops the line, and the savings.jsonl line written with CODETEAM_SESSION set.

use folders::FolderKind;
use gitio::Git;

use super::{
    attempt_status_report, progress_branch, read_base_status, read_status, status_queries, status_report,
    with_base_status, StatusState,
};
use crate::args::no_arguments_report;
use crate::config::snapshot_settings_for;
use crate::context::FolderContext;
use crate::report::{failure_report, Report};
use crate::savings::with_counted_savings;
use crate::shell::ShellContext;

/// Any argument is no_arguments_report's usage report. The shell gives an agent verb its folder (actor_for refuses a
/// zone folder) and a verb that needs the config its config; a missing one is a failure here. Then read_status with
/// the config's snapshot settings, reported by status_report, which in a request folder gains what the folder stands
/// on (report_for); in attempt folder k it reports attempt k's own branch
/// and snapshot by attempt_status_report, whose next is ccwuji save or the wait for the harness, never join. A Done
/// report gets its savings by with_counted_savings, after its own fields: two more git reads of the whole folder
/// (status_queries: git status and git diff HEAD), their output characters summed by Git::output_chars, whose
/// read-only runs set GIT_OPTIONAL_LOCKS=0 and keep diff.autoRefreshIndex off, so the count leaves the folder's index
/// as it was. A count that fails drops the savings, so the answer goes out without the line; any other report runs
/// no count.
/// No lock: status reads the repository only.
pub fn run_status(context: &ShellContext) -> Report {
    let args = &context.args;
    if let Some(usage) = no_arguments_report("status", &args.rest, args.json) {
        return usage;
    }
    let (Some(folder), Some(config)) = (&context.folder, &context.config) else {
        let what = "status runs with its folder and the Wuji config, and the shell gave it neither";
        return failure_report("status", what);
    };
    match read_status(folder, &snapshot_settings_for(config), &context.actor, "status") {
        Err(refusal) => refusal,
        Ok(state) => {
            let git = Git::new(&folder.toplevel);
            with_counted_savings(report_for(&git, folder, &state), &status_queries(), &|query| {
                git.output_chars(&folder.toplevel, query)
            })
        }
    }
}

/// attempt_status_report on attempt k's branch (progress_branch) for an attempt folder. For a request folder,
/// status_report with what it stands on (read_base_status, then with_base_status), whose base, partners and
/// partner_moved members follow the report's own fields, so they sit before the savings; a read that fails is
/// failure_report. Any other folder: status_report.
fn report_for(git: &Git, folder: &FolderContext, state: &StatusState) -> Report {
    match folder.record.kind {
        FolderKind::Attempt(k) => progress_branch(&state.zone, &state.request, folder.record.kind).map_or_else(
            |error| failure_report("status", &error.reason),
            |branch| attempt_status_report(k, &branch, state),
        ),
        FolderKind::Request => read_base_status(git, folder).map_or_else(
            |error| failure_report("status", &error),
            |status| with_base_status(status_report(state), &status),
        ),
        FolderKind::Zone => status_report(state),
    }
}
