//! The world's PATH: cargo's own build output folder, which holds the `ccwuji` it built, then the drive's PATH. The
//! drive and the guard hooks run `ccwuji` as cargo builds it. Pure: World::new passes it the built path and the
//! drive's PATH.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// `ccwuji`'s folder, then every entry of `drive_path` in order. An error, never a panic, when `ccwuji` has no
/// folder, or when that folder cannot be a PATH entry (it holds the separator).
pub fn world_bin_path(ccwuji: &Path, drive_path: &OsStr) -> Result<OsString, String> {
    let bin = ccwuji.parent().ok_or_else(|| format!("the built ccwuji has no folder: {}", ccwuji.display()))?;
    std::env::join_paths(std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(drive_path)))
        .map_err(|error| format!("{} cannot be a PATH entry: {error}", bin.display()))
}
