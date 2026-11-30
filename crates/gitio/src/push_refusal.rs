//! PushRefusal: why git refused to move one ref of a push. A declaration only; push_outcome_from_vcs_tests exercises
//! it.

/// The reason git gave in the ref's push record, read from its summary and never guessed from other text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PushRefusal {
    /// A summary holding `(stale info)`: the remote's ref did not hold the lease's value.
    StaleLease,
    /// A summary holding `(non-fast-forward)` or `(fetch first)`: an unleased move that is not a fast-forward.
    NonFastForward,
    /// A summary holding `hook declined)`, such as `[remote rejected] (pre-receive hook declined)`: a hook on the
    /// remote refused it.
    Hook,
    /// Any other summary, verbatim, such as `[remote rejected] (unpacker error)`.
    Other(String),
}
