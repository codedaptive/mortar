use crate::support::{assert_snapshot_written, blob, write, Fixture};
use snapshot::{run_in_group, snapshot_folder_formatted, Formatter, FormatterResult, GroupRunEnd, DEFAULT_SIZE_CAP};
use std::{ffi::OsString, path::PathBuf, time::Duration};
// Unix only: these serve the tests below whose formatter_script writes through testkit's write_git_shim or whose
// shim_child writes through testkit's write_git_path_shim, both cfg(unix) (they set an exec bit); Windows starts no
// #!/bin/sh script as a program.
#[cfg(unix)]
use crate::support::{child_repo, fixture_target, formatter_script, shim_child, write_child_outcome};
// Unix only: these serve the tests below whose formatter_script writes through testkit's write_git_shim or whose
// shim_child writes through testkit's write_git_path_shim, both cfg(unix) (they set an exec bit); Windows starts no
// #!/bin/sh script as a program.
#[cfg(unix)]
use {gitio::Oid, snapshot::{folder_saved_state, SnapshotOutcome}, std::fs};

/// The OS's text for spawning a program that does not exist (ENOENT on Unix, ERROR_FILE_NOT_FOUND on Windows). On
/// Windows only the code is matched: the message before it is in the system's language.
#[cfg(unix)]
const MISSING_PROGRAM: &str = "No such file or directory";
#[cfg(windows)]
const MISSING_PROGRAM: &str = "(os error 2)";

