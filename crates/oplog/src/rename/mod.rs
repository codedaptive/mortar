//! The rename's move: the store's state under its old names moved to the new ones. The folder step moves the store
//! folder and the old-named files beside the git dirs; the refs step moves the refs under the old prefixes as one
//! op. cli runs the folder step, then land's hook rewrite, then the refs step.

mod decide_file_action;
mod decide_folder_action;
mod file_action;
mod folder_action;
mod folder_moved;
mod move_old_files;
mod move_old_refs;
mod move_store_folder;
mod old_store_names;
mod rename_error;
mod rename_error_display;
mod rename_error_source;
mod rename_ref_moves;
mod rename_refs_op;
mod renamed_ref_name;

#[cfg(test)]
mod decide_file_action_tests;
#[cfg(test)]
mod decide_folder_action_tests;
#[cfg(test)]
mod rename_error_display_tests;
#[cfg(test)]
mod rename_error_source_tests;
#[cfg(test)]
mod rename_ref_moves_tests;
#[cfg(test)]
mod rename_refs_op_tests;
#[cfg(test)]
mod renamed_ref_name_tests;

pub use folder_moved::FolderMoved;
pub use move_old_refs::move_old_refs;
pub use move_store_folder::move_store_folder;
pub use rename_error::RenameError;

pub(crate) use decide_file_action::decide_file_action;
pub(crate) use decide_folder_action::decide_folder_action;
pub(crate) use file_action::FileAction;
pub(crate) use folder_action::FolderAction;
pub(crate) use move_old_files::move_old_files;
pub(crate) use old_store_names::{
    NEW_BACKUP_REFS, NEW_REFS, NEW_STORE_FOLDER, OLD_BACKUP_REFS, OLD_NEW_FILES, OLD_REFS, OLD_STORE_FOLDER,
    RENAME_REFS_REASON,
};
pub(crate) use rename_ref_moves::rename_ref_moves;
pub(crate) use rename_refs_op::rename_refs_op;
pub(crate) use renamed_ref_name::renamed_ref_name;
