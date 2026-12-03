//! Free disk as the system reports it, asked of the system itself: no program is run and no output is read.
//! No unit test: it asks a real volume. tests/folders/guards.rs covers it: free_bytes on a throwaway folder answers
//! a positive figure, and on a missing path refuses naming the path.

use std::path::Path;

#[cfg(windows)]
use super::free_bytes_available_to_caller;
#[cfg(all(unix, not(target_os = "macos")))]
use super::statvfs_free_bytes;
#[cfg(target_os = "macos")]
use super::volume_available_capacity;
use super::FreeDisk;

/// The free-disk answer that asks the system for the space on the folder's volume the caller may use: on macOS the
/// volume's available capacity for important usage (space macOS frees on demand included), on Windows
/// GetDiskFreeSpaceExW's bytes free to the caller, on every other Unix statvfs's f_bavail * f_frsize.
pub struct SystemFreeDisk;

impl FreeDisk for SystemFreeDisk {
    /// Err names the path asked (and the system's error, where the system gave one) when it cannot answer; never a
    /// guessed figure.
    fn free_bytes(&self, path: &Path) -> Result<u64, String> {
        #[cfg(target_os = "macos")]
        return volume_available_capacity(path);
        #[cfg(windows)]
        return free_bytes_available_to_caller(path);
        #[cfg(all(unix, not(target_os = "macos")))]
        return statvfs_free_bytes(path);
    }
}
