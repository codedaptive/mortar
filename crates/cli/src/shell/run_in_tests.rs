//! Pure tests of run_in's git floor, rename's move and folder-read ordering, with all three reads faked.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};

use gitio::Version;

use super::below_floor::below_floor;
use super::{git_floor_report, run_in, ShellIo};
use crate::context::{context_report, ContextError};
use crate::report::{failure_report, ExitCode, Report};

/// A floor refusal must precede the folder read, even if its report would still win afterward.
#[test]
fn below_floor_refuses_before_reading_folder() {
    let version_calls = Cell::new(0);
    let move_calls = Cell::new(0);
    let folder_calls = Cell::new(0);
    let cwd = Path::new("/virtual/wuji-folder");
    let move_old_state = |_: &str, _: &Path| {
        move_calls.set(move_calls.get() + 1);
        Ok(Vec::new())
    };
    let read_version = || {
        version_calls.set(version_calls.get() + 1);
        Err(below_floor())
    };
    let read_folder = |path: &Path| {
        folder_calls.set(folder_calls.get() + 1);
        Err(ContextError::NotAFolder { toplevel: path.to_path_buf() })
    };
    let io = ShellIo { read_version: &read_version, move_old_state: &move_old_state, read_folder: &read_folder };
    let error = below_floor();

    let (report, json) = run_in(&["status".to_string()], cwd, &io);

    assert_eq!(report, git_floor_report("status", "status", &error));
    assert!(!json);
    assert_eq!(version_calls.get(), 1);
    assert_eq!(move_calls.get(), 0);
    assert_eq!(folder_calls.get(), 0);
}

#[test]
fn floor_version_proceeds_to_folder_read() {
    let version_calls = Cell::new(0);
    let move_calls = Cell::new(0);
    let folder_calls = Cell::new(0);
    let cwd = Path::new("/virtual/wuji-folder");
    let move_old_state = |_: &str, _: &Path| {
        move_calls.set(move_calls.get() + 1);
        Ok(Vec::new())
    };
    let read_version = || {
        version_calls.set(version_calls.get() + 1);
        Ok(Version { major: 2, minor: 46, patch: 0 })
    };
    let read_folder = |path: &Path| {
        folder_calls.set(folder_calls.get() + 1);
        Err(ContextError::NotAFolder { toplevel: path.to_path_buf() })
    };
    let io = ShellIo { read_version: &read_version, move_old_state: &move_old_state, read_folder: &read_folder };
    let error = ContextError::NotAFolder { toplevel: cwd.to_path_buf() };

    let (report, json) = run_in(&["status".to_string()], cwd, &io);

    assert_eq!(report, context_report("status", &error));
    assert!(!json);
    assert_eq!(version_calls.get(), 1);
    assert_eq!(move_calls.get(), 1);
    assert_eq!(folder_calls.get(), 1);
}

#[test]
fn unreadable_version_refuses_before_reading_folder() {
    let version_calls = Cell::new(0);
    let move_calls = Cell::new(0);
    let folder_calls = Cell::new(0);
    let cwd = Path::new("/virtual/wuji-folder");
    let move_old_state = |_: &str, _: &Path| {
        move_calls.set(move_calls.get() + 1);
        Ok(Vec::new())
    };
    let read_version = || {
        version_calls.set(version_calls.get() + 1);
        Version::parse(b"not git\n")
    };
    let read_folder = |path: &Path| {
        folder_calls.set(folder_calls.get() + 1);
        Err(ContextError::NotAFolder { toplevel: path.to_path_buf() })
    };
    let io = ShellIo { read_version: &read_version, move_old_state: &move_old_state, read_folder: &read_folder };
    let error = Version::parse(b"not git\n").unwrap_err();

    let (report, json) = run_in(&["status".to_string()], cwd, &io);

    assert_eq!(report, git_floor_report("status", "status", &error));
    assert!(!json);
    assert_eq!(version_calls.get(), 1);
    assert_eq!(move_calls.get(), 0);
    assert_eq!(folder_calls.get(), 0);
}

