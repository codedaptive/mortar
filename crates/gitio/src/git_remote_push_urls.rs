//! Git::remote_push_urls: a remote's push URLs as git resolves them. It asks ccvcslib's question 49
//! (`remote_push_urls`) in the repository and returns its answer unchanged.

use crate::{Git, GitError};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    /// The URLs git would push `remote` to, exactly as git prints them: its `pushurl` values in config order when any
    /// is set, else its `url`, with `insteadOf` and `pushInsteadOf` rewrites applied by git. A remote with no url
    /// answers its own name (git's behaviour, kept), so Ok is never empty for an existing remote: a caller must not
    /// read an empty Vec as "no URLs, allow". An unknown remote, or a URL or path given as the remote, is an Err with
    /// code Some(2), git's exit, recognisable without reading stderr. A config git cannot read is an Err with git's
    /// code. A name that is empty, starts with '-' or holds a NUL is an error with no code before git runs.
    pub fn remote_push_urls(&self, remote: &str) -> Result<Vec<String>, GitError> {
        Ok(GitVcs::default().remote_push_urls(&self.repo, remote)?)
    }
}
