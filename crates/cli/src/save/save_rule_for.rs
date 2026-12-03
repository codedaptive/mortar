//! save_rule_for: the save rule (snapshot's SaveRule) a save or a join checks its changed paths against (SPEC-cli
//! 02, "What may be saved"). save_rule_for_tests covers it and DEFAULT_SAVE_REFUSE.

use std::path::PathBuf;

use folders::FolderRecord;
use snapshot::SaveRule;

use super::DEFAULT_SAVE_REFUSE;

/// allowed: the record's work-order paths, then its needed paths (a root file is in neither, so it counts as
/// outside the request's paths); refuse: `save_refuse` as given, Some(empty) refusing nothing by pattern, and None
/// DEFAULT_SAVE_REFUSE in its order; named: `named`, the paths this save names with --path.
pub fn save_rule_for(record: &FolderRecord, save_refuse: Option<&[String]>, named: &[PathBuf]) -> SaveRule {
    let allowed = record.work_order_paths.iter().chain(&record.needed_paths).map(PathBuf::from).collect();
    let refuse = match save_refuse {
        Some(list) => list.to_vec(),
        None => DEFAULT_SAVE_REFUSE.iter().map(|pattern| pattern.to_string()).collect(),
    };
    SaveRule { allowed, named: named.to_vec(), refuse }
}
