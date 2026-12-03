//! run_save: `ccwuji save "<sentence>"`, the agent verb that commits its folder's files on the folder's branch
//! (the request's branch, or attempt k's try branch).
//! No unit test: it takes the lock, runs git, the formatter and the op log; save_sentence, save_run_for,
//! save_rule_for, paths_refused_report, snapshot_target_for, save_report, save_step_failure, hooked_commit_refusal_report, find_pending_move,
//! snapshot_settings_for and op_key are its decisions and have their tests.
//! The integration tests crates/cli/tests/save_join_runs/{saves,processes,recovery,joins,save_rule_tests}.rs and
//! across_kits/undo_save_join_resolve/{rebases,killed}.rs cover, with the ccwuji binary as a child process in a
//! request folder made by the landing verbs in a throwaway repository:
//! - a first save writes a commit with the sentence as subject and prints next ccwuji join, exit 0, outcome saved;
//! - a save in attempt folder k moves refs/wuji/trysnap/<zone>/<request>/<k>, not the request's snapshot ref;
//! - a repeat with nothing changed is exit 0, outcome unchanged, and writes no commit and moves no branch;
//! - a blank or two-line sentence is exit 3 and nothing runs (no lock file, no snapshot ref move);
//! - a new file over the config's cap_bytes is listed with its size and the cap, exit 0;
//! - with a formatter configured the saved tree holds the formatted file;
//! - a formatter that moves the request branch: the save's parent is the formatter's commit
//!   (saves.rs::save_uses_request_branch_tip_moved_by_formatter_as_parent);
//! - a detached HEAD with a formatter is refused naming the moved snapshot ref, which holds the edit, and the
//!   request branch does not move
//!   (saves.rs::detached_head_save_with_formatter_preserves_edit_in_snapshot_without_moving_request_branch);
//! - a refusing pre-commit or commit-msg hook, with and without a formatter, is exit 3 refused in text and --json
//!   with the hook's name, exit code and output (its stdout then stderr), and the branch does not move
//!   (saves.rs::save_hook_refusals_with_and_without_formatter);
//! - a commit-msg hook's rewrite of the subject is the saved commit's message
//!   (saves.rs::save_hook_commit_message_edit_is_kept);
//! - a formatter past its timeout is listed and the save goes ahead;
//! - a held join-<zone> lock is exit 4 naming the holder;
//! - run in a zone folder it is refused, exit 3;
//! - without a config it is a configuration error, exit 2, next ccwuji init;
//! - --json gives one object with finished_move_from, finished_move_to, commit, change_id, written, refused, cap and
//!   saved;
//! - a kill after a join's rebase op and before its folder move, then ccwuji save: the save finishes the move (the
//!   folder at the rebased tip, its work kept in the request's snapshot ref), then saves, naming the finished move;
//! - an undo of a join rebase whose folder move was refused (an edit in the way) leaves the move pending; once the
//!   edit is moved aside, ccwuji save finishes it (the folder back at the tip before the rebase), then saves;
//! - a pending move refused again (the edit still in the way) is exit 3 listing the paths, and nothing is saved.
//! - a changed path outside the request's paths (a root file included) is exit 3 refused, listed with why in text and
//!   in --json refused_paths, next naming ccwuji need and save --path, and the branch does not move
//!   (save_rule_tests.rs::save_refuses_outside_paths_and_describes_the_remedies);
//! - with no save_refuse configured, src/.env and src/x.pem are refused by the default list naming the pattern and
//!   saved once named with --path; src/.env.example is saved; a root file named with --path is saved
//!   (save_rule_tests.rs::save_default_refuse_rules_and_named_paths);
//! - a path recorded with ccwuji need is saved (save_rule_tests.rs::save_allows_a_needed_path);
//! - the lines after the commit line and --json saved list each path added, modified or deleted, in path order
//!   (save_rule_tests.rs::save_reports_added_modified_deleted_in_path_order);
//! - a configured save_refuse replaces the default list
//!   (save_rule_tests.rs::save_configured_refuse_list_replaces_defaults);
//! - --path with no value is exit 2 usage (save_sentence_tests, as a unit).

use oplog::KillPidProbe;
use snapshot::{save, SaveError};

use super::{paths_refused_report, save_report, save_rule_for, save_run_for, save_sentence, save_step_failure};
use crate::join::{finish_pending_move, moved_before, save_from_formatted};
use crate::lock::locked_act;
use crate::report::{failure_report, hooked_commit_refusal_report, with_moved_first, Report};
use crate::shell::ShellContext;

