//! Every widening recorded in a repository's needs.jsonl.
//! No unit test: it runs git and reads a file; covered by tests/folders/need.rs (a missing file, widenings, a
//! garbage line counted unreadable).

use gitio::Git;

use super::{read_need_log, NeedLog};
use crate::make::FolderError;

/// The needs log of the repository `git` runs in, read from its git common dir: every line that parses, in file
/// order, and how many do not. Takes no lock: need appends whole lines in one write each, and a torn last line
/// counts as unreadable.
pub fn need_records(git: &Git) -> Result<NeedLog, FolderError> {
    read_need_log(&git.common_dir().map_err(FolderError::Git)?)
}
