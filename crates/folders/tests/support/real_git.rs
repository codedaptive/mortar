use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

/// The real git: the first absolute PATH entry holding an executable file named `git`.
/// Resolved in the parent, so a shim named `git` first on a child's PATH can exec the real one without calling itself.
pub fn real_git() -> PathBuf {
    let path = std::env::var_os("PATH").unwrap_or_default();
    std::env::split_paths(&path)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("git"))
        .find(|candidate| {
            candidate.metadata().is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
        .unwrap_or_else(|| panic!("no executable git on an absolute PATH entry: {}", path.to_string_lossy()))
}
