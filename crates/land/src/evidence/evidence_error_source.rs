//! EvidenceError as a std error: its source is the wrapped git or op log error.

use crate::evidence::EvidenceError;

impl std::error::Error for EvidenceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            EvidenceError::Git(e) => Some(e),
            EvidenceError::Oplog(e) => Some(e),
            EvidenceError::BadName { .. } | EvidenceError::BadDetail { .. } => None,
        }
    }
}
