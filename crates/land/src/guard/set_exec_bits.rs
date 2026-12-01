//! set_exec_bits: set a hook's mode through its open handle, on unix only. It has no sibling unit test: on unix it
//! changes a real file's mode, which is integration ground, and elsewhere it does nothing that could fail.
//! tests/land_rit/guard_installation.rs checks the mode on both hooks (on unix).

use std::fs::File;
use std::io;

/// Sets `mode` on `file` through the open handle.
#[cfg(unix)]
pub(super) fn set_exec_bits(file: &File, mode: u32) -> io::Result<()> {
    use std::fs::Permissions;
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(Permissions::from_mode(mode))
}

/// Sets nothing.
#[cfg(not(unix))]
pub(super) fn set_exec_bits(_file: &File, _mode: u32) -> io::Result<()> {
    // Windows has no exec bit; git for Windows runs the #!/bin/sh hook with its own sh (SPEC-platforms
    // "On Windows" 4, SPEC-land 06).
    Ok(())
}
