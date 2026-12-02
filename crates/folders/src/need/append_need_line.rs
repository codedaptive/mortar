//! Appends one widening's line to needs.jsonl and syncs it to disk.
//! No unit test: it writes a real file; encode_need_line_tests covers the text. tests/folders/need.rs covers the
//! first append creating the file, each widening adding exactly one line, and an append after
//! a garbage line.

use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use super::{encode_need_line, needs_path, NeedRecord};
use crate::make::FolderError;

/// Writes encode_need_line(`r`) and "\n" with O_APPEND in one write, preceded by a "\n" when the file's last byte
/// is not one (a torn tail, so the new line starts on a line of its own), fsyncs the file, then (on Unix) the
/// `<common>/wuji/` folder.
pub(crate) fn append_need_line(common: &Path, r: &NeedRecord) -> Result<(), FolderError> {
    let path = needs_path(common);
    let folder = path.parent().unwrap_or(common);
    std::fs::create_dir_all(folder).map_err(|source| io(folder.to_path_buf(), source))?;
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(&path)
        .map_err(|source| io(path.clone(), source))?;
    let last = last_byte(&mut file).map_err(|source| io(path.clone(), source))?;
    let lead = if matches!(last, Some(b) if b != b'\n') { "\n" } else { "" };
    file.write_all(format!("{lead}{}\n", encode_need_line(r)).as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|source| io(path.clone(), source))?;
    // A file's fsync does not make its directory entry durable: without syncing the folder, a log file
    // created by this append could vanish in a crash. Done on every append; it is one cheap call. Unix only:
    // std's open of a folder is refused on Windows (Access denied); there the file's own sync_all is the
    // durability step, and NTFS journals the folder's entries itself.
    #[cfg(unix)]
    File::open(folder)
        .and_then(|dir| dir.sync_all())
        .map_err(|source| io(folder.to_path_buf(), source))?;
    Ok(())
}

/// The file's last byte, None when it is empty.
fn last_byte(file: &mut File) -> std::io::Result<Option<u8>> {
    if file.metadata()?.len() == 0 {
        return Ok(None);
    }
    file.seek(SeekFrom::End(-1))?;
    let mut last = [0u8; 1];
    file.read_exact(&mut last)?;
    Ok(Some(last[0]))
}

fn io(path: PathBuf, source: std::io::Error) -> FolderError {
    FolderError::Io { path, source }
}
