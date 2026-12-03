//! Free disk on every Unix but macOS: statvfs(3)'s blocks available to the caller times its fragment size
//! (f_bavail * f_frsize).
//! It holds the crate's one statvfs `unsafe` call: std has no statvfs, so the call goes through libc's FFI binding;
//! the SAFETY notes say what holds.
//! No unit test: it only asks a real volume; tests/folders/guards.rs covers it through
//! SystemFreeDisk on every Unix but macOS; block_bytes_tests covers the multiply.

use std::ffi::CString;
use std::io;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use super::block_bytes;

/// The bytes available to this user on the volume holding `path`; Err names the path and the system's error when
/// statvfs cannot answer, and the path when it holds a NUL byte.
// u64::from: f_bavail and f_frsize are u64 on some targets (a useless conversion there) and narrower on others.
#[allow(clippy::useless_conversion)]
pub(crate) fn statvfs_free_bytes(path: &Path) -> Result<u64, String> {
    let c_path = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| format!("statvfs on {}: the path holds a NUL byte", path.display()))?;
    let mut stat = MaybeUninit::<libc::statvfs>::zeroed();
    // SAFETY: `c_path` is a valid NUL-terminated string that outlives the call, and `stat` points to writable memory
    // the size of a statvfs.
    if unsafe { libc::statvfs(c_path.as_ptr(), stat.as_mut_ptr()) } != 0 {
        return Err(format!("statvfs on {}: {}", path.display(), io::Error::last_os_error()));
    }
    // SAFETY: every field of `stat` started as zero, which is a valid statvfs (its fields are all integers), and an
    // answer of 0 means statvfs wrote the fields POSIX defines.
    let stat = unsafe { stat.assume_init() };
    Ok(block_bytes(u64::from(stat.f_bavail), u64::from(stat.f_frsize)))
}
