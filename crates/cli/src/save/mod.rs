//! ccwuji save and ccwuji snapshot: save's runner, the sentence and --path names it takes, the run it reads before its
//! lock, the save rule it and join check changed paths against (with its default refuse list), the snapshot target a
//! folder saves to (shared by both verbs), the report of a save and the lines and field of what it saved (shared with
//! join), of a save that did not happen, of one the save rule refused (shared with join) and of one that failed in a
//! step that may follow its snapshot ref's move; snapshot's runner,
//! the report of a snapshot, of a snapshot that did not happen and of one run in a zone folder.

mod default_save_refuse;
mod paths_refused_report;
mod run_save;
mod run_snapshot;
mod save_error_report;
mod save_report;
mod save_rule_for;
mod save_run_for;
mod save_sentence;
mod save_step_failure;
mod saved_part;
mod snapshot_error_report;
mod snapshot_report;
mod snapshot_target_for;
mod zone_folder_refusal;

#[cfg(test)]
mod default_save_refuse_tests;
#[cfg(test)]
mod paths_refused_report_tests;
#[cfg(test)]
mod save_error_report_tests;
#[cfg(test)]
mod save_report_tests;
#[cfg(test)]
mod save_rule_for_tests;
#[cfg(test)]
mod save_run_for_tests;
#[cfg(test)]
mod save_sentence_tests;
#[cfg(test)]
mod save_step_failure_tests;
#[cfg(test)]
mod saved_part_tests;
#[cfg(test)]
mod snapshot_error_report_tests;
#[cfg(test)]
mod snapshot_report_tests;
#[cfg(test)]
mod snapshot_target_for_tests;
#[cfg(test)]
mod zone_folder_refusal_tests;

pub(crate) use default_save_refuse::DEFAULT_SAVE_REFUSE;
pub(crate) use paths_refused_report::paths_refused_report;
pub(crate) use run_save::run_save;
pub(crate) use run_snapshot::run_snapshot;
pub(crate) use save_error_report::save_error_report;
pub(crate) use save_report::save_report;
pub(crate) use save_rule_for::save_rule_for;
pub(crate) use save_run_for::save_run_for;
pub(crate) use save_sentence::save_sentence;
pub(crate) use save_step_failure::save_step_failure;
pub(crate) use saved_part::saved_part;
pub(crate) use snapshot_error_report::snapshot_error_report;
pub(crate) use snapshot_report::snapshot_report;
pub(crate) use snapshot_target_for::snapshot_target_for;
pub(crate) use zone_folder_refusal::zone_folder_refusal;
