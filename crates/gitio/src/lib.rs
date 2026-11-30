//! gitio: see the Mortar mission (Layout).
//! Past the 150-line limit because it is the crate's only bridge: one line per file of a flat crate, and nothing else.

mod absent_paths;
mod baseline_query;
mod check_exit;
mod commit_hooks_outcome;
mod commit_info;
mod commit_info_from_details;
mod entry_kind;
mod exclude;
mod excludes_for_vcs;
mod fetch_ref_outcome;
mod fetch_ref_outcome_from_fetch;
mod folder_move_outcome;
mod folder_move_outcome_from_vcs;
mod git;
mod git_changed_files;
mod git_check_ref_format;
mod git_command;
mod git_commit_hooks;
mod git_commit_info;
mod git_commit_tree;
mod git_commit_with_hooks;
mod git_common_dir;
mod git_disk_usage_only;
mod git_error;
mod git_error_display;
mod git_error_from_tree_entry_error;
mod git_error_from_tree_with_paths_answer_error;
mod git_error_from_tree_with_paths_error;
mod git_error_from_vcs_error;
mod git_error_is_unavailable;
mod git_error_refusal;
mod git_fetch_ref;
mod git_first_parent_list;
mod git_folder_move;
mod git_git_dir;
mod git_head;
mod git_hook_folder;
mod git_hooks_path;
mod git_hooks_path_configured;
mod git_index_tree;
mod git_is_ancestor;
mod git_list_refs;
mod git_ls_remote;
mod git_maintenance;
mod git_merge_base;
mod git_merge_tree;
mod git_new;
mod git_output_chars;
mod git_patch_id;
mod git_path_kind;
mod git_push;
mod git_push_labelled;
mod git_put_on_branch;
mod git_range_diff;
mod git_range_diff_ranges;
mod git_read_ref;
mod git_remote_push_urls;
mod git_replay;
mod git_replay_available;
mod git_rev_list;
mod git_rev_parse;
mod git_run;
mod git_set_index;
mod git_snapshot_tree;
mod git_snapshot_tree_excluding;
mod git_sparse_add;
mod git_sparse_list;
mod git_sparse_set;
mod git_status_paths;
mod git_system_version;
mod git_toplevel;
mod git_trailers;
mod git_tree_entry;
mod git_tree_entry_typed;
mod git_tree_with_paths;
mod git_tree_with_paths_answered;
mod git_tree_with_paths_typed;
mod git_update_refs;
mod git_update_refs_labelled;
mod git_version;
mod git_with_trailers;
mod git_worktree_add;
mod git_worktree_fill;
mod git_worktree_list;
mod git_worktree_remove;
mod git_write_blob_paths;
mod hook_command;
mod hook_folder_request;
mod hook_refusal;
mod hooked_commit_outcome;
mod hooked_commit_outcome_from_vcs;
mod hooked_commit_refusal;
mod hooks_path_configured_from_vcs;
mod index_info_stdin;
mod index_tree_error;
mod index_tree_error_display;
mod index_tree_from_outcome;
mod label_for_vcs;
mod listing_from_query;
mod lossy_args;
mod merge_tree_outcome;
mod merge_tree_outcome_from_merge;
mod next_temp_index;
mod next_temp_message;
mod no_nul;
mod no_refresh_parameters;
mod oid;
mod oid_as_str;
mod oid_display;
mod oid_from_revision;
mod oid_line;
mod oid_parse;
mod operation_label;
mod output;
mod patch_id;
mod patch_id_as_str;
mod patch_id_parse;
mod path_from_repo;
mod path_kind;
mod path_kind_from_entry_kind;
mod path_text;
mod paths_from_changes;
mod peeled_tree;
mod person;
mod push_lease;
mod push_outcome;
mod push_outcome_from_vcs;
mod push_ref;
mod push_refusal;
mod read_bare_flag;
mod read_path_entries;
mod read_sparse_flag;
mod ref_list_from_values;
mod ref_moves_from_updates;
mod ref_pushes_from_push_refs;
mod ref_update;
mod remove_on_drop;
mod replay_available_from_vcs;
mod replay_outcome;
mod replay_outcome_from_vcs;
mod run_hook;
mod run_opts;
mod set_hook_index;
mod set_index_request;
mod settle;
mod snapshot_tree_requests;
mod sparse_reapply_requests;
mod spawn_refusal;
mod status_paths;
mod status_paths_from_changes;
mod system_version;
mod temp_index_path;
mod temp_message_path;
mod tree_entry_blob;
mod tree_entry_error;
mod tree_entry_error_display;
mod tree_with_paths_answer_error;
mod tree_with_paths_answer_error_display;
mod tree_with_paths_answer_from_vcs;
mod tree_with_paths_error;
mod tree_with_paths_error_display;
mod tree_with_paths_list_request;
mod tree_with_paths_refusal;
mod tree_with_paths_refusal_display;
mod tree_with_paths_requests;
mod unavailable_stderr;
mod update_refs_outcome;
mod update_refs_outcome_from_move;
mod usable_path;
mod usable_worktree_path;
mod vcs_person;
mod version;
mod version_floor;
mod version_floor_refusal;
mod version_parse;
mod version_require_floor;
mod worktree;
mod worktrees_from_siblings;

