//! One command line, from the words to the report the binary prints: the line is parsed, the installed git is checked
//! against gitio's floor, a repository laid out under the old names is moved to the new ones (the rename's move, for
//! every verb that reads the store), and the verb run. The body is shell/run_in.rs; run gives it the real reads:
//! git's version from `cwd`, shell::move_old_state and read_folder_context. Help and --version are never asked
//! here: entry::main_entry answers every line that asks for them before run is called. The floor check comes before
//! any folder or config read, for every verb but help, install, uninstall and guard-hook (shell/checks_git_floor.rs
//! says why); a line parse_args cannot read, a folder or guard line naming none of its sub-verbs included, is
//! answered before it.
//! No unit test: run only wires real git into run_in. shell/run_in_tests and shell/git_floor_tests cover the floor
//! check, the rename's move and their order before the folder read with all three faked; the tests in src
//! (context/context_report_tests, args/usage_report_tests, actor_for_tests, repository_report_tests,
//! missing_config_report_tests, shell/checks_git_floor_tests, shell/git_floor_report_tests, shell/moves_store_tests,
//! shell/rename_error_report_tests, shell/refs_outcome_report_tests, shell/left_old_lines_tests) cover what it
//! reports. The integration test crates/cli/tests/rename_runs covers the real rename's move (run inside the
//! log_restore_runs target). The integration test crates/cli/tests/log_restore_runs/run_git_floor_tests.rs covers the real version read: with git
//! 2.45.2 first on PATH, `ccwuji join` outside any git repository is refused by the floor, exit 3; with 2.46.0 it
//! passes the floor and is a usage error, exit 2, outcome "not-a-repository", next "run ccwuji join inside the git repository"
//! (ccwuji_join_with_git_2_46_outside_a_repository_is_usage_not_a_repository, which also covers an agent verb outside any git
//! repository); `ccwuji log`, a read-only verb, outside any git repository is exit 2, outcome "not-a-repository"
//! (ccwuji_log_outside_a_repository_is_usage_not_a_repository). The other cases are integration tests to write (not written
//! here, except where noted), with the ccwuji binary as a child process in a throwaway repository: an unknown verb is
//! exit 2 listing the verbs; `ccwuji init` without --actor is exit 2; with --json stdout holds one JSON object and nothing
//! else, also for a usage error; a verb that needs the config is a configuration error without one, exit 2, outcome
//! "no-config", next "ccwuji init" (written: crates/cli/tests/save_join_runs/saves.rs,
//! zone_save_refuses_and_missing_config_is_usage_before_any_work); a harness verb that needs the config, run outside any
//! git repository, is exit 2, outcome "not-a-repository" (with the first such verb); `ccwuji guard-hook` runs in any
//! repository with no folder and no --actor, and --actor with
//! it is exit 2 (written: crates/cli/tests/guard_runs/guard.rs,
//! guard_allow_is_silent_in_plain_and_json_without_actor_or_folder); `ccwuji install -y` then `ccwuji uninstall`, with
//! HOME a throwaway folder and outside any git repository, are exit 0 and leave HOME as it was; install or uninstall with
//! --actor is exit 2; every report names its verb ("" when none was read).

use std::path::Path;

use gitio::Git;

use super::{move_old_state, run_in, ShellIo};
use crate::context::read_folder_context;
use crate::report::Report;

/// The report of `argv` (without the program name) run in `cwd`, and whether to render it as JSON: run_in with
/// `Git::new(cwd).version()` answering the floor check, move_old_state making the rename's move and
/// read_folder_context reading the folder.
pub fn run(argv: &[String], cwd: &Path) -> (Report, bool) {
    let io = ShellIo {
        read_version: &|| Git::new(cwd).version(),
        move_old_state: &move_old_state,
        read_folder: &read_folder_context,
    };
    run_in(argv, cwd, &io)
}
