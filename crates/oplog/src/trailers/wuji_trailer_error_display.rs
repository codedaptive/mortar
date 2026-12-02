//! How a Wuji trailer failure reads: git's failure, or the change ID refusal as it is.

use std::fmt;

use super::WujiTrailerError;

impl fmt::Display for WujiTrailerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WujiTrailerError::Git(e) => write!(f, "git trailers failed: {e}"),
            WujiTrailerError::ChangeId(e) => write!(f, "{e}"),
        }
    }
}
