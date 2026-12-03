//! Needing a path outside the work order: adding it to a folder's cone and record, recording each widening in
//! needs.jsonl, reading those records back, listing the gaps, and counting the request branches made.

mod add_needed;
mod append_need_line;
mod encode_need_line;
mod gaps;
mod need;
mod need_log;
mod need_path;
mod need_record;
mod need_record_for;
mod need_records;
mod needs_path;
mod parse_need_log;
mod read_need_log;
mod requests_made;

#[cfg(test)]
mod add_needed_tests;
#[cfg(test)]
mod gaps_tests;
#[cfg(test)]
mod need_path_tests;
#[cfg(test)]
mod encode_need_line_tests;
#[cfg(test)]
mod parse_need_log_tests;
#[cfg(test)]
mod need_record_for_tests;
#[cfg(test)]
mod requests_made_tests;

pub(crate) use add_needed::add_needed;
pub(crate) use append_need_line::append_need_line;
pub(crate) use encode_need_line::encode_need_line;
pub use gaps::gaps;
pub use need::need;
pub use need_log::NeedLog;
pub(crate) use need_path::need_path;
pub use need_record::NeedRecord;
pub(crate) use need_record_for::need_record_for;
pub use need_records::need_records;
pub(crate) use needs_path::needs_path;
pub(crate) use parse_need_log::parse_need_log;
pub(crate) use read_need_log::read_need_log;
pub use requests_made::requests_made;
