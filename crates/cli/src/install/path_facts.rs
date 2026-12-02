//! The PATH half of InstallFacts, read by read_path_facts.
//! A bare type; the install integration tests exercise it.

use std::path::PathBuf;

/// `first_ccwuji`: the first `ccwuji` on PATH as PATH names it, with whether it is this Wuji build. `bin_at`: the
/// index of the first entry equal to `~/.local/bin`, None when it is not on PATH.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathFacts {
    pub first_ccwuji: Option<(PathBuf, bool)>,
    pub bin_at: Option<usize>,
}
