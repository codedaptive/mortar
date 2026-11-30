use crate::fixture::Fixture;
use std::path::PathBuf;

/// An empty folder `name` in the fixture repository's .git.
pub(super) fn shim_folder(fx: &Fixture, name: &str) -> PathBuf {
    let folder = fx.common.join(name);
    std::fs::create_dir(&folder).unwrap();
    folder
}
