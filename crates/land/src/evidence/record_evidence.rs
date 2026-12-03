//! record_evidence: write one evidence record for one commit, once. No unit test: it runs git and writes the op log;
//! is_evidence_name_tests, encode_evidence_record_tests and utc_time_text_tests cover its parts. tests/evidence_zit
//! (recording.rs) covers it: a record written and read back, a repeat with the same detail and bytes answered
//! AlreadyRecorded with nothing written, and a repeat with another detail or other bytes answered Differs.

use crate::evidence::{
    encode_evidence_record, evidence_refname, is_evidence_name, read_evidence_ref, utc_time_text, EvidenceAttachment,
    EvidenceEntry, EvidenceError, EvidenceFile, EvidenceRecord, RecordEvidenceAnswer,
};
use gitio::{Git, GitError, Oid};
use oplog::{apply, new_op_id, unix_now, ApplyOutcome, Op, RefMove};
use std::path::Path;

/// Records that `name` holds for `commit` at `refs/wuji/evidence/<commit>/<name>`.
///
/// A bad name (BadName) or a detail holding a line break (BadDetail) is refused before git runs. Then `commit`'s tree
/// is read (it must be a commit) and the attachment's blob written. When the ref already exists, nothing more is
/// written: AlreadyRecorded when its record is readable, has the same detail and its `attachment` blob is the same
/// (no attachment on both sides also matches), else Differs with the standing entry. Otherwise it writes the record
/// commit (no parent, message `evidence <name> for <commit>`, tree holding `evidence.json` and, with a file,
/// `attachment`) and creates the ref in one oplog apply that requires it absent: Done is Recorded; Failed or Repeated
/// (another writer created it first) reads the ref again and answers as for an existing ref.
pub fn record_evidence(
    git: &Git,
    name: &str,
    commit: &Oid,
    actor: &str,
    detail: &str,
    file: Option<&EvidenceFile>,
) -> Result<RecordEvidenceAnswer, EvidenceError> {
    if !is_evidence_name(name) {
        return Err(EvidenceError::BadName { name: name.to_string() });
    }
    if detail.contains(['\n', '\r']) {
        return Err(EvidenceError::BadDetail { detail: detail.to_string() });
    }
    let tree = git.commit_info(commit).map_err(EvidenceError::Git)?.tree;
    let refname = evidence_refname(commit, name);
    let attachment = file.map(|file| git.write_blob(&file.bytes)).transpose().map_err(EvidenceError::Git)?;
    let standing = Standing { git, refname: &refname, commit, tree: &tree, detail, attachment: attachment.as_ref() };
    if let Some(record_commit) = git.read_ref(&refname).map_err(EvidenceError::Git)? {
        return standing.answer(&record_commit);
    }
    let now = unix_now();
    let record = EvidenceRecord {
        name: name.to_string(),
        commit: commit.clone(),
        tree: tree.clone(),
        actor: actor.to_string(),
        time: utc_time_text(now),
        detail: detail.to_string(),
        file: file.map(|file| EvidenceAttachment { name: file.name.clone(), size: file.bytes.len() as u64 }),
    };
    let message = format!("evidence {name} for {commit}");
    let record_commit = write_record(git, &record, attachment.as_ref(), &message).map_err(EvidenceError::Git)?;
    let op = Op {
        op_id: new_op_id(),
        key: format!("evidence-record:{refname}:{record_commit}"),
        kind: "evidence-record".to_string(),
        actor: actor.to_string(),
        reason: message,
        at: now,
        moves: vec![RefMove { refname: refname.clone(), old: None, new: record_commit }],
    };
    match apply(git, &git.common_dir().map_err(EvidenceError::Git)?, &op).map_err(EvidenceError::Oplog)? {
        ApplyOutcome::Done(_) => Ok(RecordEvidenceAnswer::Recorded { refname }),
        ApplyOutcome::Failed(_) | ApplyOutcome::Repeated(_) => {
            match git.read_ref(&refname).map_err(EvidenceError::Git)? {
                Some(record_commit) => standing.answer(&record_commit),
                None => Err(EvidenceError::Git(GitError::refusal(
                    Vec::new(),
                    format!("{refname} was absent after the op log found it taken; nothing was recorded"),
                ))),
            }
        }
    }
}

/// The record commit: evidence.json's blob, the attachment's blob when given, their tree, and a parentless commit.
fn write_record(git: &Git, record: &EvidenceRecord, attachment: Option<&Oid>, message: &str) -> Result<Oid, GitError> {
    let mut files = vec![("evidence.json".to_string(), git.write_blob(encode_evidence_record(record).as_bytes())?)];
    files.extend(attachment.map(|blob| ("attachment".to_string(), blob.clone())));
    git.commit_tree(&git.tree_of_files(&files)?, &[], message, None, None)
}

/// What a new record would be, to compare a standing one with.
struct Standing<'a> {
    git: &'a Git,
    refname: &'a str,
    commit: &'a Oid,
    tree: &'a Oid,
    detail: &'a str,
    attachment: Option<&'a Oid>,
}

impl Standing<'_> {
    /// AlreadyRecorded when the record at `record_commit` is readable with the same detail and the same attachment
    /// blob; else Differs naming it.
    fn answer(&self, record_commit: &Oid) -> Result<RecordEvidenceAnswer, EvidenceError> {
        let refname = self.refname.to_string();
        let entry = read_evidence_ref(self.git, self.refname, record_commit, self.commit, Some(self.tree));
        let same = match &entry {
            EvidenceEntry::Record(record) if record.detail == self.detail => {
                let record_tree = self.git.commit_info(record_commit).map_err(EvidenceError::Git)?.tree;
                let standing =
                    self.git.tree_entry(&record_tree, Path::new("attachment")).map_err(EvidenceError::Git)?;
                standing.as_ref() == self.attachment
            }
            _ => false,
        };
        Ok(if same {
            RecordEvidenceAnswer::AlreadyRecorded { refname }
        } else {
            RecordEvidenceAnswer::Differs { refname, standing: entry }
        })
    }
}
