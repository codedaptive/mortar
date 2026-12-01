//! Sharing a parent folder's build output with a newly made folder: copy-on-write clones on macOS, byte copies on
//! Windows.

mod ancestor_link_why;
mod ancestor_refusal;
mod ancestor_walk;
mod build_dir_clone;
mod build_dir_outcome;
mod clone_build_dirs;
// Off macOS: no clonefile(2), so the looks are by path and Windows copies.
#[cfg(not(target_os = "macos"))]
mod copy_tree;
// macOS only: clonefile(2), done by descriptor (fclonefileat), which the other platforms lack.
#[cfg(target_os = "macos")]
mod dir_fd;
// Off macOS: no clonefile(2), so the looks are by path and Windows copies.
#[cfg(not(target_os = "macos"))]
mod dir_path;
mod entry;
// Off macOS: no clonefile(2), so the looks are by path and Windows copies.
#[cfg(not(target_os = "macos"))]
mod is_link;
mod walk_ancestors;

#[cfg(test)]
mod ancestor_link_why_tests;
#[cfg(test)]
mod ancestor_refusal_tests;
#[cfg(test)]
mod build_dir_outcome_tests;

pub(crate) use ancestor_link_why::ancestor_link_why;
pub(crate) use ancestor_refusal::ancestor_refusal;
pub(crate) use ancestor_walk::AncestorWalk;
pub use build_dir_clone::BuildDirClone;
pub(crate) use build_dir_outcome::build_dir_outcome;
pub use clone_build_dirs::clone_build_dirs;
// Off macOS: no clonefile(2), so the looks are by path and Windows copies.
#[cfg(not(target_os = "macos"))]
pub(crate) use copy_tree::copy_tree;
// macOS only: clonefile(2), done by descriptor (fclonefileat), which the other platforms lack.
#[cfg(target_os = "macos")]
pub(crate) use dir_fd::DirFd;
// Off macOS: no clonefile(2), so the looks are by path and Windows copies.
#[cfg(not(target_os = "macos"))]
pub(crate) use dir_path::DirFd;
pub(crate) use entry::Entry;
// Off macOS: no clonefile(2), so the looks are by path and Windows copies.
#[cfg(not(target_os = "macos"))]
pub(crate) use is_link::is_link;
pub(crate) use walk_ancestors::walk_ancestors;
