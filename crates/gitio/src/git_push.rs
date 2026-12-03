//! Git::push: set or delete refs on a remote, each under its own lease, with no operation label. Its conversions are
//! covered by ref_pushes_from_push_refs_tests and push_outcome_from_vcs_tests; ccvcslib's tests prove the push.

use crate::{Git, GitError, PushOutcome, PushRef};

impl Git {
    /// Pushes every ref in `refs` to `remote` (a configured name, a path or a URL) in one run. The answer holds one
    /// outcome per ref, in the order of `refs`; a ref git refused is an outcome, not an error. Refused before git
    /// runs: an empty or option-like remote, a ref name not under `refs/` or holding `:`, `*` or `^`, a ref named
    /// twice, and a delete whose lease is not At ("a delete needs At"). A push git refused before sending any ref (a
    /// local pre-push hook, a remote it could not reach) is an error carrying git's stderr and exit code. The same as
    /// push_labelled with no label, not atomic.
    pub fn push(&self, remote: &str, refs: &[PushRef]) -> Result<Vec<PushOutcome>, GitError> {
        self.push_labelled(remote, refs, None, false)
    }
}
