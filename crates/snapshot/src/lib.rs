//! snapshot: saves a folder's tree to a hidden snapshot ref under refs/wuji/, saves a folder's work as a commit on
//! its branch after checking its changed paths against the caller's save rule, and commits named paths of a folder
//! onto a parent commit without moving any ref.
//! The crate's bridge file: module declarations and re-exports only, one line per public symbol, so it grows past
//! the 150-line ceiling by design; it is not split.

mod at_or_under;
mod candidate_size;
mod cap_candidate;
mod cap_candidates;
mod cap_mismatch;
mod cap_refusals;
mod child_exit;
mod commit_paths;
mod commit_paths_error;
mod commit_paths_error_display;
mod commit_paths_failure;
mod commit_paths_failure_display;
mod commit_paths_failure_error;
mod commit_paths_failure_from;
mod commit_paths_outcome;
mod decide_formatter_end;
mod decide_formatter_result;
mod decide_formatter_wait;
mod decide_group_kill;
mod decide_group_run_end;
mod decide_job_end;
mod decide_snapshot;
mod default_size_cap;
mod empty_tree;
mod excludes_tree;
mod file_size;
mod folder_excludes;
mod folder_saved_state;
mod folder_tree;
mod formatter;
mod formatter_argv;
mod formatter_end;
mod formatter_paths;
mod formatter_result;
mod formatter_run;
mod formatter_stderr_cap;
mod formatter_wait;
mod git_path_text;
#[cfg(unix)]
mod group_kill_target;
mod group_run_end;
mod hooked_refusal_text;
mod hooked_save_commit;
// The job object is a Windows-only kernel object (Unix bounds a run with a process group instead).
#[cfg(windows)]
mod job;
#[cfg(windows)]
mod job_drop;
#[cfg(windows)]
mod job_start;
#[cfg(windows)]
mod job_terminate;
mod keeps_save_trailers;
mod kept_bytes;
mod kill_process_group;
mod leader_state;
mod outside_path;
#[cfg(unix)]
mod peek_exit_call;
mod previous_snapshot;
mod read_capped;
mod read_previous_snapshot;
mod refused_file;
mod refused_path;
mod refused_paths;
mod refusing_pattern;
// Resumes a process started suspended, which only the Windows job form does (ToolHelp, OpenThread: Windows APIs).
#[cfg(windows)]
mod resume_threads;
mod run_formatter;
mod run_formatter_child;
mod run_in_group;
mod save;
mod save_change_id;
mod save_error;
mod save_error_display;
mod save_error_from;
mod save_from_apply;
mod save_from_snapshot;
mod save_head;
mod save_message;
mod save_op;
mod save_outcome;
mod save_rule;
mod save_snapshot_onto;
mod save_trailers;
mod save_unchanged;
mod saved_change;
mod saved_list;
mod saved_path;
mod saved_paths;
mod saved_state_of;
mod saved_state_type;
mod saved_with_snapshot;
mod saved_with_snapshot_from;
mod sentence_refusal;
mod set_index_paths;
mod snapshot_decision;
mod snapshot_error;
mod snapshot_error_display;
mod snapshot_folder;
mod snapshot_folder_formatted;
mod snapshot_from_apply;
mod snapshot_op;
mod snapshot_outcome;
mod snapshot_parents;
mod snapshot_ref_name;
mod snapshot_target;
mod snapshot_trailers;
mod star_arm;
mod symlinked_ancestor;
mod take_snapshot;
#[cfg(unix)]
mod waitid_args;
mod wild;
mod wildmatch;

