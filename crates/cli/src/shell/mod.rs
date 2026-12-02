//! The shell every verb runs in: the git floor check it makes first (for every verb but help, install, uninstall
//! and guard-hook), the rename's move it makes next (for every verb that reads the store), the context it builds,
//! the config it loads, and the one entry point.

mod checks_git_floor;
mod common_dir_refusal;
mod config_refusal;
mod floor_command;
mod git_floor;
mod git_floor_report;
mod hook_step_report;
mod left_old_lines;
mod load_config;
mod missing_config_report;
mod move_old_state;
mod moves_store;
mod refs_outcome_report;
mod rename_error_report;
mod run;
mod run_in;
mod shell_context;
mod shell_io;

#[cfg(test)]
mod below_floor;
#[cfg(test)]
mod checks_git_floor_tests;
#[cfg(test)]
mod common_dir_refusal_tests;
#[cfg(test)]
mod config_refusal_tests;
#[cfg(test)]
mod floor_command_tests;
#[cfg(test)]
mod git_floor_report_tests;
#[cfg(test)]
mod git_floor_tests;
#[cfg(test)]
mod hook_step_report_tests;
#[cfg(test)]
mod left_old_lines_tests;
#[cfg(test)]
mod missing_config_report_tests;
#[cfg(test)]
mod moves_store_tests;
#[cfg(test)]
mod refs_outcome_report_tests;
#[cfg(test)]
mod rename_error_report_tests;
#[cfg(test)]
mod run_in_tests;

pub(crate) use checks_git_floor::checks_git_floor;
pub(crate) use common_dir_refusal::common_dir_refusal;
pub(crate) use floor_command::floor_command;
pub(crate) use git_floor::git_floor;
pub(crate) use git_floor_report::git_floor_report;
pub(crate) use hook_step_report::hook_step_report;
pub(crate) use left_old_lines::left_old_lines;
pub(crate) use load_config::load_config;
pub(crate) use missing_config_report::missing_config_report;
pub(crate) use move_old_state::move_old_state;
pub(crate) use moves_store::moves_store;
pub(crate) use refs_outcome_report::refs_outcome_report;
pub(crate) use rename_error_report::rename_error_report;
pub(crate) use run::run;
pub(crate) use run_in::run_in;
pub(crate) use shell_context::ShellContext;
pub(crate) use shell_io::ShellIo;

pub(crate) use config_refusal::config_refusal;
