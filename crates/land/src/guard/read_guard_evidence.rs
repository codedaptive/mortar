//! read_guard_evidence: what guard_decide_with_evidence needs read with git for a hook run. It runs git, so it has
//! no unit test; tests/guard_zit/evidence.rs covers it: a forward move whose new commit has a record, a backward
//! move, a creation, a pre-push whose remote oid is unknown here, and runs that read nothing.

use gitio::{Git, GitError, Oid};

use super::hook_lines::hook_lines;
use super::hook_value::HookValue;
use super::is_zero::is_zero;
use super::origin_evidence::OriginEvidence;
use super::GuardHook;
use crate::evidence::{evidence_for, EvidenceEntry};
use crate::LandRefs;

/// One OriginEvidence per line that guard_decide reads (a reference-transaction in state `prepared`, a pre-push to
/// the guarded remote) moving `refs/heads/<origin_branch>` with both sides plain oids and a new that is not
/// all-zero, in input order. `backward` is git's is_ancestor(new, old) with old present; an is_ancestor error (old
/// unknown here, as a pushed remote oid may be) counts as false, so the guard fails closed. `names` are the
/// readable records evidence_for finds for new. Lines it cannot read are skipped: guard_decide refuses them. Only
/// evidence_for's error fails the answer.
pub fn read_guard_evidence(
    git: &Git,
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
) -> Result<Vec<OriginEvidence>, GitError> {
    let origin = format!("refs/heads/{}", refs.origin_branch);
    hook_lines(hook, input, refs)
        .into_iter()
        .filter(|line| line.refname == origin)
        .filter_map(|line| match (line.old, line.new) {
            (HookValue::Oid(old), HookValue::Oid(new)) if !is_zero(&new) => {
                Some(((!is_zero(&old)).then_some(old), new))
            }
            _ => None,
        })
        .map(|(old, new)| read_one(git, old, new))
        .collect()
}

fn read_one(git: &Git, old: Option<Oid>, new: Oid) -> Result<OriginEvidence, GitError> {
    let backward = old.as_ref().is_some_and(|old| git.is_ancestor(&new, old).unwrap_or(false));
    let names = evidence_for(git, &new)?
        .into_iter()
        .filter_map(|entry| match entry {
            EvidenceEntry::Record(record) => Some(record.name),
            EvidenceEntry::Unreadable { .. } => None,
        })
        .collect();
    Ok(OriginEvidence { old, new, backward, names })
}
