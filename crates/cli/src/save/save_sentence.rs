//! save_sentence: the one sentence `ccwuji save` takes and the paths it names with --path, read before anything runs.
//! The --path and one-argument checks are the verb's own; the blank and line-break checks are snapshot's
//! sentence_refusal, which snapshot exports.
//! save_sentence_tests covers --path (both forms, repeated, anywhere, and each usage error), the one-argument check
//! (no word, two words) and the one-argument cases, which run snapshot::sentence_refusal (exported and pure on the
//! text, so a unit test may use it): the returned sentence, snapshot's blank and line-break reasons, and each
//! refusal's exit 3, "nothing ran" and next `ccwuji save "<one line saying what changed>"`.

use std::path::PathBuf;

use snapshot::{sentence_refusal, SnapshotError};

use super::save_error_report;
use crate::args::{usage_report, UsageError};
use crate::report::Report;

/// Takes each `--path <p>` and `--path=<p>` out of `rest`, wherever it stands and as often as given, as a named
/// path in order; a --path with no value, an empty one or one starting with '-' is usage_report's exit 2 for save,
/// in the form `json` asks for. The words left must be exactly one, the verb's own rule, and that one is then asked
/// of snapshot's sentence_refusal, which refuses a blank or multi-line sentence. The cli checks first so a refused
/// sentence runs no formatter and takes no lock. Every sentence refusal (exit 3) says why, as save_error_report
/// reports a BadSentence.
pub fn save_sentence(rest: &[String], json: bool) -> Result<(&str, Vec<PathBuf>), Report> {
    let (mut words, mut named) = (Vec::new(), Vec::new());
    let mut rest = rest.iter();
    while let Some(word) = rest.next() {
        let value = match (word.as_str(), word.strip_prefix("--path=")) {
            ("--path", _) => rest.next().map(String::as_str),
            (_, Some(value)) => Some(value),
            _ => {
                words.push(word.as_str());
                continue;
            }
        };
        let reason = match value {
            None | Some("") => "--path needs a path".to_string(),
            Some(value) if value.starts_with('-') => format!("--path needs a path, not {value:?}"),
            Some(value) => {
                named.push(PathBuf::from(value));
                continue;
            }
        };
        return Err(usage_report(&UsageError { verb: Some("save".to_string()), reason, json }));
    }
    let reason = match words[..] {
        [sentence] => match sentence_refusal(sentence) {
            None => return Ok((sentence, named)),
            Some(reason) => reason,
        },
        _ => "save takes one sentence, quoted as one argument",
    };
    Err(save_error_report(&SnapshotError::BadSentence { reason: reason.to_string() }))
}
