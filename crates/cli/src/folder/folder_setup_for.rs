//! What every folders make call of `ccwuji folder` is given besides its names and paths.

use std::path::PathBuf;

use folders::{FolderSetup, SweepEstimate, SystemFreeDisk};
use gitio::Git;
use oplog::KillPidProbe;

use crate::config::Config;

/// The folder (or attempts' directory) `path`, the config's floor_bytes, free disk asked of the system by folders'
/// SystemFreeDisk with no program run (on macOS the volume's available capacity for important usage, on Windows
/// GetDiskFreeSpaceExW, on every other Unix statvfs), lock holders probed by kill (KillPidProbe), and `actor` for
/// every op logged. The sweep figure is 0 bytes with the reason "not measured by ccwuji folder": ccwuji folder does
/// not measure what a sweep would free.
pub fn folder_setup_for<'a>(git: &'a Git, path: PathBuf, config: &Config, actor: &str) -> FolderSetup<'a> {
    FolderSetup {
        git,
        path,
        floor_bytes: config.floor_bytes,
        sweep: SweepEstimate { bytes: 0, reason: Some("not measured by ccwuji folder".to_string()) },
        disk: &SystemFreeDisk,
        pids: &KillPidProbe,
        actor: actor.to_string(),
    }
}
