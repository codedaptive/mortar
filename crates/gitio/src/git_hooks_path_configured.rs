//! Git::hooks_path_configured: core.hooksPath as written. It asks ccvcslib's question 47 (`hooks_folder`) in the
//! repository and reads its `configured` with hooks_path_configured_from_vcs, which turns git's refusal of an empty
//! core.hooksPath into the empty value. tests/typed/hooks_path_configured.rs covers it (unset, empty, relative, `~/`
//! and an unreadable configuration).

use crate::hooks_path_configured_from_vcs::hooks_path_configured_from_vcs;
use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// core.hooksPath as written in the configuration git reads for `repo`: None when unset, Some("") when set
    /// empty, a relative or `~/` value unresolved. hooks_path gives the folder git resolves it to.
    pub fn hooks_path_configured(&self) -> Result<Option<String>, GitError> {
        hooks_path_configured_from_vcs(GitVcs::default().hooks_folder(&self.repo))
    }
}
