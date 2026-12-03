//! folder_excludes: the excludes a folder form's snapshot passes to gitio's snapshot_tree_excluding.

use crate::git_path_text::git_path_text;
use crate::refused_file::RefusedFile;
use crate::snapshot_error::SnapshotError;
use gitio::Exclude;

/// Build output kept out of every snapshot, as folder names left out at any depth.
const BUILT_IN: [&str; 3] = ["target", "node_modules", ".build"];

/// The built-in folders in order, then each of `folders` in order as a folder, skipping a name already listed,
/// then each refused path as one exact path with '/' separators (git_path_text), in order. A refused path that is
/// not UTF-8 cannot be passed to git, so it fails with PathNotUtf8 naming it.
pub(crate) fn folder_excludes(folders: &[String], refused: &[RefusedFile]) -> Result<Vec<Exclude>, SnapshotError> {
    let mut excludes: Vec<Exclude> = BUILT_IN.iter().map(|name| Exclude::Folder(name.to_string())).collect();
    for name in folders {
        let folder = Exclude::Folder(name.clone());
        if !excludes.contains(&folder) {
            excludes.push(folder);
        }
    }
    for file in refused {
        let path = git_path_text(&file.path).ok_or_else(|| SnapshotError::PathNotUtf8 { path: file.path.clone() })?;
        excludes.push(Exclude::Path(path));
    }
    Ok(excludes)
}
