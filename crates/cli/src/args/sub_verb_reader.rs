//! sub_verb_reader: the one answer to which verbs take a sub-verb (evidence, folder and guard), with the reader that
//! checks it.

use super::{evidence_sub_verb, folder_sub_verb, guard_sub_verb};

/// The reason `rest` names none of a verb's sub-verbs, or None when its first word is one.
type SubVerbRefusal = fn(&[String]) -> Option<String>;

/// For a verb that takes a sub-verb, the reader of `rest`: the reason when `rest`'s first word is none of the verb's
/// sub-verbs (evidence_sub_verb's, folder_sub_verb's or guard_sub_verb's Err), None when it is one. None for every
/// other verb.
pub fn sub_verb_reader(verb: &str) -> Option<SubVerbRefusal> {
    match verb {
        "evidence" => Some(|rest| evidence_sub_verb(rest).err()),
        "folder" => Some(|rest| folder_sub_verb(rest).err()),
        "guard" => Some(|rest| guard_sub_verb(rest).err()),
        _ => None,
    }
}
