//! tracer logs every git argument list to a file beside itself.

use super::shim_folder::shim_folder;
use crate::fixture::Fixture;
use std::path::PathBuf;
use testkit::write_git_path_shim;

/// The folder of a `git` that appends every run's argument list, one run per line, to the log it answers with, a
/// file beside it.
pub fn tracer(fx: &Fixture) -> (PathBuf, PathBuf) {
    let folder = shim_folder(fx, "trace-shim");
    let script = b"log=\"${0%/*}/git-calls\"\n\
        printf '%s\\037' \"$@\" >>\"$log\"\n\
        printf '\\n' >>\"$log\"\n\
        exec \"$real_git\" \"$@\"\n";
    write_git_path_shim(&folder, script).unwrap();
    let log = folder.join("git-calls");
    (folder, log)
}
