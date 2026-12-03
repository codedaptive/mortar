//! decide_with_intent: land::guard_decide_with_evidence's verdict on a hook run, reading the open intent's moves, the
//! evidence rule and the origin lines' evidence only when the verdict can depend on them. decide_with_intent_tests
//! covers it with land::guard_decide_with_evidence itself.

use land::{guard_decide_with_evidence, GuardHook, GuardVerdict, LandRefs};

use super::GuardFacts;

/// A line no hook's input parser can read: non-empty, so the guard does not drop it as it drops empty lines, and
/// with no space, so it has neither the 3 fields of a transaction line nor the 4 of a pre-push line.
const UNREADABLE: &str = "unreadable";

/// guard_decide_with_evidence's verdict on `hook` with `input`, given the facts `read_facts` reads. The guard refuses
/// a line it cannot read whenever it reads a hook's input, so a hook that lets UNREADABLE through reads none of its
/// input: no fact can change its verdict, `read_facts` is not called, and the verdict is the one with no moves, no
/// rule and no evidence. Otherwise `read_facts` is called once and its error comes back as is.
pub fn decide_with_intent<E>(
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    read_facts: impl FnOnce() -> Result<GuardFacts, E>,
) -> Result<GuardVerdict, E> {
    if guard_decide_with_evidence(hook, UNREADABLE, refs, None, None, &[]) == GuardVerdict::Allow {
        return Ok(guard_decide_with_evidence(hook, input, refs, None, None, &[]));
    }
    let facts = read_facts()?;
    Ok(guard_decide_with_evidence(hook, input, refs, facts.moves.as_deref(), facts.rule.as_ref(), &facts.evidence))
}
