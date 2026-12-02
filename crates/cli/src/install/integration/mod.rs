//! The install integration tests (GROUP=integration): install_in and uninstall_in on a temporary HOME.

mod harness;
mod make_dirs;
mod move_aside;
mod partial_install;
mod placement;
mod pre_rename;
mod refusal;
// Windows refuses to delete a running program; Unix deletes it.
#[cfg(windows)]
mod running_binary;
mod support;
mod temp_files;
mod uninstall;
mod uninstall_partial;
