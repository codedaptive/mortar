//! Free disk as the OS reports it. On Unix: runs `df -P -k <path>`; read_df_available reads the output. On
//! Windows, which has no `df`: free_bytes_available_to_caller asks GetDiskFreeSpaceExW.
//! No unit test: it asks a real volume. Covered by the integration group: free_bytes on the test's temp folder
//! answers a positive figure.

use std::path::Path;
// Only the df path runs a program and reads its output; Windows has no df.
#[cfg(not(windows))]
use std::process::Command;

// Windows has no df: it asks the system instead.
#[cfg(windows)]
use super::free_bytes_available_to_caller;
// Only the df path reads df's output; Windows has no df.
#[cfg(not(windows))]
use super::read_df_available;
use super::FreeDisk;

/// The free-disk answer that asks the OS: `df` on Unix, GetDiskFreeSpaceExW on Windows.
pub struct DfFreeDisk;

impl FreeDisk for DfFreeDisk {
    /// On Unix, Err when df cannot be run, or exits non-zero (with its stderr), or prints output that
    /// read_df_available refuses. On Windows, Err when GetDiskFreeSpaceExW fails (with the Windows error).
    fn free_bytes(&self, path: &Path) -> Result<u64, String> {
        // Windows has no df.
        #[cfg(windows)]
        return free_bytes_available_to_caller(path);
        // Unix asks df.
        #[cfg(not(windows))]
        return df_free_bytes(path);
    }
}

// Windows has no df.
#[cfg(not(windows))]
fn df_free_bytes(path: &Path) -> Result<u64, String> {
    let out = Command::new("df")
        .arg("-P")
        .arg("-k")
        .arg(path)
        .output()
        .map_err(|e| format!("cannot run df: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "df -P -k {} exited with {}: {}",
            path.display(),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    read_df_available(&out.stdout)
}
