use std::path::PathBuf;

/// The fixture repository a `shim_child` child works in, from WUJI_CHILD_REPO.
pub fn child_repo() -> PathBuf {
    std::env::var_os("WUJI_CHILD_REPO").expect("WUJI_CHILD_REPO is set only in a shim_child child").into()
}