// Unix only: formatter_script writes it with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit);
// Windows starts no #!/bin/sh script as a program.
#[cfg(unix)]
#[test]
fn rewriting_formatter_runs_once_with_literal_argv_in_folder_and_snapshot_saves_its_output() {
    // Joins snapshot_folder_formatted -> real child argv/cwd/file writes -> gitio tree/commit -> oplog apply.
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"unformatted tracked\n");
    write(&f.repo.path, "-dash.txt", b"unformatted dash\n");
    write(&f.repo.path, "space file.txt", b"unformatted space\n");
    let before_index = fs::read(f.common.join("index")).unwrap();
    let (formatter, trace) = formatter_script(&f, b"for path in \"$@\"; do printf 'formatted\\n' >\"$path\"; done\n");
    let saved = snapshot_folder_formatted(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP, Some(&formatter)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    let formatted = saved.formatted.as_ref().unwrap();
    assert_eq!(formatted.program, formatter.program);
    assert_eq!(formatted.args, formatter.args);
    assert_eq!(formatted.paths, vec![PathBuf::from("root.txt"), PathBuf::from("-dash.txt"), PathBuf::from("space file.txt")]);
    assert_eq!(formatted.result, FormatterResult::Formatted);
    assert_eq!(fs::read(&trace).unwrap(), b"literal $(touch unexpected)\0--\0root.txt\0-dash.txt\0space file.txt\0");
    assert_eq!(fs::read(trace.with_extension("count")).unwrap(), b"run\n");
    let cwd = fs::read_to_string(trace.with_extension("cwd")).unwrap();
    assert_eq!(fs::canonicalize(cwd.trim_end()).unwrap(), fs::canonicalize(&f.repo.path).unwrap());
    for name in ["root.txt", "-dash.txt", "space file.txt"] {
        assert_eq!(blob(&f.git, &saved.tree, name), b"formatted\n");
        assert_eq!(fs::read(f.repo.path.join(name)).unwrap(), b"formatted\n");
    }
    assert!(!f.repo.path.join("unexpected").exists(), "configured argv must not be shell-evaluated");
    assert_eq!(fs::read(f.common.join("index")).unwrap(), before_index);
    let log_before = fs::read(oplog::oplog_path(&f.common)).unwrap();
    let trace_before = fs::read(&trace).unwrap();
    assert!(folder_saved_state(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    write(&f.repo.path, "root.txt", b"dirty again\n");
    assert!(!folder_saved_state(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap().saved);
    assert_eq!(fs::read(&trace).unwrap(), trace_before);
    assert_eq!(fs::read(trace.with_extension("count")).unwrap(), b"run\n");
    assert_eq!(fs::read(f.repo.path.join("root.txt")).unwrap(), b"dirty again\n");
    assert_eq!(fs::read(oplog::oplog_path(&f.common)).unwrap(), log_before);
}

// Unix only: formatter_script writes it with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit);
// Windows starts no #!/bin/sh script as a program.
#[cfg(unix)]
#[test]
fn exit_one_is_reported_with_code_and_stderr_but_snapshot_still_records_unformatted_files() {
    // Joins real formatter exit/stderr -> FormatterResult::Failed -> snapshot tree and durable Done operation.
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"save despite formatter failure\n");
    let (formatter, trace) = formatter_script(&f, b"printf 'formatter said no\\n' >&2\nexit 1\n");
    let saved = snapshot_folder_formatted(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP, Some(&formatter)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    let formatted = saved.formatted.as_ref().unwrap();
    assert_eq!(formatted.program, formatter.program);
    assert_eq!(formatted.args, formatter.args);
    assert_eq!(formatted.paths, vec![PathBuf::from("root.txt")]);
    assert_eq!(formatted.result, FormatterResult::Failed { code: Some(1), stderr: "formatter said no\n".into() });
    assert_eq!(blob(&f.git, &saved.tree, "root.txt"), b"save despite formatter failure\n");
    assert_eq!(fs::read(&trace).unwrap(), b"literal $(touch unexpected)\0--\0root.txt\0");
    assert_eq!(fs::read(trace.with_extension("count")).unwrap(), b"run\n");
}

#[test]
fn missing_formatter_is_spawn_failed_and_does_not_prevent_snapshot_or_log() {
    // Joins the OS's actual missing-program spawn error -> listed SpawnFailed cause -> successful gitio/oplog snapshot.
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"save despite missing program\n");
    let formatter = Formatter { program: f.common.join("not-installed-formatter"), args: vec!["--".into()], timeout: Duration::from_secs(60) };
    assert!(!formatter.program.exists());
    let saved = snapshot_folder_formatted(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP, Some(&formatter)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    let formatted = saved.formatted.as_ref().unwrap();
    assert_eq!(formatted.program, formatter.program);
    assert_eq!(formatted.args, formatter.args);
    assert_eq!(formatted.paths, vec![PathBuf::from("root.txt")]);
    match &formatted.result {
        FormatterResult::SpawnFailed { error } => assert!(error.contains(MISSING_PROGRAM), "{error}"),
        other => panic!("expected missing-program SpawnFailed, got {other:?}"),
    }
    assert_eq!(blob(&f.git, &saved.tree, "root.txt"), b"save despite missing program\n");
}

#[test]
fn public_runner_reports_a_missing_program_as_spawn_failed() {
    // Joins run_in_group -> the OS's own missing-program spawn error -> GroupRunEnd::SpawnFailed.
    let f = Fixture::new(&[]);
    let GroupRunEnd::SpawnFailed { error } = run_in_group(&f.common.join("no-such-program"), &Vec::<OsString>::new(), &f.repo.path, Duration::from_secs(60)) else { panic!("expected spawn failure") };
    assert!(error.contains(MISSING_PROGRAM), "{error}");
}

// Unix only: formatter_script writes it with testkit's write_git_shim, which is cfg(unix) (it sets an exec bit);
// Windows starts no #!/bin/sh script as a program.
#[cfg(unix)]
#[test]
fn clean_folder_has_no_formatter_invocation_but_first_snapshot_is_written() {
    // Joins real clean git status -> no eligible argv/no child -> first snapshot still creates the snap ref.
    let f = Fixture::new(&[]);
    let (formatter, trace) = formatter_script(&f, b"exit 77\n");
    let saved = snapshot_folder_formatted(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP, Some(&formatter)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    assert_eq!(saved.formatted, None);
    assert!(!trace.exists());
    assert!(!trace.with_extension("count").exists());
    assert_eq!(blob(&f.git, &saved.tree, "root.txt"), b"base\n");
}

// Unix only: shim_child writes its git shim with testkit's write_git_path_shim, which is cfg(unix) (it sets an exec
// bit); Windows starts no #!/bin/sh script as a program.
#[cfg(unix)]
#[test]
fn no_formatter_skips_git_status_and_returns_none_while_saving_changed_files() {
    // Joins snapshot_folder_formatted(None) -> no formatter status dependency -> real tree/oplog save.
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"no formatter configured\n");
    let marker = f.common.join("unexpected-status-call");
    let outcome = shim_child(&f, b"if [ \"$#\" -eq 7 ] && [ \"$1\" = -C ] && [ \"$2\" = \"$MORTAR_CHILD_REPO\" ] && [ \"$3\" = status ] && [ \"$4\" = --porcelain=v2 ] && [ \"$5\" = -z ] && [ \"$6\" = --untracked-files=all ] && [ \"$7\" = --no-renames ]; then printf 'called\\n' >\"$MORTAR_STATUS_MARKER\"; exit 71; fi\nexec \"$real_git\" \"$@\"\n",
        "formatter::no_formatter_snapshot_child", &[("MORTAR_STATUS_MARKER", marker.clone().into_os_string())]);
    let [written, commit, tree, formatted] = outcome.splitn(4, ' ').collect::<Vec<_>>()[..] else { panic!("outcome {outcome:?}") };
    assert_eq!(formatted, "None");
    let saved = SnapshotOutcome {
        commit: Oid::parse(commit).unwrap(), tree: Oid::parse(tree).unwrap(), written: written == "true", refused: vec![], formatted: None,
    };
    assert_snapshot_written(&f, &saved, &f.head);
    assert!(!marker.exists());
    assert_eq!(blob(&f.git, &saved.tree, "root.txt"), b"no formatter configured\n");
}

/// Child half of the test above: snapshot_folder_formatted with no formatter through the shim, answered as
/// "<written> <commit> <tree> <formatted>".
// Unix only: the child half of a test whose git shim testkit's write_git_path_shim writes, which is cfg(unix).
#[cfg(unix)]
#[test]
#[ignore = "run only as a shim_child child"]
fn no_formatter_snapshot_child() {
    let saved = snapshot_folder_formatted(&child_repo(),&fixture_target(), &[], DEFAULT_SIZE_CAP, None).unwrap();
    write_child_outcome(&format!("{} {} {} {:?}", saved.written, saved.commit, saved.tree, saved.formatted));
}
