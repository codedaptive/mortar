//! LandingStateError: why the landing state could not be found, read, written or removed. A bare type;
//! landing_state_error_display_tests and landing_state_error_source_tests exercise each variant.

use std::io;
use std::path::PathBuf;

/// A failure finding the landing state (a git run) or on `<common>/mortar/landing.json` (or its temp file), naming
/// the path. Debug only: io::Error is neither Clone nor Eq.
#[derive(Debug)]
pub enum LandingStateError {
    /// A git run needed to find the landing state failed (today: finding the common dir); the path is the repository
    /// git ran in.
    Git { path: PathBuf, source: gitio::GitError },
    /// The file exists but could not be read (a file that is not UTF-8 included).
    Read { path: PathBuf, source: io::Error },
    /// The file's text is not in the layout encode_landing_state writes; the reason says where.
    Corrupt { path: PathBuf, reason: String },
    /// The state folder, the temp file or the rename over the file failed; the path is the one that failed.
    Write { path: PathBuf, source: io::Error },
    /// The file exists but could not be removed.
    Remove { path: PathBuf, source: io::Error },
}
