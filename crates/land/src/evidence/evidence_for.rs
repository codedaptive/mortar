//! evidence_for: every evidence record of one commit. No unit test: it lists refs and reads objects with git;
//! read_evidence_ref's header names what covers each record's reading. tests/evidence_zit (recording.rs) covers it: a
//! record read back with every field, and a record whose evidence.json is garbage listed as unreadable.

use crate::evidence::{evidence_prefix, read_evidence_ref, EvidenceEntry};
use gitio::{Git, GitError, Oid};

/// Each ref under `refs/wuji/evidence/<commit>/`, in git's order, read by read_evidence_ref against `commit` and its
/// tree. When `commit` names no commit, every record is unreadable. Only listing the refs, or resolving `commit` and
/// reading its tree, fails the whole answer; a record that cannot be read is that record Unreadable.
pub fn evidence_for(git: &Git, commit: &Oid) -> Result<Vec<EvidenceEntry>, GitError> {
    let refs = git.list_refs(&evidence_prefix(commit))?;
    if refs.is_empty() {
        return Ok(Vec::new());
    }
    let tree = match git.rev_parse(commit.as_str())? {
        Some(_) => Some(git.commit_info(commit)?.tree),
        None => None,
    };
    Ok(refs
        .iter()
        .map(|(record_commit, refname)| read_evidence_ref(git, refname, record_commit, commit, tree.as_ref()))
        .collect())
}