pub use baseline_query::BaselineQuery;
pub use commit_hooks_outcome::CommitHooksOutcome;
pub use commit_info::CommitInfo;
pub use entry_kind::EntryKind;
pub use exclude::Exclude;
pub use fetch_ref_outcome::FetchRefOutcome;
pub use folder_move_outcome::FolderMoveOutcome;
pub use git::Git;
pub use git_error::GitError;
pub use hook_refusal::HookRefusal;
pub use hooked_commit_outcome::HookedCommitOutcome;
pub use hooked_commit_refusal::HookedCommitRefusal;
pub use index_tree_error::IndexTreeError;
pub use merge_tree_outcome::MergeTreeOutcome;
pub use oid::Oid;
pub use operation_label::OperationLabel;
pub use output::Output;
pub use patch_id::PatchId;
pub use path_kind::PathKind;
pub use person::Person;
pub use push_lease::PushLease;
pub use push_outcome::PushOutcome;
pub use push_ref::PushRef;
pub use push_refusal::PushRefusal;
pub use ref_update::RefUpdate;
pub use replay_outcome::ReplayOutcome;
pub use run_opts::RunOpts;
pub use status_paths::StatusPaths;
pub use system_version::SystemVersion;
pub use tree_entry_error::TreeEntryError;
pub use tree_with_paths_answer_error::TreeWithPathsAnswerError;
pub use tree_with_paths_error::TreeWithPathsError;
pub use tree_with_paths_refusal::TreeWithPathsRefusal;
pub use update_refs_outcome::UpdateRefsOutcome;
pub use version::Version;
pub use worktree::Worktree;

