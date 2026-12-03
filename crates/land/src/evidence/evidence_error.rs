//! EvidenceError: why record_evidence was refused. A bare type; evidence_error_display_tests exercises each variant's
//! text, evidence_error_source_tests its source.

use gitio::GitError;
use oplog::OplogError;

/// A record_evidence refusal. Debug only: OplogError is neither Clone nor Eq.
#[derive(Debug)]
pub enum EvidenceError {
    /// The name is not lowercase ASCII letters, digits and `-`, 1 to 40 characters; git was not run.
    BadName { name: String },
    /// The detail holds a line break; a detail is one line. Git was not run.
    BadDetail { detail: String },
    /// A git run failed: reading the commit or the standing record, or writing the record's objects.
    Git(GitError),
    /// Creating the ref through the op log failed.
    Oplog(OplogError),
}
