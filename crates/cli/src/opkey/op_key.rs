//! The op key a verb passes to the op log and the lock.
//! save's and undo's keys go to the lock holder only; so do snapshot's, sweep's, guard's and the landing
//! verbs' keys, since their calls draw their own op keys.
//! Shell API: `ccwuji folder` (run_folder's runners), `ccwuji join` and `ccwuji resolve` (through request_run_for),
//! `ccwuji save` and `ccwuji undo` (through save_run_for), `ccwuji need` (run_need), `ccwuji guard`
//! (run_guard_install, run_guard_status), `ccwuji squash` (run_squash), `ccwuji withdraw` (run_withdraw),
//! `ccwuji rereview` (run_rereview), `ccwuji commit-files` (run_commit_files_zone, run_commit_files_integration),
//! `ccwuji back-out` (run_back_out), `ccwuji publish` (run_publish),
//! `ccwuji would-merge` (run_would_merge), `ccwuji bisect` (run_bisect), `ccwuji backup` (run_backup),
//! `ccwuji restore-backup` (run_restore_backup), `ccwuji land` (run_land), `ccwuji after-publish`
//! (run_after_publish), `ccwuji snapshot` (run_snapshot) and `ccwuji sweep` (run_sweep) call it, and so will each
//! later verb that moves a ref.

use std::path::Path;

use oplog::RefMove;

use super::hash_key;

/// `flag` (--key) when given. Else hash_key's "<verb>-<16 hex digits>" over the verb, the folder and each move's
/// ref, old value ("none" when the ref must not exist) and new value. Same inputs give the same key, so a plain
/// repeat of a command is the same operation.
pub fn op_key(flag: Option<&str>, verb: &str, folder: &Path, moves: &[RefMove]) -> String {
    if let Some(key) = flag {
        return key.to_string();
    }
    let mut fields: Vec<&[u8]> = vec![verb.as_bytes(), folder.as_os_str().as_encoded_bytes()];
    for one in moves {
        fields.push(one.refname.as_bytes());
        fields.push(one.old.as_ref().map_or("none", |old| old.as_str()).as_bytes());
        fields.push(one.new.as_str().as_bytes());
    }
    hash_key(verb, &fields)
}
