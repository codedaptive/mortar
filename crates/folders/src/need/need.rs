//! Adds a path a folder needs to its cone and to its record's needed list, and records the widening.
//! No unit test: it takes the folders lock, runs git and reads and writes the record file and needs.jsonl;
//! need_path_tests, add_needed_tests, need_record_for_tests and cone_folders_tests cover its decisions. The
//! integration group is to cover, in a throwaway repository: need adds the path to the folder's cone and to its
//! record's needed_paths; a second need of the same path changes nothing and does not fail; a record written but
//! sparse_add not run is finished by a repeat need; a plain worktree with no record refuses with NotAFolder; a
//! repeated make after need keeps the needed path in the cone. tests/folders/root_files.rs covers a top-level
//! file: recorded, with no sparse_add; tests/folders/partner_base.rs covers a need keeping the record's partners;
//! tests/folders/need.rs covers the needs.jsonl lines: one per widening, none for a repeat, and the one line a
//! repeat appends after a record written with no line, and a nested file: its parent folder in the cone, the file
//! in the record.

use std::path::Path;

use gitio::Git;
use oplog::PidProbe;

use super::{add_needed, append_need_line, need_path, need_record_for, read_need_log};
use crate::make::{git_cone, read_record_and_partners, with_folders_lock, write_folder_record, FolderError};
use crate::record::FolderRecord;

/// Adds `path` to the folder at `folder` for `actor`, who asked and is written to the needs.jsonl line: cleans it
/// through need_path, which refuses a path gitio's sparse_add would refuse only after the record was written, so a
/// refused path writes nothing. Under the folders lock, keyed `folders:need:<git dir>`: reads the folder's record
/// and partners, refusing a worktree with none as NotAFolder; writes the record with `path` added to needed_paths,
/// and the partners it read, unless the path is already there; appends the widening's line (need_record_for, at
/// the time now) to `<common>/wuji/needs.jsonl`; then adds `path` to the cone with sparse_add, unless git_cone leaves
/// nothing: a top-level file is left out (cone mode already checks those out and git's cone-mode add refuses
/// them, so the record alone carries it); a nested file widens the cone by its parent folder (SPEC-folders, "What
/// goes to git's cone"). Returns the record as it now is.
///
/// The order is record, then line, then sparse_add, so an interrupted need leaves a record naming the path and
/// perhaps no line. A repeat need finds the path already needed and leaves the record unchanged without an
/// error; it appends the line only when needs.jsonl holds none for this zone, request and path (a line that does
/// not parse is no match), so a widening is logged once; then it runs sparse_add again (unless git_cone leaves
/// nothing), which is safe to repeat. A repeat make refills the folder to the recorded cone, needed paths
/// included (unless its index has unmerged entries).
///
/// The caller runs oplog::recover first, as apply requires: with_folders_lock may apply a takeover op or
/// guard-removal ops.
pub fn need(git: &Git, folder: &Path, path: &str, actor: &str, pids: &dyn PidProbe) -> Result<FolderRecord, FolderError> {
    let clean = need_path(path).map_err(FolderError::Plan)?;
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    with_folders_lock(git, &common, &format!("folders:need:{}", git_dir.display()), pids, || {
        let (existing, partners) = read_record_and_partners(&git_dir)?.ok_or_else(|| FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "a worktree with no Wuji folder record".to_string(),
        })?;
        let record = match add_needed(&existing, &clean) {
            Some(new) => {
                write_folder_record(&git_dir, &new, &partners)?;
                append_need_line(&common, &need_record_for(&new, &clean, actor, oplog::unix_now()))?;
                new
            }
            None => {
                let logged = read_need_log(&common)?.records.iter().any(|r| {
                    r.zone == existing.zone && r.request == existing.request && r.path == clean
                });
                if !logged {
                    append_need_line(&common, &need_record_for(&existing, &clean, actor, oplog::unix_now()))?;
                }
                existing
            }
        };
        let cone = git_cone(git, folder, &record.base, std::slice::from_ref(&clean))?;
        if !cone.is_empty() {
            git.sparse_add(folder, &cone).map_err(FolderError::Git)?;
        }
        Ok(record)
    })
}
