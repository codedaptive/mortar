//! path_warning_for: whether `ccwuji guard install` warns about the first `ccwuji` on PATH, and with which
//! line. Pure: the caller finds both paths and gives the canonicalize and the marker read to use, so tests pass fakes.
//! The is-this-build test itself lives in is_this_build.rs.

use std::path::{Path, PathBuf};

use super::{ccwuji_path_warning, is_this_build};

/// None when `this` (this binary's path) is None: there is no path of this binary to name. Else
/// ccwuji_path_warning's line for `first` (the first `ccwuji` on PATH), which is None only when is_this_build says
/// `first` is this build (both canonicalize, and same_build holds of the canonical paths; `has_marker` asked only
/// when they differ). The line names `first` and `this` as given, not canonicalized.
pub fn path_warning_for(
    this: Option<&Path>,
    first: Option<&Path>,
    canonical: &dyn Fn(&Path) -> Option<PathBuf>,
    has_marker: &dyn Fn(&Path) -> bool,
) -> Option<String> {
    let this = this?;
    let same = first.is_some_and(|first| is_this_build(first, this, canonical, has_marker));
    ccwuji_path_warning(first, this, same)
}
