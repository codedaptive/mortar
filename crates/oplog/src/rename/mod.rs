//! The rename's move: the store's state under its old names moved to the new ones. The folder step moves the store
//! folder and the old-named files beside the git dirs; the refs step settles its own open intents, then moves the
//! refs under the old prefixes as one op. cli runs the folder step, then land's hook rewrite, then the refs step.
//! The code reads every old and new name from its const file (old_store_folder.rs, old_refs.rs and their
//! siblings); docs may spell the names out.

mod decide_file_action;
mod decide_folder_action;
mod file_action;
mod folder_action;
mod folder_moved;
mod move_old_files;
mod move_old_refs;
mod move_store_folder;
mod new_backup_refs;
mod new_refs;
mod new_store_folder;
mod old_backup_refs;
mod old_new_files;
mod old_refs;
mod old_store_folder;
mod rename_error;
mod rename_error_display;
mod rename_error_source;
mod rename_lost_race;
mod rename_ref_moves;
mod rename_refs_kind;
mod rename_refs_op;
mod rename_refs_reason;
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
mod rename_lost_race_tests;
#[cfg(test)]
mod rename_ref_moves_tests;
#[cfg(test)]
mod rename_refs_kind_tests;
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
pub(crate) use new_backup_refs::NEW_BACKUP_REFS;
pub(crate) use new_refs::NEW_REFS;
pub(crate) use new_store_folder::NEW_STORE_FOLDER;
pub(crate) use old_backup_refs::OLD_BACKUP_REFS;
pub(crate) use old_new_files::OLD_NEW_FILES;
pub(crate) use old_refs::OLD_REFS;
pub(crate) use old_store_folder::OLD_STORE_FOLDER;
pub(crate) use rename_lost_race::rename_lost_race;
pub(crate) use rename_ref_moves::rename_ref_moves;
pub(crate) use rename_refs_kind::RENAME_REFS_KIND;
pub(crate) use rename_refs_op::rename_refs_op;
pub(crate) use rename_refs_reason::RENAME_REFS_REASON;
pub(crate) use renamed_ref_name::renamed_ref_name;
