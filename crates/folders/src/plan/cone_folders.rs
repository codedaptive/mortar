//! The folders handed to git's cone-mode commands for a cone (SPEC-folders, "What goes to git's cone").

use gitio::PathKind;

/// The folders git's cone mode is given for `cone`. Git's cone-mode sparse-checkout set and add take folders only
/// (a file once the index is filled is refused: "'<path>' is not a directory").
///
/// `kind_of` is asked once for every path. A top-level file is left out, since cone mode always checks out the
/// top-level files. A nested file is replaced by its parent folder. Any other path (a folder, a gitlink, or None:
/// absent from the tree) goes as it is. Each folder is kept once, in the order first met. The result may be
/// empty. The first error from `kind_of` is returned at once, and nothing more is asked.
pub(crate) fn cone_folders<E>(
    cone: &[String],
    mut kind_of: impl FnMut(&str) -> Result<Option<PathKind>, E>,
) -> Result<Vec<String>, E> {
    let mut folders: Vec<String> = Vec::new();
    for path in cone {
        let folder = match (kind_of(path)?, path.rsplit_once('/')) {
            (Some(PathKind::File), None) => continue,
            (Some(PathKind::File), Some((parent, _))) => parent,
            _ => path.as_str(),
        };
        if !folders.iter().any(|f| f == folder) {
            folders.push(folder.to_string());
        }
    }
    Ok(folders)
}
