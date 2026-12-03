//! Free disk on macOS: the folder's volume available capacity for important usage, asked of the folder's URL
//! (the resource key NSURLVolumeAvailableCapacityForImportantUsageKey), which counts what macOS frees on demand.
//! `unsafe` because it is FFI into CoreFoundation: std has no volume capacity call, and no crate is needed since
//! the framework ships with macOS, so this file declares the calls itself. It holds all of the crate's
//! CoreFoundation `unsafe`; each call's SAFETY note says what holds.
//! No unit test: it only asks a real volume; tests/folders/guards.rs covers it through SystemFreeDisk.

use std::ffi::{c_char, c_void, CStr};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr;

/// CoreFoundation's types, values and declarations, from the headers each group names.
mod sys {
    use std::ffi::{c_char, c_ulong, c_void};

    // <CoreFoundation/CFBase.h>: a CFTypeRef (and a CFStringRef, CFURLRef, CFNumberRef or CFErrorRef) is a
    // `*const c_void`, a CFIndex an `isize`, a Boolean a `u8`, a CFTypeID an unsigned long.
    // <CoreFoundation/CFNumber.h>: CFNumberType is a CFIndex enum.
    pub(super) const K_CF_NUMBER_SINT64_TYPE: isize = 4;
    // <CoreFoundation/CFString.h>: CFStringEncoding is a UInt32.
    pub(super) const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        // <CoreFoundation/CFBase.h>
        pub(super) fn CFGetTypeID(cf: *const c_void) -> c_ulong;
        pub(super) fn CFRelease(cf: *const c_void);
        // <CoreFoundation/CFURL.h>
        pub(super) static kCFURLVolumeAvailableCapacityForImportantUsageKey: *const c_void;
        pub(super) fn CFURLCreateFromFileSystemRepresentation(
            allocator: *const c_void,
            buffer: *const u8,
            buf_len: isize,
            is_directory: u8,
        ) -> *const c_void;
        pub(super) fn CFURLCopyResourcePropertyForKey(
            url: *const c_void,
            key: *const c_void,
            property_value_type_ref_ptr: *mut *const c_void,
            error: *mut *const c_void,
        ) -> u8;
        // <CoreFoundation/CFNumber.h>
        pub(super) fn CFNumberGetTypeID() -> c_ulong;
        pub(super) fn CFNumberGetValue(number: *const c_void, the_type: isize, value_ptr: *mut c_void) -> u8;
        // <CoreFoundation/CFError.h>
        pub(super) fn CFErrorCopyDescription(err: *const c_void) -> *const c_void;
        // <CoreFoundation/CFString.h>
        pub(super) fn CFStringGetLength(the_string: *const c_void) -> isize;
        pub(super) fn CFStringGetMaximumSizeForEncoding(length: isize, encoding: u32) -> isize;
        pub(super) fn CFStringGetCString(
            the_string: *const c_void,
            buffer: *mut c_char,
            buffer_size: isize,
            encoding: u32,
        ) -> u8;
    }
}

/// A CoreFoundation object this file owns (from a Create or Copy call, or written to an out-parameter by one),
/// released when it goes out of scope; null owns nothing.
struct Owned(*const c_void);

impl Drop for Owned {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the pointer came from a Create or Copy call, so this file holds one reference to release.
            unsafe { sys::CFRelease(self.0) }
        }
    }
}

/// The bytes the volume holding `path` has available for important usage. Err names the path and what the system
/// said when it gives no figure, gives an error, or gives something that is not a non-negative number.
pub(crate) fn volume_available_capacity(path: &Path) -> Result<u64, String> {
    let fail = |why: &str| format!("volume available capacity for {}: {why}", path.display());
    let bytes = path.as_os_str().as_bytes();
    let len = isize::try_from(bytes.len()).map_err(|_| fail("the path is longer than CoreFoundation takes"))?;
    // SAFETY: `bytes` is valid for `len` bytes and outlives the call, which copies them; a null allocator is the
    // default allocator.
    let url = Owned(unsafe {
        sys::CFURLCreateFromFileSystemRepresentation(ptr::null(), bytes.as_ptr(), len, u8::from(path.is_dir()))
    });
    if url.0.is_null() {
        return Err(fail("the system made no URL of the path"));
    }
    let mut value: *const c_void = ptr::null();
    let mut error: *const c_void = ptr::null();
    // SAFETY: `url` is a live CFURL; the key is CoreFoundation's own constant; `value` and `error` are valid
    // out-pointers, each written with an object this file then owns or left null.
    let ok = unsafe {
        sys::CFURLCopyResourcePropertyForKey(
            url.0,
            sys::kCFURLVolumeAvailableCapacityForImportantUsageKey,
            &mut value,
            &mut error,
        )
    };
    let (value, error) = (Owned(value), Owned(error));
    if ok == 0 {
        return Err(fail(&description(&error)));
    }
    if value.0.is_null() {
        return Err(fail("the system gave no figure"));
    }
    // SAFETY: `value` is a live CoreFoundation object; asking its type ID and CFNumber's only reads.
    if unsafe { sys::CFGetTypeID(value.0) != sys::CFNumberGetTypeID() } {
        return Err(fail("the system's figure is not a number"));
    }
    let mut figure: i64 = 0;
    // SAFETY: `value` is a live CFNumber; `figure` is a valid i64 for the SInt64 type asked.
    let exact = unsafe {
        sys::CFNumberGetValue(value.0, sys::K_CF_NUMBER_SINT64_TYPE, ptr::addr_of_mut!(figure).cast::<c_void>())
    };
    if exact == 0 {
        return Err(fail("the system's figure does not fit a 64-bit integer"));
    }
    u64::try_from(figure).map_err(|_| fail(&format!("the system's figure is negative ({figure})")))
}

/// The CFError's description, or a line saying the system gave none.
fn description(error: &Owned) -> String {
    if error.0.is_null() {
        return "the system failed and gave no error".to_string();
    }
    // SAFETY: `error` is a live CFError; the description is a new CFString this file owns.
    let text = Owned(unsafe { sys::CFErrorCopyDescription(error.0) });
    if text.0.is_null() {
        return "the system's error has no description".to_string();
    }
    // SAFETY: `text` is a live CFString; both calls only read it.
    let size = unsafe {
        sys::CFStringGetMaximumSizeForEncoding(sys::CFStringGetLength(text.0), sys::K_CF_STRING_ENCODING_UTF8)
    }
    .checked_add(1);
    // An answer that overflows with the NUL's byte, or a size below 1, makes no buffer.
    let Some((size, Ok(room @ 1..))) = size.map(|size| (size, usize::try_from(size))) else {
        return "the system's error description is too long to read".to_string();
    };
    let mut buffer = vec![0u8; room];
    // SAFETY: `buffer` holds exactly `size` writable bytes, room for the UTF-8 text and its NUL; the call writes
    // no more than `size`.
    let copied = unsafe {
        sys::CFStringGetCString(text.0, buffer.as_mut_ptr().cast::<c_char>(), size, sys::K_CF_STRING_ENCODING_UTF8)
    };
    match CStr::from_bytes_until_nul(&buffer) {
        Ok(c) if copied != 0 => c.to_string_lossy().into_owned(),
        _ => "the system's error description could not be read".to_string(),
    }
}
