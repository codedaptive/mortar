//! `ccwuji init`: its arguments, what it decides against the config already there, and its report.

mod check_require_name;
mod check_save_pattern;
mod decide_init;
mod init_decision;
mod init_flag_value;
mod init_read;
mod init_options;
mod init_report;
mod parse_init_args;
mod parse_zone_flag;
mod read_list_flag;
mod read_once_flag;
mod read_rule_flag;
mod run_init;

#[cfg(test)]
mod check_require_name_tests;
#[cfg(test)]
mod check_save_pattern_tests;
#[cfg(test)]
mod decide_init_tests;
#[cfg(test)]
mod init_flag_value_tests;
#[cfg(test)]
mod init_report_tests;
#[cfg(test)]
mod parse_init_args_tests;
#[cfg(test)]
mod parse_zone_flag_tests;
#[cfg(test)]
mod read_list_flag_tests;
#[cfg(test)]
mod read_once_flag_tests;
#[cfg(test)]
mod read_rule_flag_tests;

pub(crate) use decide_init::decide_init;
pub(crate) use init_decision::InitDecision;
pub(crate) use init_options::InitOptions;
pub(crate) use init_report::init_report;
pub(crate) use parse_init_args::parse_init_args;
pub(crate) use run_init::run_init;

pub(crate) use check_require_name::check_require_name;
pub(crate) use check_save_pattern::check_save_pattern;
pub(crate) use init_flag_value::init_flag_value;
pub(crate) use init_read::InitRead;
pub(crate) use parse_zone_flag::parse_zone_flag;
pub(crate) use read_list_flag::read_list_flag;
pub(crate) use read_once_flag::read_once_flag;
pub(crate) use read_rule_flag::read_rule_flag;