#[cfg(test)]
mod absent_paths_tests;
#[cfg(test)]
mod check_exit_tests;
#[cfg(test)]
mod commit_info_from_details_tests;
#[cfg(test)]
mod entry_kind_tests;
#[cfg(test)]
mod excludes_for_vcs_tests;
#[cfg(test)]
mod fetch_ref_outcome_from_fetch_tests;
#[cfg(test)]
mod folder_move_outcome_from_vcs_tests;
#[cfg(test)]
mod git_command_tests;
#[cfg(test)]
mod git_disk_usage_only_tests;
#[cfg(test)]
mod git_error_display_tests;
#[cfg(test)]
mod git_error_from_tree_entry_error_tests;
#[cfg(test)]
mod git_error_from_tree_with_paths_answer_error_tests;
#[cfg(test)]
mod git_error_from_tree_with_paths_error_tests;
#[cfg(test)]
mod git_error_from_vcs_error_tests;
#[cfg(test)]
mod git_error_is_unavailable_tests;
#[cfg(test)]
mod git_error_refusal_tests;
#[cfg(test)]
mod git_error_tests;
#[cfg(test)]
mod git_new_tests;
#[cfg(test)]
mod git_run_tests;
#[cfg(test)]
mod git_tests;
#[cfg(test)]
mod git_version_tests;
#[cfg(test)]
mod hook_command_tests;
#[cfg(test)]
mod hook_folder_request_tests;
#[cfg(test)]
mod hooked_commit_outcome_from_vcs_tests;
#[cfg(test)]
mod hooks_path_configured_from_vcs_tests;
#[cfg(test)]
mod index_info_stdin_tests;
#[cfg(test)]
mod index_tree_error_display_tests;
#[cfg(test)]
mod index_tree_error_tests;
#[cfg(test)]
mod index_tree_from_outcome_tests;
#[cfg(test)]
mod label_for_vcs_tests;
#[cfg(test)]
mod listing_from_query_tests;
#[cfg(test)]
mod lossy_args_tests;
#[cfg(test)]
mod merge_tree_outcome_from_merge_tests;
#[cfg(test)]
mod next_temp_index_tests;
#[cfg(test)]
mod next_temp_message_tests;
#[cfg(test)]
mod no_nul_tests;
#[cfg(test)]
mod no_refresh_parameters_tests;
#[cfg(test)]
mod oid_as_str_tests;
#[cfg(test)]
mod oid_display_tests;
#[cfg(test)]
mod oid_from_revision_tests;
#[cfg(test)]
mod oid_line_tests;
#[cfg(test)]
mod oid_parse_tests;
#[cfg(test)]
mod oid_tests;
#[cfg(test)]
mod output_tests;
#[cfg(test)]
mod patch_id_as_str_tests;
#[cfg(test)]
mod patch_id_parse_tests;
#[cfg(test)]
mod patch_id_tests;
#[cfg(test)]
mod path_from_repo_tests;
#[cfg(test)]
mod path_kind_from_entry_kind_tests;
#[cfg(test)]
mod path_kind_tests;
#[cfg(test)]
mod path_text_tests;
#[cfg(test)]
mod paths_from_changes_tests;
#[cfg(test)]
mod peeled_tree_tests;
#[cfg(test)]
mod push_outcome_from_vcs_tests;
#[cfg(test)]
mod read_bare_flag_tests;
#[cfg(test)]
mod read_path_entries_tests;
#[cfg(test)]
mod read_sparse_flag_tests;
#[cfg(test)]
mod ref_list_from_values_tests;
#[cfg(test)]
mod ref_moves_from_updates_tests;
#[cfg(test)]
mod ref_pushes_from_push_refs_tests;
#[cfg(test)]
mod replay_available_from_vcs_tests;
#[cfg(test)]
mod replay_outcome_from_vcs_tests;
#[cfg(test)]
mod run_opts_tests;
#[cfg(test)]
mod set_index_request_tests;
#[cfg(test)]
mod settle_tests;
#[cfg(test)]
mod snapshot_tree_requests_tests;
#[cfg(test)]
mod sparse_reapply_requests_tests;
#[cfg(test)]
mod spawn_refusal_tests;
#[cfg(test)]
mod status_paths_from_changes_tests;
#[cfg(test)]
mod temp_index_path_tests;
#[cfg(test)]
mod temp_message_path_tests;
#[cfg(test)]
mod tree_entry_blob_tests;
#[cfg(test)]
mod tree_entry_error_display_tests;
#[cfg(test)]
mod tree_entry_error_tests;
#[cfg(test)]
mod tree_with_paths_answer_error_display_tests;
#[cfg(test)]
mod tree_with_paths_answer_from_vcs_tests;
#[cfg(test)]
mod tree_with_paths_error_display_tests;
#[cfg(test)]
mod tree_with_paths_error_tests;
#[cfg(test)]
mod tree_with_paths_list_request_tests;
#[cfg(test)]
mod tree_with_paths_refusal_display_tests;
#[cfg(test)]
mod tree_with_paths_refusal_tests;
#[cfg(test)]
mod tree_with_paths_requests_tests;
#[cfg(test)]
mod update_refs_outcome_from_move_tests;
#[cfg(test)]
mod usable_path_tests;
#[cfg(test)]
mod usable_worktree_path_tests;
#[cfg(test)]
mod vcs_person_tests;
#[cfg(test)]
mod version_floor_tests;
#[cfg(test)]
mod version_parse_tests;
#[cfg(test)]
mod version_require_floor_tests;
#[cfg(test)]
mod version_tests;
#[cfg(test)]
mod worktrees_from_siblings_tests;
