//! OperationLabel: one environment variable a labelled write sets on the git it starts.

/// The variable `name=value` set on the git run of a labelled write (update_refs_labelled, put_on_branch,
/// push_labelled), so the hooks git runs during it can read which operation started it. The name is the caller's;
/// ccvcslib says which names and values it sets (its question 73), and refuses anything else, "label not allowed",
/// before git runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OperationLabel {
    pub name: String,
    pub value: String,
}
