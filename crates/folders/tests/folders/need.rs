use crate::support::{run, setup, Fixture};
use folders::{gaps, make_request_folder, make_zone_folder, need, need_records, sweep_build, FolderError};
use folders::make::read_folder_record;
use folders::record::record_path;
use gitio::Git;
use oplog::{oplog_path, KillPidProbe};
use std::fs;

#[test]
fn need_widens_real_cone_and_record_repeat_is_inert_and_repeated_make_keeps_needed_paths() {
    // Joins need -> gitio sparse_add -> folder record -> gaps -> make/refill union of work-order and needed paths.
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("folder");
    let s = setup(&f.git, &path);
    let made = make_request_folder(&s, "red", "one", &["kit/zone".into()]).unwrap();
    assert!(!path.join("needed").exists());
    assert!(gaps(&made).is_empty());
    let log_before = fs::read(oplog_path(&f.common)).unwrap();
    let covered = need(&f.git, &path, "kit/zone", "test-actor", &KillPidProbe).unwrap();
    assert_eq!(covered.needed_paths, ["kit/zone"]);
    assert!(gaps(&covered).is_empty());
    let record = need(&f.git, &path, "needed/", "test-actor", &KillPidProbe).unwrap();
    let mut expected = made;
    expected.needed_paths = vec!["kit/zone".into(), "needed".into()];
    assert_eq!(record, expected);
    assert_eq!(gaps(&record), ["needed"]);
    assert_eq!(fs::read(path.join("needed/file")).unwrap(), b"needed\n");
    let local = Git::new(&path);
    assert_eq!(run(&local, &["sparse-checkout", "list"]), b"kit/zone\nneeded\n");
    let git_dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_folder_record(&git_dir).unwrap(), Some(record.clone()));
    let record_before = fs::read(record_path(&git_dir)).unwrap();
    let index_before = fs::read(git_dir.join("index")).unwrap();
    assert_eq!(need(&f.git, &path, "needed", "test-actor", &KillPidProbe).unwrap(), record);
    assert_eq!(fs::read(record_path(&git_dir)).unwrap(), record_before);
    assert_eq!(fs::read(git_dir.join("index")).unwrap(), index_before);
    assert_eq!(make_request_folder(&s, "red", "one", &["kit/zone".into()]).unwrap(), record);
    assert_eq!(run(&local, &["sparse-checkout", "list"]), b"kit/zone\nneeded\n");
    assert_eq!(fs::read(path.join("needed/file")).unwrap(), b"needed\n");
    assert_eq!(fs::read(record_path(&git_dir)).unwrap(), record_before);
    assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), log_before);
    assert_eq!(run(&local, &["status", "--porcelain"]), b"");
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
fn repeated_need_finishes_interruption_after_record_write_before_sparse_add() {
    // Joins need's durable-first record write -> sparse-add refused by the git shim (the interrupted need runs in a
    // child with the shim first on PATH) -> repeat completion in this process, without extra ops.
    use crate::support::{assert_child_passed, shim_child};
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("folder");
    make_request_folder(&setup(&f.git, &path), "red", "one", &["kit/zone".into()]).unwrap();
    let output = shim_child("need::interrupted_need_child", &f.common.join("shim-interrupt-need"), br#"if [ "$(git_word 1 "$@")" = sparse-checkout ] && [ "$(git_word 2 "$@")" = add ]; then exit 75; fi
exec "$real_git" "$@"
"#)
        .env("WUJI_TEST_REPO", &f.repo.path).env("WUJI_TEST_FOLDER", &path)
        .output().unwrap();
    assert_child_passed(&output);
    assert!(!path.join("needed").exists());
    let git_dir = f.git.git_dir(&path).unwrap();
    let record = read_folder_record(&git_dir).unwrap().unwrap();
    assert_eq!(record.needed_paths, ["needed"]);
    let bytes = fs::read(record_path(&git_dir)).unwrap();
    let log_before = fs::read(oplog_path(&f.common)).unwrap();
    assert!(!f.common.join("wuji/locks/folders.lock").exists());
    assert_eq!(need(&f.git, &path, "needed", "test-actor", &KillPidProbe).unwrap(), record);
    assert_eq!(fs::read(path.join("needed/file")).unwrap(), b"needed\n");
    assert_eq!(fs::read(record_path(&git_dir)).unwrap(), bytes);
    assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), log_before);
    assert!(!git_dir.join("wuji-folder.json.tmp").exists());
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of repeated_need_finishes_interruption_after_record_write_before_sparse_add"]
fn interrupted_need_child() {
    use std::path::PathBuf;
    let path = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let result = need(&Git::new(path("WUJI_TEST_REPO")), &path("WUJI_TEST_FOLDER"), "needed", "test-actor", &KillPidProbe);
    assert!(matches!(result, Err(FolderError::Git(_))), "{result:?}");
}

