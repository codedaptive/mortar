//! snapshot_folder/folder_saved_state joined to real gitio trees and oplog transactions.
//! Every parent owns a disposable repository.
#[path = "../support/mod.rs"]
mod support;
mod commit_paths_cases;
mod lifecycle;
mod sparse_excludes;
mod forms_excludes;
mod forms_save;
mod forms_commit_paths;
mod caps;
mod race;
mod formatter;
mod formatter_paths;
mod formatter_timeout;
mod formatter_group;
mod group_runner;
mod sizing_edges;
mod cap_mismatch_race;
mod save_cases;
mod save_from_snapshot_cases;
mod save_repair;
mod save_race;
mod sizing_none;
mod attempts;
mod saved_state_cases;
