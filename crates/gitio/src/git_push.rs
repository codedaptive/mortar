//! Git::push: set or delete refs on a remote, each under its own lease, with no operation label. It only runs git, so
//! it has no unit tests; tests/land_ops/push.rs covers it ("push to a local bare remote: new, up to date, forced under
//! a matching lease, stale lease, non-fast-forward unleased, delete, pre-receive hook refusal, results in request
//! order").

use crate::{Git, GitError, PushOutcome, PushRef};

impl Git {
    /// Pushes every ref in `refs` to `remote` (a configured name, a path or a URL) in one run. The answer holds one
    /// outcome per ref, in the order of `refs`; a ref git refused is an outcome, not an error. A push git refused
    /// before sending any ref (a local pre-push hook, or a source it could not use) is an error carrying git's
    /// stderr. The same as push_labelled with no label; `self.env` still reaches git's hooks, local and remote.
    pub fn push(&self, remote: &str, refs: &[PushRef]) -> Result<Vec<PushOutcome>, GitError> {
        self.push_labelled(remote, refs, None)
    }
}
