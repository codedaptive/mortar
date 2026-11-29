//! Git::update_refs_labelled: move several refs at once, all or none, under an operation label. It only runs git, so
//! it has no unit tests; tests/typed/op_label.rs covers the label reaching the reference-transaction hook of its run
//! only, and tests/update_refs.rs the moves themselves, through update_refs.

use crate::classify_update_refs::classify_update_refs;
use crate::label_env::label_env;
use crate::update_refs_stdin::update_refs_stdin;
use crate::{Git, GitError, OperationLabel, RefUpdate, RunOpts, UpdateRefsOutcome};

impl Git {
    /// Moves every ref in `updates` or none of them, each only if it holds its expected old value. Returns Stale
    /// naming the first refused ref in update order; any other failure is returned as a GitError. `label`, when
    /// given, is set on this run's environment after `self.env`, so it wins over an entry of the same name there and
    /// git's hooks see it; a label label_env refuses is an error before git runs.
    pub fn update_refs_labelled(
        &self,
        updates: &[RefUpdate],
        label: Option<&OperationLabel>,
    ) -> Result<UpdateRefsOutcome, GitError> {
        let stdin = update_refs_stdin(updates)?;
        let env = label_env(label)?;
        classify_update_refs(
            self.run(
                &["update-ref", "--stdin", "-z"],
                &RunOpts {
                    stdin: Some(stdin),
                    env,
                    ..RunOpts::default()
                },
            ),
            updates,
        )
    }
}