#[test]
fn help_skips_both_reads_and_reports_no_runner() {
    let version_calls = Cell::new(0);
    let move_calls = Cell::new(0);
    let folder_calls = Cell::new(0);
    let cwd = Path::new("/virtual/wuji-folder");
    let move_old_state = |_: &str, _: &Path| {
        move_calls.set(move_calls.get() + 1);
        Ok(Vec::new())
    };
    let read_version = || {
        version_calls.set(version_calls.get() + 1);
        Err(below_floor())
    };
    let read_folder = |path: &Path| {
        folder_calls.set(folder_calls.get() + 1);
        Err(ContextError::NotAFolder { toplevel: path.to_path_buf() })
    };
    let io = ShellIo { read_version: &read_version, move_old_state: &move_old_state, read_folder: &read_folder };

    let (report, json) = run_in(&["help".to_string()], cwd, &io);

    assert_eq!(
        report,
        Report {
            verb: "help".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec!["the verb help is in the verb table but has no runner".to_string()],
            owner: None,
            next: "repeat the same command".to_string(),
            fields: Vec::new(),
        }
    );
    assert!(!json);
    assert_eq!(version_calls.get(), 0);
    assert_eq!(move_calls.get(), 0);
    assert_eq!(folder_calls.get(), 0);
}

/// A verb that reads the store makes the rename's move once, after the version read and before the folder read; a
/// refusal of the move is the report and no folder is read; the old files it left are named after the verb's lines.
#[test]
fn a_store_verb_moves_the_old_state_between_the_floor_and_the_folder() {
    let cwd = Path::new("/virtual/wuji-folder");
    let refusal = Report {
        verb: "status".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["both store folders are there".to_string()],
        owner: None,
        next: "keep the one in use and move the other out of the store by hand".to_string(),
        fields: Vec::new(),
    };
    let mut left_report = context_report("status", &ContextError::NotAFolder { toplevel: cwd.to_path_buf() });
    left_report
        .lines
        .push("left under its old name, beside a new-named one: /virtual/.git/mortar-join.json".to_string());
    let rows = [
        (
            Ok::<Vec<PathBuf>, Report>(Vec::new()),
            context_report("status", &ContextError::NotAFolder { toplevel: cwd.to_path_buf() }),
            vec!["version", "move status", "folder"],
        ),
        (Err(refusal.clone()), refusal, vec!["version", "move status"]),
        (
            Ok(vec![PathBuf::from("/virtual/.git/mortar-join.json")]),
            left_report,
            vec!["version", "move status", "folder"],
        ),
    ];
    for (moved, expected, events) in rows {
        let log = RefCell::new(Vec::new());
        let read_version = || {
            log.borrow_mut().push("version".to_string());
            Ok(Version { major: 2, minor: 46, patch: 0 })
        };
        let move_old_state = |verb: &str, _: &Path| {
            log.borrow_mut().push(format!("move {verb}"));
            moved.clone()
        };
        let read_folder = |path: &Path| {
            log.borrow_mut().push("folder".to_string());
            Err(ContextError::NotAFolder { toplevel: path.to_path_buf() })
        };
        let io = ShellIo { read_version: &read_version, move_old_state: &move_old_state, read_folder: &read_folder };

        let (report, _) = run_in(&["status".to_string()], cwd, &io);

        assert_eq!(report, expected, "{moved:?}");
        assert_eq!(*log.borrow(), events, "{moved:?}");
    }
}

/// Install and guard-hook read no store, so they never make the rename's move; with --actor each stops at its
/// usage refusal (exit 2) before it runs.
#[test]
fn setup_and_hook_verbs_never_move_the_old_state() {
    let cwd = Path::new("/virtual/wuji-folder");
    for verb in ["install", "guard-hook"] {
        let move_calls = Cell::new(0);
        let folder_calls = Cell::new(0);
        let read_version = || Ok(Version { major: 2, minor: 46, patch: 0 });
        let move_old_state = |verb: &str, _: &Path| {
            move_calls.set(move_calls.get() + 1);
            Err(failure_report(verb, "the move ran"))
        };
        let read_folder = |path: &Path| {
            folder_calls.set(folder_calls.get() + 1);
            Err(ContextError::NotAFolder { toplevel: path.to_path_buf() })
        };
        let io = ShellIo { read_version: &read_version, move_old_state: &move_old_state, read_folder: &read_folder };

        let (report, _) = run_in(&[verb.to_string(), "--actor".to_string(), "a".to_string()], cwd, &io);

        assert_eq!(report.exit, ExitCode::Usage, "{verb}: {report:?}");
        assert_eq!(move_calls.get(), 0, "{verb}");
        assert_eq!(folder_calls.get(), 0, "{verb}");
    }
}
