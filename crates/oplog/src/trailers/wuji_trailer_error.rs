//! Every way reading Wuji's trailers can fail.
//! A bare type; wuji_trailer_error_display_tests and wuji_trailer_error_source_tests exercise each
//! variant.

use gitio::GitError;

use crate::change_id::ChangeIdError;

/// A failure reading a message's Wuji trailers.
#[derive(Debug)]
pub enum WujiTrailerError {
    /// git could not read the message's trailers.
    Git(GitError),
    /// A Wuji-Change-Id trailer, or its old spelling Mortar-Change-Id, is not a change ID.
    ChangeId(ChangeIdError),
}
