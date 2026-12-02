//! folder_sub_verb: which of folder's sub-verbs a `ccwuji folder` line names. parse_args reads it before the line goes
//! further, so a missing or unknown sub-verb is a usage error before the git floor (SPEC-cli 01, Folder context);
//! parse_folder_args reads it again to choose what the words after it mean.

use super::FolderSub;

/// The sub-verb `rest`'s first word names: zone, request, remove, refresh, attempts, keep or drop. The Err is the
/// reason: no first word, or, naming it, a word that is no sub-verb of folder. The words after it are
/// parse_folder_args' to read.
pub fn folder_sub_verb(rest: &[String]) -> Result<FolderSub, String> {
    let Some(sub) = rest.first() else {
        return Err("folder needs a sub-verb: zone, request, remove, refresh, attempts, keep or drop".to_string());
    };
    match sub.as_str() {
        "zone" => Ok(FolderSub::Zone),
        "request" => Ok(FolderSub::Request),
        "remove" => Ok(FolderSub::Remove),
        "refresh" => Ok(FolderSub::Refresh),
        "attempts" => Ok(FolderSub::Attempts),
        "keep" => Ok(FolderSub::Keep),
        "drop" => Ok(FolderSub::Drop),
        other => Err(format!("unknown folder sub-verb {other:?}")),
    }
}
