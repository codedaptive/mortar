//! guard_decide_with_evidence: guard_decide, then the evidence checks on the origin branch and the evidence refs.
//! guard_decide_with_evidence_tests covers it.

use gitio::Oid;
use oplog::RefMove;

use super::guard_owner::GUARD_OWNER;
use super::hook_line::HookLine;
use super::hook_lines::hook_lines;
use super::hook_value::HookValue;
use super::intended::intended;
use super::is_zero::is_zero;
use super::{guard_decide, GuardHook, GuardVerdict, OriginEvidence};
use crate::evidence::EvidenceRule;
use crate::LandRefs;

const NEXT: &str =
    "record the evidence with `ccwuji evidence add <name> <commit>` once it is proven, or ask for a landing";

/// Pure. guard_decide(hook, input, refs, op_moves) first: its refusal is the answer. Otherwise the first refusal
/// over the lines guard_decide reads (a reference-transaction in state `prepared`, a pre-push to the guarded
/// remote):
/// - a line on a ref under `refs/wuji/evidence/` passes only as a creation (old all-zero, new a non-zero oid) that
///   the open intent `op_moves` lists exactly; a symbolic value, a move or a deletion is refused, and so is any line
///   with no open intent.
/// - a line moving `refs/heads/<origin_branch>` to a non-zero oid, even under an open intent, is looked up in
///   `evidence` by its old (None for all-zero) and new, as read_guard_evidence read it: a backward move passes;
///   no entry is refused, since the caller did not read it; with `rule` None it is refused; else it passes only
///   when the entry's names hold every name of `rule.publish` (an empty list requires nothing).
pub fn guard_decide_with_evidence(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    op_moves: Option<&[RefMove]>,
    rule: Option<&EvidenceRule>,
    evidence: &[OriginEvidence],
) -> GuardVerdict {
    if let refused @ GuardVerdict::Refuse { .. } = guard_decide(hook, input, refs, op_moves) {
        return refused;
    }
    let origin = format!("refs/heads/{}", refs.origin_branch);
    let check = Check { origin: &origin, moves: op_moves, rule, evidence };
    match hook_lines(hook, input, refs).iter().find_map(|line| check.refusal(line)) {
        None => GuardVerdict::Allow,
        Some(why) => GuardVerdict::Refuse { why, owner: GUARD_OWNER.to_string(), next: NEXT.to_string() },
    }
}

/// What one hook run's lines are checked against.
struct Check<'a> {
    origin: &'a str,
    moves: Option<&'a [RefMove]>,
    rule: Option<&'a EvidenceRule>,
    evidence: &'a [OriginEvidence],
}

impl Check<'_> {
    /// The refusal's why for one line, or None when it may pass.
    fn refusal(&self, line: &HookLine) -> Option<String> {
        let refname = line.refname;
        if refname.starts_with("refs/wuji/evidence/") {
            return (!self.evidence_creation(line))
                .then(|| format!("only Wuji creates {refname}; an evidence record is never moved or deleted"));
        }
        match (&line.old, &line.new) {
            (HookValue::Oid(old), HookValue::Oid(new)) if refname == self.origin && !is_zero(new) => {
                self.origin_refusal(refname, (!is_zero(old)).then_some(old), new)
            }
            _ => None,
        }
    }

    /// Whether the line creates its evidence ref (old all-zero, new non-zero) as the open intent lists it.
    fn evidence_creation(&self, line: &HookLine) -> bool {
        match (&line.old, &line.new, self.moves) {
            (HookValue::Oid(old), HookValue::Oid(new), Some(moves)) if is_zero(old) && !is_zero(new) => {
                intended(moves, line.refname, old.clone(), new.clone())
            }
            _ => false,
        }
    }

    fn origin_refusal(&self, refname: &str, old: Option<&Oid>, new: &Oid) -> Option<String> {
        let Some(read) = self.evidence.iter().find(|e| e.old.as_ref() == old && e.new == *new) else {
            return Some(format!("the evidence for {refname} moving to {new} was not read, so it cannot move"));
        };
        if read.backward {
            return None;
        }
        let Some(rule) = self.rule else {
            return Some(format!("no evidence rule is set, so {refname} cannot move to {new}"));
        };
        let missing: Vec<&str> =
            rule.publish.iter().filter(|name| !read.names.contains(name)).map(String::as_str).collect();
        (!missing.is_empty())
            .then(|| format!("{refname} cannot move to {new} without the publish evidence {}", missing.join(", ")))
    }
}
