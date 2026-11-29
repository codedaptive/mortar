//! read_configured_value: read the answer of `config --get <key>`.

use crate::text_refusal::text_refusal;
use crate::{GitError, Output};

/// Exit 1 is an unset key (None). Otherwise the value is stdout with its one trailing line feed removed (Some), so an
/// empty value is Some(""); a value that is not UTF-8 is refused naming it (lossy).
pub(crate) fn read_configured_value(output: &Output) -> Result<Option<String>, GitError> {
    if output.status == 1 {
        return Ok(None);
    }
    let stdout = output.stdout.strip_suffix(b"\n").unwrap_or(&output.stdout);
    match std::str::from_utf8(stdout) {
        Ok(value) => Ok(Some(value.to_string())),
        Err(_) => Err(text_refusal("not a UTF-8 config value", &String::from_utf8_lossy(stdout))),
    }
}
