//! A `git` for the front of a child's PATH; tests/path_shim.rs covers it.

use crate::{real_git, write_git_shim};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// Writes an executable `<folder>/git`: a preamble, then `body`; returns its path. The preamble
/// sets `$real_git` to real_git(), found now, so bodies end `exec "$real_git" "$@"` and never call
/// bare `git` (which would find the shim again); and defines `has_arg <verb> "$@"`, true when
/// `<verb>` is any argument, wherever `-C` or `-c` options put it. Pair with path_with_first.
pub fn write_git_path_shim(folder: &Path, body: &[u8]) -> io::Result<PathBuf> {
    let mut script = b"#!/bin/sh\nset -eu\nreal_git=".to_vec();
    script.extend(sh_quote(&real_git()));
    script.extend(b"\nhas_arg() {\n  want=$1\n  shift\n  for arg in \"$@\"; do\n    if [ \"$arg\" = \"$want\" ]; then return 0; fi\n  done\n  return 1\n}\n");
    script.extend(body);
    let shim = folder.join("git");
    write_git_shim(&shim, &script)?;
    Ok(shim)
}

/// `path` as one single-quoted sh word: each `'` becomes `'\''`.
fn sh_quote(path: &Path) -> Vec<u8> {
    let mut quoted = b"'".to_vec();
    for &byte in path.as_os_str().as_bytes() {
        if byte == b'\'' {
            quoted.extend(b"'\\''");
        } else {
            quoted.push(byte);
        }
    }
    quoted.push(b'\'');
    quoted
}