#[test]
fn need_refuses_plain_worktree_and_invalid_path_without_adopting_or_changing_record() {
    // Joins need's record/path validation -> untouched real worktree and record, with released lock.
    let f = Fixture::new();
    let plain = f.repo.path.join("plain");
    f.git.worktree_add(&plain, &f.head, None).unwrap();
    let error = need(&f.git, &plain, "needed", "test-actor", &KillPidProbe).unwrap_err();
    assert!(matches!(error, FolderError::NotAFolder { path, .. } if path == plain));
    assert!(!record_path(&f.git.git_dir(&plain).unwrap()).exists());
    assert!(!oplog_path(&f.common).exists());
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("folder");
    make_request_folder(&setup(&f.git, &path), "red", "one", &["kit/zone".into()]).unwrap();
    let record_file = record_path(&f.git.git_dir(&path).unwrap());
    let before_record = fs::read(&record_file).unwrap();
    let before_log = fs::read(oplog_path(&f.common)).unwrap();
    assert!(matches!(need(&f.git, &path, "../outside", "test-actor", &KillPidProbe), Err(FolderError::Plan(_))));
    assert_eq!(fs::read(&record_file).unwrap(), before_record);
    assert_eq!(fs::read(oplog_path(&f.common)).unwrap(), before_log);
    assert!(!f.common.join("wuji/locks/folders.lock").exists());
}

#[test]
fn need_logs_widenings_and_repeats() {
    for (zone_folder, given, clean, gap) in [
        (false, "needed/", "needed", true),
        (false, "kit/zone", "kit/zone", false),
        (false, "Cargo.toml", "Cargo.toml", true),
        (true, "needed", "needed", true),
    ] {
        let f = Fixture::new();
        let path = f.repo.path.join("folder");
        let s = setup(&f.git, &path);
        if zone_folder {
            make_zone_folder(&s, "red", &["kit/zone".into()], Some(&f.head)).unwrap();
        } else {
            run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
            make_request_folder(&s, "red", "one", &["kit/zone".into()]).unwrap();
        }
        let before = oplog::unix_now();
        need(&f.git, &path, given, "bilby", &KillPidProbe).unwrap();
        let after = oplog::unix_now();
        let file = f.common.join("wuji").join("needs.jsonl");
        let bytes = fs::read(&file).unwrap();
        assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), 1, "{given}");
        let log = need_records(&f.git).unwrap();
        assert_eq!(log.unreadable, 0, "{given}");
        assert_eq!(log.records.len(), 1, "{given}");
        let record = &log.records[0];
        assert_eq!(record.zone, "red");
        assert_eq!(record.request.as_deref(), if zone_folder { None } else { Some("one") });
        assert_eq!(record.path, clean);
        assert_eq!(record.gap, gap);
        assert_eq!(record.actor, "bilby");
        assert!((before..=after).contains(&record.time));
        need(&f.git, &path, clean, "another", &KillPidProbe).unwrap();
        assert_eq!(fs::read(&file).unwrap(), bytes, "repeat {given}");
        sweep_build(&f.git, 0).unwrap();
        assert_eq!(fs::read(&file).unwrap(), bytes, "sweep {given}");
    }
}