/// Checks the sentence and reads the --path names before any lock, formatter or git; then reads the run
/// (save_run_for: the folder's own branch, its snapshot target, the config's settings, the lock from the verb table's
/// LockNeed and the key) and the save rule (save_rule_for: the record's paths, the config's save_refuse or the
/// default list, and the named paths). Under
/// `join-<zone>` with recover run first, it first finishes the folder's pending move, a join rebase's, a
/// joined partner request's or an undo's (finish_pending_move, as join does; a refused move is that report and nothing
/// is saved), then saves with the config's excludes and cap, checking the changed paths against the rule and running
/// the folder's pre-commit and commit-msg hooks on the save's commit. With a formatter configured it runs snapshot_folder_formatted then save_from_snapshot through
/// join's save_from_formatted, so the folder is snapshotted once; without one it commits with snapshot::save, which
/// takes its own snapshot. Every error of the pending move's snapshot and of the save's steps goes through
/// save_step_failure, a hook's refusal through hooked_commit_refusal_report and the rule's refusal through
/// paths_refused_report (both exit 3 refused), each with
/// moved_before's line for the snapshot ref first when a step before the failed one moved it (none for the pending
/// move's snapshot, the first step). It reports the finished move with the save, and moved_before's line when the pending move's snapshot
/// or the formatter's moved the snapshot ref. Without a formatter the line names the pending move's
/// snapshot only: snapshot::save's SaveOutcome says whether it wrote the save commit, not whether its snapshot step
/// moved the snapshot ref. The key (--key, else the verb and
/// the folder with no moves) names the lock's holder only and is not passed to oplog's apply; a plain repeat
/// is safe because save writes no commit and moves no branch when the folder equals HEAD, and a
/// finished move is a no-op when repeated. The shell gives an agent verb its folder (actor_for refuses a zone
/// folder, so the record names a request) and a verb that needs the config its config; a missing one is a failure.
pub fn run_save(context: &ShellContext) -> Report {
    let (sentence, named) = match save_sentence(&context.args.rest, context.args.json) {
        Ok(read) => read,
        Err(report) => return report,
    };
    let run = match save_run_for(context, "save") {
        Ok(run) => run,
        Err(report) => return report,
    };
    let Some(config) = &context.config else {
        return failure_report("save", "save runs with the Wuji config, and the shell gave it none");
    };
    let rule = save_rule_for(&run.folder.record, config.save_refuse.as_deref(), &named);
    let (git, toplevel, target, settings) = (&run.git, &run.folder.toplevel, &run.target, &run.settings);
    let moved_line = |snapshot_written: bool| moved_before(false, snapshot_written, &run.request_ref);
    locked_act(git, &run.folder.common, &run.lock, &run.key, &KillPidProbe, "save", || {
        let (finished, finish_wrote) = finish_pending_move(&run, "save", &|error| save_step_failure(&error, None))?;
        let (saved, formatted, snapshot_written) = match &settings.formatter {
            Some(_) => {
                let (saved, formatted, written) = save_from_formatted(git, toplevel, target, sentence, settings, &rule)
                    .map_err(|(error, written)| {
                        save_hooks_failure(error, moved_line(finish_wrote || written).as_deref())
                    })?;
                (saved.outcome, formatted, finish_wrote || written)
            }
            None => {
                let saved = save(toplevel, target, sentence, &settings.excludes, settings.cap_bytes, &rule)
                    .map_err(|error| save_hooks_failure(error, moved_line(finish_wrote).as_deref()))?;
                (saved, None, finish_wrote)
            }
        };
        let moved = moved_line(snapshot_written);
        Ok(save_report(&saved, formatted.as_ref(), finished.as_ref(), moved.as_deref()))
    })
    .unwrap_or_else(|report| report)
}

/// What a hook's refusal of save's commit left: no save commit, no branch move, while the snapshot steps before it
/// may have written.
const SAVE_LINE: &str = "no save commit was written and the branch did not move; the snapshot ref may have moved";

/// A save step's error with `moved` (moved_before's line, None when nothing before the failed step moved): Snapshot
/// through save_step_failure, HookRefused through hooked_commit_refusal_report with `moved` first, PathsRefused
/// through paths_refused_report with `moved` first.
fn save_hooks_failure(error: SaveError, moved: Option<&str>) -> Report {
    match error {
        SaveError::Snapshot(error) => save_step_failure(&error, moved),
        SaveError::HookRefused(refusal) => {
            let report = hooked_commit_refusal_report("save", &refusal, SAVE_LINE);
            Report { lines: with_moved_first(moved, report.lines), ..report }
        }
        SaveError::PathsRefused { paths } => paths_refused_report("save", &paths, moved),
    }
}
