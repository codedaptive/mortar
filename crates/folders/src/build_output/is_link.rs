//! Whether a name looked at without following it is a link, which the by-path looks never follow.
//! No unit test: it needs real metadata; tests/folders/build_output.rs covers it through clone_build_dirs.

use std::fs::Metadata;

/// True when `meta` (from symlink_metadata) is a symlink, and on Windows also when it is any reparse point: a junction
/// or any other reparse point is never followed, since file_type() is not trusted to call every junction a symlink.
pub(crate) fn is_link(meta: &Metadata) -> bool {
    // Windows only: reparse points (junctions among them) are links that Unix does not have.
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // <winnt.h> FILE_ATTRIBUTE_REPARSE_POINT.
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    meta.file_type().is_symlink()
}
