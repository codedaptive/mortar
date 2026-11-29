//! hooks_path_configured_request: the git run that reads core.hooksPath as written.

use crate::RunOpts;
use std::ffi::OsString;

/// `config --get core.hooksPath`, read-only. No `--type=path`, so the value comes back as written: `~/` not expanded
/// and a relative value not resolved, for a caller that judges the setting itself. Exit 1 (the key is unset) is an
/// answer read_configured_value reads as None.
pub(crate) fn hooks_path_configured_request() -> (Vec<OsString>, RunOpts) {
    (
        ["config", "--get", "core.hooksPath"].map(OsString::from).to_vec(),
        RunOpts {
            answer_codes: vec![1],
            read_only: true,
            ..RunOpts::default()
        },
    )
}
