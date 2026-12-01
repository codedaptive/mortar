//! Free disk on Windows, which has no `df`: GetDiskFreeSpaceExW's figure for the bytes free to the caller.
//! `unsafe` because it is an FFI call into the Windows API; the SAFETY note at the call says what holds.
//! No unit test: it asks a real volume. Covered by the integration group: free_bytes on the test's temp folder
//! answers a positive figure.

use std::io;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

/// The bytes available to this user on the volume holding `path`; Err names the call, the path and the Windows
/// error when the call fails.
pub(crate) fn free_bytes_available_to_caller(path: &Path) -> Result<u64, String> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut free: u64 = 0;
    // SAFETY: `wide` is a NUL-terminated UTF-16 string that outlives the call; `free` is a valid u64 the call
    // writes; the two figures not asked for are null, which the API accepts.
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, ptr::null_mut(), ptr::null_mut()) };
    if ok == 0 {
        return Err(format!(
            "GetDiskFreeSpaceExW on {} failed: {}",
            path.display(),
            io::Error::last_os_error()
        ));
    }
    Ok(free)
}
