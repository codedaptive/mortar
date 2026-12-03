//! Reads needs.jsonl from a repository's git common dir.
//! No unit test: it reads a file; parse_need_log_tests covers the text. tests/folders/need.rs covers a missing file
//! read as an empty log and a garbage line counted unreadable.

use std::path::Path;

use super::{needs_path, parse_need_log, NeedLog};
use crate::make::FolderError;

/// parse_need_log of the file at needs_path(`common`); an empty log when there is no file. The bytes are read
/// lossily, so a byte that is not UTF-8 spoils only its own line, which then counts as unreadable.
pub(crate) fn read_need_log(common: &Path) -> Result<NeedLog, FolderError> {
    let path = needs_path(common);
    match std::fs::read(&path) {
        Ok(bytes) => Ok(parse_need_log(&String::from_utf8_lossy(&bytes))),
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(NeedLog::default()),
        Err(source) => Err(FolderError::Io { path, source }),
    }
}
