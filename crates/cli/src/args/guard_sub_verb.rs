//! guard_sub_verb: which of guard's sub-verbs a `ccwuji guard` line names. parse_args reads it before the line goes
//! further, so a missing or unknown sub-verb is a usage error before the git floor (SPEC-cli 01, Folder context);
//! parse_guard_args reads it again and refuses any word after it.

use super::GuardSub;

/// The sub-verb `rest`'s first word names, install or status. The Err is the reason: no first word, or, naming it, a
/// word that is no sub-verb of guard. The words after it are parse_guard_args' to read.
pub fn guard_sub_verb(rest: &[String]) -> Result<GuardSub, String> {
    match rest.first().map(String::as_str) {
        None => Err("guard needs a sub-verb: install or status".to_string()),
        Some("install") => Ok(GuardSub::Install),
        Some("status") => Ok(GuardSub::Status),
        Some(other) => Err(format!("unknown guard sub-verb {other:?}")),
    }
}
