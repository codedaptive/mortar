//! The folders zone's integration tests.
//! index_tree_moves: move_folder with an index tree.
//! build_output: copy-on-write build output in request folders.
//! attempts_make, attempts_keep, attempts_drop, attempts_remove, attempts_sweep (fixtures in attempt_support):
//! the attempt folder lifecycle; attempts_remake, attempts_remake_refusals and the orphan cases: remaking attempts.
//! root_files: top-level files given as folder paths.
//! zone_paths: set_zone_paths replacing a zone folder's sparse paths.
//! shim_verbs: git shim argument word selection.
//! Real gitio worktrees, oplog transactions/locks and OS disk queries in disposable TestRepo fixtures.
#[path = "../support/mod.rs"]
mod support;
mod partner_base;
mod make;
mod build_output;
mod repeat;
mod need;
mod guards;
mod move_support;
mod moves;
mod index_tree_support;
mod index_tree_moves;
mod maintenance_support;
mod removal;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
mod sweeps;
mod sweeps_replayed;
mod disk_cases;
mod attempt_support;
mod attempts_make;
mod attempts_keep;
mod attempts_drop;
mod attempts_remove;
mod attempts_sweep;
mod attempts_remake;
mod attempts_remake_refusals;
mod root_files;
mod zone_paths;
// Unix only: runs GIT_WORDS under /bin/sh, the git shim script's shell.
#[cfg(unix)]
mod shim_verbs;