pub use commit_paths::commit_paths;
pub use commit_paths_error::CommitPathsError;
pub use commit_paths_failure::CommitPathsFailure;
pub use commit_paths_outcome::CommitPathsOutcome;
pub use default_size_cap::DEFAULT_SIZE_CAP;
pub use folder_saved_state::folder_saved_state;
pub use formatter::Formatter;
pub use formatter_result::FormatterResult;
pub use formatter_run::FormatterRun;
pub use group_run_end::GroupRunEnd;
pub use refused_file::RefusedFile;
pub use refused_path::RefusedPath;
pub use run_in_group::run_in_group;
pub use save::save;
pub use save_error::SaveError;
pub use save_from_snapshot::save_from_snapshot;
pub use save_outcome::SaveOutcome;
pub use save_rule::SaveRule;
pub use saved_change::SavedChange;
pub use saved_path::SavedPath;
pub use saved_state_type::SavedState;
pub use saved_with_snapshot::SavedWithSnapshot;
pub use sentence_refusal::sentence_refusal;
pub use snapshot_error::SnapshotError;
pub use snapshot_folder::snapshot_folder;
pub use snapshot_folder_formatted::snapshot_folder_formatted;
pub use snapshot_outcome::SnapshotOutcome;
pub use snapshot_ref_name::snapshot_ref_name;
pub use snapshot_target::SnapshotTarget;

#[cfg(test)]
mod at_or_under_tests;
#[cfg(test)]
mod candidate_size_tests;
#[cfg(test)]
mod cap_candidates_tests;
#[cfg(test)]
mod cap_mismatch_tests;
#[cfg(test)]
mod cap_refusals_tests;
#[cfg(test)]
mod commit_paths_error_display_tests;
#[cfg(test)]
mod commit_paths_failure_display_tests;
#[cfg(test)]
mod commit_paths_failure_error_tests;
#[cfg(test)]
mod commit_paths_failure_from_tests;
#[cfg(test)]
mod decide_formatter_end_tests;
#[cfg(test)]
mod decide_formatter_result_tests;
#[cfg(test)]
mod decide_formatter_wait_tests;
#[cfg(test)]
mod decide_group_kill_tests;
#[cfg(test)]
mod decide_group_run_end_tests;
#[cfg(test)]
mod decide_job_end_tests;
#[cfg(test)]
mod decide_snapshot_tests;
#[cfg(test)]
mod empty_tree_tests;
#[cfg(test)]
mod folder_excludes_tests;
#[cfg(test)]
mod formatter_argv_tests;
#[cfg(test)]
mod formatter_paths_tests;
#[cfg(test)]
mod git_path_text_tests;
#[cfg(all(test, unix))]
mod group_kill_target_tests;
#[cfg(test)]
mod hooked_refusal_text_tests;
#[cfg(test)]
mod keeps_save_trailers_tests;
#[cfg(test)]
mod kept_bytes_tests;
#[cfg(test)]
mod outside_path_tests;
#[cfg(all(test, unix))]
mod peek_exit_call_tests;
#[cfg(test)]
mod read_capped_tests;
#[cfg(test)]
mod refused_paths_tests;
#[cfg(test)]
mod refusing_pattern_tests;
#[cfg(test)]
mod save_change_id_tests;
#[cfg(test)]
mod save_error_display_tests;
#[cfg(test)]
mod save_error_from_tests;
#[cfg(test)]
mod save_from_apply_tests;
#[cfg(test)]
mod save_head_tests;
#[cfg(test)]
mod save_message_tests;
#[cfg(test)]
mod save_op_tests;
#[cfg(test)]
mod save_rule_tests;
#[cfg(test)]
mod save_trailers_tests;
#[cfg(test)]
mod save_unchanged_tests;
#[cfg(test)]
mod saved_list_tests;
#[cfg(test)]
mod saved_with_snapshot_from_tests;
#[cfg(test)]
mod sentence_refusal_tests;
#[cfg(test)]
mod snapshot_error_display_inner_tests;
#[cfg(test)]
mod snapshot_error_display_tests;
#[cfg(test)]
mod snapshot_from_apply_tests;
#[cfg(test)]
mod snapshot_op_tests;
#[cfg(test)]
mod snapshot_parents_tests;
#[cfg(test)]
mod snapshot_ref_name_tests;
#[cfg(test)]
mod snapshot_trailers_tests;
#[cfg(test)]
mod star_arm_tests;
#[cfg(test)]
mod wildmatch_tests;
