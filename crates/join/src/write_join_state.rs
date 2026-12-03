//! write_join_state: writes wuji-join.json into a folder's git dir, whole or not at all.
//! No unit test: it writes and renames real files; encode_join_state_tests covers the text. Integration tests are
//! to cover: the file holds exactly the text given; writing again replaces it; no `wuji-join.json.tmp` is left
//! beside it after a write that succeeds. A temp path that cannot be written is refused as StateWrite naming the
//! temp file (tests/resolution/unusual_paths.rs: resolve_reports_the_unwritable_join_state_temp_path). A failed
//! rename is refused as StateWrite naming `wuji-join.json`, and the temp file is left behind.

use crate::join_state_path::join_state_path;
use crate::JoinRunError;
use std::path::{Path, PathBuf};

/// Writes `text` to `wuji-join.json.tmp` in `git_dir`, then renames it over `wuji-join.json`, so a reader
/// finds the old state or the new one, never a torn one. Returns the path of `wuji-join.json`.
pub(crate) fn write_join_state(git_dir: &Path, text: &str) -> Result<PathBuf, JoinRunError> {
    let path = join_state_path(git_dir);
    let temp = git_dir.join("wuji-join.json.tmp");
    std::fs::write(&temp, text).map_err(|source| JoinRunError::StateWrite { path: temp.clone(), source })?;
    std::fs::rename(&temp, &path).map_err(|source| JoinRunError::StateWrite { path: path.clone(), source })?;
    Ok(path)
}
