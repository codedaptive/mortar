//! guard: installs and reads Wuji's git hooks and decides that only Wuji moves integration and origin.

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
mod guard_error;
mod guard_error_display;
mod guard_error_source;
mod guard_hook;
mod guard_hook_names;
mod guard_hook_script;
mod guard_install;
mod guard_state;
mod guard_status;
mod guard_verdict;
mod hook_mode;
mod hook_state;
mod hook_state_mortar;
mod hooks_path_error;
mod hooks_path_error_display;
mod hooks_path_error_source;
mod old_guard_hook_script;
mod parse_guard_config;
mod read_guard_config;
mod read_hooks;
mod read_optional;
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
pub use guard_error::GuardError;
pub use guard_hook::GuardHook;
pub use guard_install::guard_install;
pub use guard_state::GuardState;
pub use guard_status::guard_status;
pub use guard_verdict::GuardVerdict;
pub use hook_state::HookState;
pub use hooks_path_error::HooksPathError;
pub use read_guard_config::read_guard_config;
pub use rewrite_old_guard_hooks::rewrite_old_guard_hooks;
