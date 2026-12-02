//! The built ccwuji binary across kits, with folders, snapshot, join, land, gitio and oplog below cli and
//! real Git, against throwaway repositories: bisect_backup, after_publish, snapshot_overlap_disk_sweep,
//! undo_save_join_resolve and mr 0.3.0 compatibility. The flow fixtures build on each other in this target.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod bisect_backup;
mod after_publish;
mod snapshot_overlap_disk_sweep;
mod undo_save_join_resolve;
mod rename_030;
