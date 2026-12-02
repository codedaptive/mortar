//! Which of folder's sub-verbs a `ccwuji folder` line names, before its other words are read.
//! A bare type; folder_sub_verb_tests exercises it.

/// One per sub-verb of `ccwuji folder`, named as the word that asks for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderSub {
    Zone,
    Request,
    Remove,
    Refresh,
    Attempts,
    Keep,
    Drop,
}
