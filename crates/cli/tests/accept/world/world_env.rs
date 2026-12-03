//! The whole environment of every git and `ccwuji` child the drive runs, and of the guard hooks under them.

use std::ffi::{OsStr, OsString};
use std::path::Path;

/// PATH as given; HOME and USERPROFILE the throwaway root; TMPDIR, TMP and TEMP `tmp`, a throwaway folder outside
/// the root, so what a child leaves there (ccvcslib's git-slots folder) never lands in the root beside the
/// repositories; no global or system git config (a global core.hooksPath would otherwise leak in); C locale and no
/// terminal prompts, so output is plain.
/// The author and committer come from each repository's own config (world_new writes them), never from this
/// environment.
/// Nothing else: callers env_clear first, so nothing of the caller's environment reaches the child.
pub fn world_env(root: &Path, tmp: &Path, path: &OsStr) -> Vec<(OsString, OsString)> {
    let fixed = [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("LC_ALL", "C"),
        ("GIT_TERMINAL_PROMPT", "0"),
    ];
    let mut env = vec![
        (OsString::from("PATH"), path.to_os_string()),
        (OsString::from("HOME"), root.as_os_str().to_os_string()),
        (OsString::from("USERPROFILE"), root.as_os_str().to_os_string()),
        (OsString::from("TMPDIR"), tmp.as_os_str().to_os_string()),
        (OsString::from("TMP"), tmp.as_os_str().to_os_string()),
        (OsString::from("TEMP"), tmp.as_os_str().to_os_string()),
    ];
    env.extend(fixed.iter().map(|(key, value)| (OsString::from(key), OsString::from(value))));
    env
}
