//! Where a PATH kill shim stops a worker's ref update; tests/path_kill_shim.rs covers both points.

/// Before: the selected ref update never runs. After: it runs, then the worker is killed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KillPoint {
    Before,
    After,
}
