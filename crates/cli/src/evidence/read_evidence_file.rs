//! read_evidence_file: the file `ccwuji evidence add --file <path>` attaches, read whole before the lock is taken.
//! No sibling test: it reads a real file.
//! crates/cli/tests/land_runs/land_flow/evidence_add.rs covers it through the binary: --file recording the base name
//! and size with the bytes stored as `attachment`, and an unreadable path exit 2 with nothing written.

use std::path::Path;

use land::EvidenceFile;

/// `path`, relative to `cwd` unless absolute, read whole: the file's name (the path's last part) and its bytes. The
/// Err is the usage reason: a path with no file name (or one that is not UTF-8), or a file that cannot be read.
pub fn read_evidence_file(cwd: &Path, path: &str) -> Result<EvidenceFile, String> {
    let Some(name) = Path::new(path).file_name().and_then(|name| name.to_str()) else {
        return Err(format!("--file {path:?} names no file"));
    };
    let bytes = std::fs::read(cwd.join(path)).map_err(|error| format!("--file {path:?} cannot be read: {error}"))?;
    Ok(EvidenceFile { name: name.to_string(), bytes })
}
