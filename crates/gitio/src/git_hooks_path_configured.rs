//! Git::hooks_path_configured: core.hooksPath as written. It only runs git, so it has no unit tests;
//! tests/land_ops/local_reads.rs covers it ("hooks_path_configured returns the literal config value": unset, empty,
//! relative, `~/` and absolute).

use crate::hooks_path_configured_request::hooks_path_configured_request;
use crate::read_configured_value::read_configured_value;
use crate::{Git, GitError};

impl Git {
    /// core.hooksPath as written in the configuration git reads for `repo`: None when unset, Some("") when set
    /// empty, a relative or `~/` value unresolved. hooks_path gives the folder git resolves it to.
    pub fn hooks_path_configured(&self) -> Result<Option<String>, GitError> {
        let (args, opts) = hooks_path_configured_request();
        read_configured_value(&self.run(&args, &opts)?)
    }
}
