//! OperationLabel: one environment variable a labelled write sets on the git it starts.

/// The variable `name=value` set on the git run of a labelled write (update_refs_labelled, put_on_branch,
/// push_labelled), so the hooks git runs during it can read which operation started it. The name is the caller's;
/// label_env says which names and values are allowed, and anything else is refused before git runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationLabel {
    pub name: String,
    pub value: String,
}
