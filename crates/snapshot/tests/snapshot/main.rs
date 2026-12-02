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
// Unix only: every test runs a git shim script (testkit's write_git_path_shim) in a child.
#[cfg(unix)]
mod race;
mod formatter;
// Unix only: its one test runs a /bin/sh formatter script and makes a symlink (Windows needs Developer Mode or admin).
#[cfg(unix)]
mod formatter_paths;
// Unix only: /bin/sh formatter scripts, a FIFO (mkfifo) and `kill` of a process.
#[cfg(unix)]
mod formatter_timeout;
// Unix only: /bin/sh wrappers with a background child, FIFOs (mkfifo), process groups and a git shim script.
#[cfg(unix)]
mod formatter_group;
// Windows only: Unix lacks job objects; formatter_group and formatter_timeout cover its process groups.
#[cfg(windows)]
mod formatter_job;
// Unix only: scripts written with testkit's write_git_shim (cfg(unix)), a signal (`kill -TERM`), process groups,
// formatter_group's FIFO fixture and /bin/sh as the program for the missing-cwd case.
#[cfg(unix)]
mod group_runner;
mod sizing_edges;
// Unix only: its test runs a git shim script (testkit's write_git_path_shim) in a child.
#[cfg(unix)]
mod cap_mismatch_race;
mod save_cases;
mod save_rule_cases;
mod save_from_snapshot_cases;
mod save_repair;
// Unix only: its test runs a git shim script (testkit's write_git_path_shim) in a child.
#[cfg(unix)]
mod save_race;
// Unix only: its test runs a git shim script (testkit's write_git_path_shim) in a child.
#[cfg(unix)]
mod sizing_none;
mod attempts;
mod saved_state_cases;
