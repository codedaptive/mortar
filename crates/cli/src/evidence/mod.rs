//! `ccwuji evidence (add | list)`: its words, the commit a word names, the file add attaches, the reports of add and
//! list in the cli's words, and the runners (SPEC-cli 06; land's evidence, SPEC-land 10).

mod evidence_add_report;
mod evidence_add_words;
mod evidence_error_report;
mod evidence_list_report;
mod evidence_target;
mod evidence_words;
mod parse_evidence_args;
mod read_evidence_file;
mod record_json;
mod record_value;
mod resolve_evidence_target;
mod run_evidence;
mod run_evidence_add;
mod run_evidence_list;
mod unknown_target_report;

#[cfg(test)]
mod evidence_add_report_tests;
#[cfg(test)]
mod evidence_error_report_tests;
#[cfg(test)]
mod evidence_list_report_tests;
#[cfg(test)]
mod parse_evidence_args_tests;
#[cfg(test)]
mod record_json_tests;
#[cfg(test)]
mod record_value_tests;
#[cfg(test)]
mod unknown_target_report_tests;

pub(crate) use evidence_add_report::evidence_add_report;
pub(crate) use evidence_add_words::EvidenceAddWords;
pub(crate) use evidence_error_report::evidence_error_report;
pub(crate) use evidence_list_report::evidence_list_report;
pub(crate) use evidence_target::EvidenceTarget;
pub(crate) use evidence_words::EvidenceWords;
pub(crate) use parse_evidence_args::parse_evidence_args;
pub(crate) use read_evidence_file::read_evidence_file;
pub(crate) use record_json::record_json;
pub(crate) use record_value::record_value;
pub(crate) use resolve_evidence_target::resolve_evidence_target;
pub(crate) use run_evidence::run_evidence;
pub(crate) use run_evidence_add::run_evidence_add;
pub(crate) use run_evidence_list::run_evidence_list;
pub(crate) use unknown_target_report::unknown_target_report;
