//! Which `ccwuji` a shell would run: the first on PATH, whether it is this build (its canonical path, or the
//! Wuji marker in its bytes, decided by is_this_build), and the warning `ccwuji guard install` prints when it is
//! not.

mod ccwuji_path_warning;
mod file_has_marker;
mod first_on_path;
mod is_this_build;
mod marker_in_chunks;
mod path_entries;
mod path_warning_for;
// Used only by first_on_path's Windows arm outside tests; macOS and Linux compile it unused.
#[cfg_attr(not(windows), allow(dead_code))]
mod pathext_candidates;
mod same_build;
mod wuji_marker;

#[cfg(test)]
mod ccwuji_path_warning_tests;
#[cfg(test)]
mod is_this_build_tests;
#[cfg(test)]
mod marker_in_chunks_tests;
#[cfg(test)]
mod path_entries_tests;
#[cfg(test)]
mod path_warning_for_tests;
#[cfg(test)]
mod pathext_candidates_tests;
#[cfg(test)]
mod same_build_tests;

pub(crate) use ccwuji_path_warning::ccwuji_path_warning;
pub(crate) use file_has_marker::file_has_marker;
pub(crate) use first_on_path::first_on_path;
pub(crate) use is_this_build::is_this_build;
pub(crate) use marker_in_chunks::marker_in_chunks;
pub(crate) use path_entries::path_entries;
pub(crate) use path_warning_for::path_warning_for;
// Used only by first_on_path's Windows arm outside tests; macOS and Linux import it unused.
#[cfg_attr(not(windows), allow(unused_imports))]
pub(crate) use pathext_candidates::pathext_candidates;
pub(crate) use same_build::same_build;
pub(crate) use wuji_marker::WUJI_MARKER;
