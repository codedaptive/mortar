//! Where a PATH kill shim stops a worker's selected git call; tests/path_kill_shim.rs and
//! tests/path_first_call_kill_shim.rs cover both points.

/// Before: the selected call never runs. After: it runs, then the worker is killed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KillPoint {
    Before,
    After,
}
