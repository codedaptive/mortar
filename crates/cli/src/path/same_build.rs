//! same_build: whether the `ccwuji` found on PATH is this Wuji. Pure: the caller gives both paths canonical and
//! has read the candidate's bytes for the marker.

use std::path::Path;

/// True when `candidate` and `this` are the same path, or when `carries_marker` (the candidate's bytes hold the
/// marker every Wuji binary carries: a copy of Wuji, such as cargo install's). Where the candidate sits and what
/// it is named say nothing: another program named `ccwuji` may sit near this binary.
pub fn same_build(candidate: &Path, this: &Path, carries_marker: bool) -> bool {
    candidate == this || carries_marker
}
