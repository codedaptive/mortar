//! The words of `ccwuji guard` after its globals, read into the sub-verb they ask for.

use crate::args::{guard_sub_verb, GuardSub};

/// The first word is the sub-verb (guard_sub_verb), and nothing may follow it. The Err is the reason: guard_sub_verb's,
/// or, naming the word, a word after the sub-verb.
pub fn parse_guard_args(rest: &[String]) -> Result<GuardSub, String> {
    let command = guard_sub_verb(rest)?;
    match rest.get(1) {
        Some(extra) => Err(format!("unexpected word {extra:?} in guard {}", rest[0])),
        None => Ok(command),
    }
}
