use std::path::PathBuf;

/// The fixture repository a `shim_child` child works in, from MORTAR_CHILD_REPO.
pub fn child_repo() -> PathBuf {
    std::env::var_os("MORTAR_CHILD_REPO").expect("MORTAR_CHILD_REPO is set only in a shim_child child").into()
}
