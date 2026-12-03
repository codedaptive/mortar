//! guard: installs and reads Wuji's git hooks and decides that only Wuji moves integration and origin
//! and the evidence refs, and that origin moves forward only with its publish evidence.

mod check_hooks_path;
mod classify_hook;
mod create_with_redraw;
mod decide_config_write;
mod decide_hook_writes;
mod decide_hooks_path;
mod decide_hooks_path_for;
mod draw_temp_path;
mod guard_config_path;
mod guard_config_text;
mod guard_decide;
mod guard_decide_with_evidence;
mod guard_error;
mod guard_error_display;
mod guard_error_source;
mod guard_hook;
mod guard_hook_names;
mod guard_hook_script;
mod guard_install;
mod guard_owner;
mod guard_state;
mod guard_status;
mod guard_verdict;
mod guarded_push;
mod hook_line;
mod hook_lines;
mod hook_mode;
mod hook_state;
mod hook_state_mortar;
mod hook_value;
mod hooks_path_error;
mod hooks_path_error_display;
mod hooks_path_error_source;
mod intended;
mod is_zero;
mod old_guard_hook_script;
mod origin_evidence;
mod parse_guard_config;
mod read_guard_config;
mod read_guard_evidence;
mod read_hooks;
mod read_line;
mod read_optional;
mod read_value;
mod rewrite_old_guard_hooks;
mod rewrite_old_hooks_in;
mod set_exec_bits;
mod write_replacing;

#[cfg(test)]
mod classify_hook_tests;
#[cfg(test)]
mod create_with_redraw_tests;
#[cfg(test)]
mod decide_config_write_tests;
#[cfg(test)]
mod decide_hook_writes_tests;
#[cfg(test)]
mod decide_hooks_path_for_tests;
#[cfg(test)]
mod decide_hooks_path_tests;
#[cfg(test)]
mod draw_temp_path_tests;
#[cfg(test)]
mod guard_config_path_tests;
#[cfg(test)]
mod guard_decide_tests;
#[cfg(test)]
mod guard_decide_with_evidence_tests;
#[cfg(test)]
mod guard_error_display_tests;
#[cfg(test)]
mod guard_error_source_tests;
#[cfg(test)]
mod guard_hook_script_tests;
#[cfg(test)]
mod hooks_path_error_display_tests;
#[cfg(test)]
mod hooks_path_error_source_tests;
#[cfg(test)]
mod old_guard_hook_script_tests;
#[cfg(test)]
mod parse_guard_config_tests;

pub use check_hooks_path::check_hooks_path;
pub use guard_decide::guard_decide;
pub use guard_decide_with_evidence::guard_decide_with_evidence;
pub use guard_error::GuardError;
pub use guard_hook::GuardHook;
pub use guard_install::guard_install;
pub use guard_state::GuardState;
pub use guard_status::guard_status;
pub use guard_verdict::GuardVerdict;
pub use hook_state::HookState;
pub use hooks_path_error::HooksPathError;
pub use origin_evidence::OriginEvidence;
pub use read_guard_config::read_guard_config;
pub use read_guard_evidence::read_guard_evidence;
pub use rewrite_old_guard_hooks::rewrite_old_guard_hooks;
