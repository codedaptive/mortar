//! `mr install` and `mr uninstall`: placing the binary in `~/.local/bin`, the `mr` link, the
//! harness skill files, install's record, and uninstall by that record.

mod apply_failure;
mod apply_install;
mod apply_step;
mod binary_at;
mod choose_harnesses;
mod content_hash;
mod decode_record;
mod dir_position;
mod encode_record;
mod exports;
mod find_harness;
mod fresh_temp;
mod harness_spec;
mod harnesses;
mod home_unset_refusal;
mod install_env;
mod install_facts;
mod install_in;
mod install_item;
mod install_options;
mod install_paths;
mod install_paths_for;
mod install_plan;
mod install_report;
mod install_step;
mod item_json;
mod item_line;
mod item_state;
mod link_at;
mod link_plan;
mod make_dirs;
mod merge_record;
mod observe_item;
mod on_install_map;
mod package_prefixes;
mod parse_install_args;
mod parse_picker_answer;
mod path_facts;
mod placement_skip;
mod plan_install;
mod plan_link;
mod plan_placement;
mod plan_skills;
mod plan_uninstall;
mod random_token;
mod read_install_facts;
mod read_path_facts;
mod read_record;
mod record_item;
mod run_install;
mod run_uninstall;
mod skill_at;
mod skill_command;
mod skill_location;
mod skill_path;
mod skill_text;
mod step_record;
mod temp_path;
mod uninstall_failure;
mod uninstall_in;
mod uninstall_plan;
mod uninstall_report;
mod windows_refusal;
mod write_record;

// Install makes a symlink and sets an exec bit, and is refused on Windows (SPEC-cli 07).
#[cfg(all(test, unix))]
mod integration;
#[cfg(test)]
mod apply_failure_tests;
#[cfg(test)]
mod choose_harnesses_tests;
#[cfg(test)]
mod content_hash_tests;
#[cfg(test)]
mod decode_record_tests;
#[cfg(test)]
mod dir_position_tests;
#[cfg(test)]
mod encode_record_tests;
#[cfg(test)]
mod find_harness_tests;
#[cfg(test)]
mod fresh_temp_tests;
#[cfg(test)]
mod harnesses_tests;
#[cfg(test)]
mod home_unset_refusal_tests;
#[cfg(test)]
mod install_paths_for_tests;
#[cfg(test)]
mod install_report_tests;
#[cfg(test)]
mod item_json_tests;
#[cfg(test)]
mod item_line_tests;
#[cfg(test)]
mod merge_record_tests;
#[cfg(test)]
mod on_install_map_tests;
#[cfg(test)]
mod parse_install_args_tests;
#[cfg(test)]
mod parse_picker_answer_tests;
#[cfg(test)]
mod placement_skip_tests;
#[cfg(test)]
mod plan_install_tests;
#[cfg(test)]
mod plan_link_tests;
#[cfg(test)]
mod plan_placement_tests;
#[cfg(test)]
mod plan_skills_tests;
#[cfg(test)]
mod plan_uninstall_tests;
#[cfg(test)]
mod skill_command_tests;
#[cfg(test)]
mod skill_path_tests;
#[cfg(test)]
mod skill_text_tests;
#[cfg(test)]
mod step_record_tests;
#[cfg(test)]
mod temp_path_tests;
#[cfg(test)]
mod uninstall_failure_tests;
#[cfg(test)]
mod uninstall_report_tests;
#[cfg(test)]
mod windows_refusal_tests;

pub(crate) use exports::*;
