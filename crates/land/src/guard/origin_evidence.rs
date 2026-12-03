//! OriginEvidence: what the caller read with git for one input line moving the origin branch. A bare type;
//! guard_decide_with_evidence_tests exercises it, and tests/guard_zit/evidence.rs reads it from a real repository.

use gitio::Oid;

/// The line moves the origin branch from `old` (None when git wrote the all-zero oid) to `new`. `backward`: `new`
/// is an ancestor of `old`, so the move is not onto a commit past `old`. `names`: the names of the readable
/// evidence records of `new`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OriginEvidence {
    pub old: Option<Oid>,
    pub new: Oid,
    pub backward: bool,
    pub names: Vec<String>,
}