#[test]
fn need_repairs_record_written_before_log_line() {
    for garbage in [false, true] {
        let f = Fixture::new();
        run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
        let path = f.repo.path.join("folder");
        make_request_folder(&setup(&f.git, &path), "red", "one", &["kit/zone".into()]).unwrap();
        let record = record_path(&f.git.git_dir(&path).unwrap());
        let text = fs::read_to_string(&record).unwrap();
        assert!(text.contains("\"needed_paths\":[]"));
        fs::write(&record, text.replace("\"needed_paths\":[]", "\"needed_paths\":[\"needed\"]")).unwrap();
        let file = f.common.join("wuji").join("needs.jsonl");
        if garbage {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, "garbage\n").unwrap();
        }
        need(&f.git, &path, "needed", "bilby", &KillPidProbe).unwrap();
        let log = need_records(&f.git).unwrap();
        assert_eq!(log.unreadable, usize::from(garbage));
        assert_eq!(log.records.len(), 1);
        assert_eq!(log.records[0].zone, "red");
        assert_eq!(log.records[0].request.as_deref(), Some("one"));
        assert_eq!(log.records[0].path, "needed");
        let bytes = fs::read(&file).unwrap();
        assert_eq!(bytes.iter().filter(|&&b| b == b'\n').count(), if garbage { 2 } else { 1 });
        need(&f.git, &path, "needed", "bilby", &KillPidProbe).unwrap();
        assert_eq!(fs::read(file).unwrap(), bytes);
    }
}

#[test]
fn need_records_reads_missing_and_corrupt_log() {
    use std::io::Write;
    let f = Fixture::new();
    let empty = need_records(&f.git).unwrap();
    assert!(empty.records.is_empty());
    assert_eq!(empty.unreadable, 0);
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("folder");
    make_request_folder(&setup(&f.git, &path), "red", "one", &["kit/zone".into()]).unwrap();
    need(&f.git, &path, "needed", "bilby", &KillPidProbe).unwrap();
    let file = f.common.join("wuji").join("needs.jsonl");
    writeln!(fs::OpenOptions::new().append(true).open(file).unwrap(), "garbage").unwrap();
    need(&f.git, &path, "other", "bilby", &KillPidProbe).unwrap();
    let log = need_records(&f.git).unwrap();
    assert_eq!(log.unreadable, 1);
    assert_eq!(log.records.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["needed", "other"]);
}

#[test]
fn need_on_a_nested_file_adds_its_parent_folder_to_the_cone_and_keeps_the_file_in_the_record() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let path = f.repo.path.join("folder");
    let s = setup(&f.git, &path);
    make_request_folder(&s, "red", "one", &["kit/zone".into()]).unwrap();

    let record = need(&f.git, &path, "needed/file", "test-actor", &KillPidProbe).unwrap();
    assert_eq!(record.needed_paths, ["needed/file"]);
    assert_eq!(fs::read(path.join("needed/file")).unwrap(), b"needed\n");
    let local = Git::new(&path);
    assert_eq!(run(&local, &["sparse-checkout", "list"]), b"kit/zone\nneeded\n");
    let log = need_records(&f.git).unwrap();
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].path, "needed/file");

    let record = need(&f.git, &path, "kit/zone/file", "test-actor", &KillPidProbe).unwrap();
    assert_eq!(run(&local, &["sparse-checkout", "list"]), b"kit/zone\nneeded\n");
    assert_eq!(make_request_folder(&s, "red", "one", &["kit/zone".into()]).unwrap(), record);
    assert_eq!(run(&local, &["sparse-checkout", "list"]), b"kit/zone\nneeded\n");
    assert_eq!(fs::read(path.join("needed/file")).unwrap(), b"needed\n");
}
