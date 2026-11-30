//! excludes_for_vcs: gitio's excludes as ccvcslib's, for question 57 (`files_as_tree`).

use crate::Exclude;

/// One ccvcslib exclude per gitio exclude, in order, of the same kind and with the same text.
pub(crate) fn excludes_for_vcs(excludes: &[Exclude]) -> Vec<ccvcslib::Exclude> {
    excludes
        .iter()
        .map(|exclude| match exclude {
            Exclude::Folder(name) => ccvcslib::Exclude::Folder(name.clone()),
            Exclude::Path(path) => ccvcslib::Exclude::Path(path.clone()),
        })
        .collect()
}
