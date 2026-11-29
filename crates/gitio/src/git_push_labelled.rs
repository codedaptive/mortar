//! Git::push_labelled: set or delete refs on a remote under an operation label. It only runs git, so it has no unit
//! tests; tests/land_ops/push.rs covers it ("push_labelled passes the label to local and remote hooks", and the
//! pushes themselves through push).

use crate::label_env::label_env;
use crate::push_request::push_request;
use crate::read_push::read_push;
use crate::{Git, GitError, OperationLabel, PushOutcome, PushRef};

impl Git {
    /// Pushes every ref in `refs` to `remote` as push does, with `label`, when given, set on this run's environment
    /// after `self.env`: git passes it to the local pre-push hook and, for a local remote, to the remote's receive
    /// hooks. A label label_env refuses is an error before git runs, after push_request's own refusals.
    pub fn push_labelled(
        &self,
        remote: &str,
        refs: &[PushRef],
        label: Option<&OperationLabel>,
    ) -> Result<Vec<PushOutcome>, GitError> {
        let (args, mut opts) = push_request(remote, refs)?;
        opts.env.extend(label_env(label)?);
        read_push(&self.run(&args, &opts)?, refs)
    }
}
