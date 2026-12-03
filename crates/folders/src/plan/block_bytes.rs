//! A count of blocks times the block size, in bytes: statvfs's free-disk figure (f_bavail * f_frsize).

/// `blocks * block_size`, saturating at u64::MAX. A true figure past u64::MAX is above any floor, so the saturated
/// figure lets in exactly the folders the true figure would, and refuses none it would let in.
// Only statvfs_free_bytes calls it, on the Unixes other than macOS; it is compiled everywhere so its unit test runs
// on every platform.
#[cfg_attr(any(target_os = "macos", windows), allow(dead_code))]
pub(crate) fn block_bytes(blocks: u64, block_size: u64) -> u64 {
    blocks.saturating_mul(block_size)
}
