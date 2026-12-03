//! evidence: named evidence bound to one exact commit, stored in git under `refs/wuji/evidence/<commit>/<name>`;
//! recording it once, reading a commit's records, and the rule's names a commit lacks.

mod decode_evidence_record;
mod encode_evidence_record;
mod evidence_attachment;
mod evidence_checked;
mod evidence_entry;
mod evidence_error;
mod evidence_error_display;
mod evidence_error_source;
mod evidence_file;
mod evidence_for;
mod evidence_gap;
mod evidence_prefix;
mod evidence_record;
mod evidence_refname;
mod evidence_rule;
mod evidence_stage;
mod is_evidence_name;
mod missing_evidence;
mod missing_names;
mod read_evidence_ref;
mod record_evidence;
mod record_evidence_answer;
mod utc_time_text;

#[cfg(test)]
mod decode_evidence_record_tests;
#[cfg(test)]
mod encode_evidence_record_tests;
#[cfg(test)]
mod evidence_error_display_tests;
#[cfg(test)]
mod evidence_error_source_tests;
#[cfg(test)]
mod evidence_prefix_tests;
#[cfg(test)]
mod evidence_refname_tests;
#[cfg(test)]
mod is_evidence_name_tests;
#[cfg(test)]
mod missing_names_tests;
#[cfg(test)]
mod utc_time_text_tests;

pub use evidence_attachment::EvidenceAttachment;
pub use evidence_checked::EvidenceChecked;
pub use evidence_entry::EvidenceEntry;
pub use evidence_error::EvidenceError;
pub use evidence_file::EvidenceFile;
pub use evidence_for::evidence_for;
pub use evidence_gap::EvidenceGap;
pub use evidence_prefix::evidence_prefix;
pub use evidence_record::EvidenceRecord;
pub use evidence_refname::evidence_refname;
pub use evidence_rule::EvidenceRule;
pub use evidence_stage::EvidenceStage;
pub use is_evidence_name::is_evidence_name;
pub use missing_evidence::missing_evidence;
pub use missing_names::missing_names;
pub use record_evidence::record_evidence;
pub use record_evidence_answer::RecordEvidenceAnswer;

pub(crate) use decode_evidence_record::decode_evidence_record;
pub(crate) use encode_evidence_record::encode_evidence_record;
pub(crate) use read_evidence_ref::read_evidence_ref;
pub(crate) use utc_time_text::utc_time_text;
