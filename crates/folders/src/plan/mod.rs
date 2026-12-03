//! A folder's plan as data: branch, attempt and snapshot ref names, attempt numbers, attempt folder paths, sparse
//! paths, the free-disk floor, the branch op.

mod attempt_branch;
mod attempt_number;
mod attempt_path;
mod below_floor;
mod below_floor_display;
// Blocks times block size, saturating: statvfs's free-disk figure.
mod block_bytes;
mod branch_op;
mod check_name;
mod cone_folders;
mod default_floor_bytes;
mod floor_check;
mod free_disk;
// Free disk on Windows: GetDiskFreeSpaceExW.
#[cfg(windows)]
mod free_bytes_available_to_caller;
mod plan_error;
mod plan_error_display;
mod request_branch;
mod snap_ref;
mod snap_ref_prefix;
mod sparse_paths;
// Free disk on every Unix but macOS: statvfs's f_bavail * f_frsize.
#[cfg(all(unix, not(target_os = "macos")))]
mod statvfs_free_bytes;
mod sweep_estimate;
mod system_free_disk;
mod trysnap_ref_prefix;
// Free disk on macOS: the volume's available capacity for important usage.
#[cfg(target_os = "macos")]
mod volume_available_capacity;
mod zone_branch;

#[cfg(test)]
mod attempt_branch_tests;
#[cfg(test)]
mod attempt_number_tests;
#[cfg(test)]
mod attempt_path_tests;
#[cfg(test)]
mod below_floor_display_tests;
#[cfg(test)]
mod block_bytes_tests;
#[cfg(test)]
mod branch_op_tests;
#[cfg(test)]
mod check_name_tests;
#[cfg(test)]
mod cone_folders_tests;
#[cfg(test)]
mod floor_check_tests;
#[cfg(test)]
mod plan_error_display_tests;
#[cfg(test)]
mod request_branch_tests;
#[cfg(test)]
mod snap_ref_tests;
#[cfg(test)]
mod sparse_paths_tests;
#[cfg(test)]
mod zone_branch_tests;

pub use attempt_branch::attempt_branch;
pub(crate) use attempt_number::attempt_number;
pub use attempt_path::attempt_path;
pub use below_floor::BelowFloor;
// Blocks times block size, saturating: statvfs's free-disk figure; used where statvfs is, and by its tests.
#[cfg(any(test, all(unix, not(target_os = "macos"))))]
pub(crate) use block_bytes::block_bytes;
pub(crate) use branch_op::branch_op;
pub(crate) use check_name::check_name;
pub(crate) use cone_folders::cone_folders;
pub use default_floor_bytes::DEFAULT_FLOOR_BYTES;
pub(crate) use floor_check::floor_check;
pub use free_disk::FreeDisk;
// Free disk on Windows: GetDiskFreeSpaceExW.
#[cfg(windows)]
pub(crate) use free_bytes_available_to_caller::free_bytes_available_to_caller;
pub use plan_error::PlanError;
pub use request_branch::request_branch;
pub use snap_ref::snap_ref;
pub(crate) use snap_ref_prefix::SNAP_REF_PREFIX;
pub use sparse_paths::sparse_paths;
// Free disk on every Unix but macOS: statvfs's f_bavail * f_frsize.
#[cfg(all(unix, not(target_os = "macos")))]
pub(crate) use statvfs_free_bytes::statvfs_free_bytes;
pub use sweep_estimate::SweepEstimate;
pub use system_free_disk::SystemFreeDisk;
pub use trysnap_ref_prefix::TRYSNAP_REF_PREFIX;
// Free disk on macOS: the volume's available capacity for important usage.
#[cfg(target_os = "macos")]
pub(crate) use volume_available_capacity::volume_available_capacity;
pub use zone_branch::zone_branch;
