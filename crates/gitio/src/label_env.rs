//! label_env: the environment entries an operation label adds to one git run.

use crate::text_refusal::text_refusal;
use crate::{GitError, OperationLabel};
use std::ffi::OsString;

/// Names that change how a shell, the loader or a program finds its code, so a label never sets them.
const DENIED_NAMES: [&str; 10] = [
    "PATH",
    "HOME",
    "IFS",
    "SHELL",
    "ENV",
    "BASH_ENV",
    "LD_PRELOAD",
    "LD_LIBRARY_PATH",
    "DYLD_INSERT_LIBRARIES",
    "DYLD_LIBRARY_PATH",
];

/// Prefixes no label name may start with: git's own variables, ccvcslib's, and the loaders'.
const DENIED_PREFIXES: [&str; 4] = ["GIT_", "CCVCSLIB_", "LD_", "DYLD_"];

/// None adds nothing. An allowed label is the one entry `(name, value)`: `name` is 1 to 64 characters of `A-Z`,
/// `0-9` and `_`, starting with a letter, starts with none of `DENIED_PREFIXES` and is none of `DENIED_NAMES`;
/// `value` holds no NUL, line feed or carriage return (it may be empty). Any other label is refused, "label not
/// allowed" naming its name, so the caller refuses it before git runs.
pub(crate) fn label_env(label: Option<&OperationLabel>) -> Result<Vec<(OsString, OsString)>, GitError> {
    let Some(label) = label else {
        return Ok(Vec::new());
    };
    let name = label.name.as_str();
    let allowed = (1..=64).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_uppercase())
        && name.bytes().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
        && !DENIED_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
        && !DENIED_NAMES.contains(&name)
        && !label.value.contains(['\0', '\n', '\r']);
    if !allowed {
        return Err(text_refusal("label not allowed", name));
    }
    Ok(vec![(name.into(), label.value.as_str().into())])
}
