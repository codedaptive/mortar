use crate::{json::check, support::*};
use std::fs;

#[test]
fn save_hook_refusals_with_and_without_formatter() {
    let mut failed = Vec::new();
    for (formatter, hook) in [
        (false, "pre-commit"), (false, "commit-msg"),
        // An exec bit: these rows' formatter is a #!/bin/sh script made by support's script.
        #[cfg(unix)]
        (true, "pre-commit"),
        // An exec bit: these rows' formatter is a #!/bin/sh script made by support's script.
        #[cfg(unix)]
        (true, "commit-msg"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            // An exec bit: the formatter is a #!/bin/sh script made by support's script.
            #[cfg(unix)]
            if formatter {
                let program = f.common.join("formatter.sh");
                script(&program, b"#!/bin/sh\nexit 0\n");
                let mut config = f.init_args.clone();
                config.formatter = Some(FormatterConfig { command: vec![program.to_str().unwrap().into()], timeout_seconds: 60 });
                f.configure(&config);
            }
            f.write("src/file", b"save hook work\n");
            let before = f.head();
            assert!(raw(&f.local(), &["diff", "--cached", "--name-only"]).is_empty(), "{hook}: initial index");
            write_hook(&f.common, hook, b"#!/bin/sh\necho hook-out-token\necho hook-err-token >&2\nexit 7\n");
            let plain = f.app(&["save", "Save hook work"]);
            assert_eq!(plain.status.code(), Some(3), "formatter={formatter} hook={hook} plain: {plain:?}");
            let text = format!("{}{}", String::from_utf8_lossy(&plain.stdout), String::from_utf8_lossy(&plain.stderr));
            assert!(text.contains("hook-out-token") && text.contains("hook-err-token"), "{hook}: {text}");
            assert_eq!(f.head(), before); assert!(!f.lock_path().exists());
            assert!(raw(&f.local(), &["diff", "--cached", "--name-only"]).is_empty(), "{hook}: refused index");
            let report = f.report(&["--json", "save", "Save hook work"], "save", 3, "refused");
            assert_eq!(report.text("hook"), hook); assert_eq!(report.number("code"), 7);
            let output = std::panic::catch_unwind(|| report.text("output")).expect("missing or non-text output field");
            assert!(output.contains("hook-out-token") && output.contains("hook-err-token"), "{hook}: {output}");
            assert!(report.text("next").contains(&format!("fix what the {hook} hook reports, then ccwuji save again")));
            assert_eq!(f.head(), before); assert!(!f.lock_path().exists());
            assert!(raw(&f.local(), &["diff", "--cached", "--name-only"]).is_empty(), "{hook}: refused index");
        });
        if result.is_err() { failed.push((formatter, hook)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn save_hook_commit_message_edit_is_kept() {
    let f = Fixture::new(); f.write("src/file", b"edited message work\n");
    write_hook(&f.common, "commit-msg", b"#!/bin/sh\nsed '1s/.*/Hook subject/' \"$1\" > \"$1.tmp\"\ncat \"$1.tmp\" > \"$1\"\n");
    f.report(&["--json", "save", "Original subject"], "save", 0, "saved");
    let message = f.git.commit_info(&f.head()).unwrap().message;
    assert_eq!(message.lines().next(), Some("Hook subject"));
    assert!(!f.lock_path().exists());
}

#[test]
fn snapshot_ignores_refusing_hooks() {
    let f = Fixture::new(); f.write("src/file", b"snapshot ignores hooks\n");
    for hook in ["pre-commit", "commit-msg"] {
        write_hook(&f.common, hook, b"#!/bin/sh\necho hook-out-token\necho hook-err-token >&2\nexit 7\n");
    }
    let before = f.head();
    f.report(&["--json", "--actor", "core/task", "snapshot"], "snapshot", 0, "snapshotted");
    assert_eq!(f.head(), before);
    assert_eq!(f.blob(&f.git.read_ref(SNAP).unwrap().unwrap(), "src/file"), b"snapshot ignores hooks\n");
    assert!(!f.lock_path().exists());
}

#[test]
fn save_child_json_has_real_commit_id_trailers_and_inert_repeat() {
    let f = Fixture::new(); f.write("src/file", b"saved binary output\n");
    // Running within the folder still addresses the request's top and shared config/lock.
    let report = check(f.command(&f.request.join("src"), &["--json", "save", "Save from binary"]).output().unwrap(), "save", 0, "saved");
    let head = f.head(); let info = f.git.commit_info(&head).unwrap();
    assert_eq!(report.text("commit"), head.as_str()); assert!(report.flag("written"));
    assert_eq!(report.text("next"), "ccwuji join"); assert!(report.strings("refused").is_empty()); assert!(report.is_null("cap"));
    assert_eq!(info.parents, vec![f.base.clone()]); assert!(info.message.starts_with("Save from binary\n\n"));
    let trailers = oplog::read_wuji_trailers(&f.git, &info.message).unwrap();
    let id = trailers.change_id.unwrap(); assert_eq!(report.text("change_id"), id.as_str());
    assert_eq!(id.as_str().len(), 32); assert!(id.as_str().bytes().all(|b| (b'k'..=b'z').contains(&b)));
    assert_eq!(trailers.zone.as_deref(), Some("core")); assert_eq!(trailers.request.as_deref(), Some("task"));
    assert_eq!(f.blob(&head, "src/file"), b"saved binary output\n");
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty()); assert!(!f.lock_path().exists());
    let before = f.observe();
    let repeat = f.report(&["--json", "save", "No new work"], "save", 0, "unchanged");
    assert!(!repeat.flag("written")); assert!(repeat.is_null("change_id")); assert_eq!(repeat.text("commit"), head.as_str());
    assert_eq!(f.observe(), before);
}

#[test]
fn attempt_save_uses_trysnap_and_keeps_request_branch_snapshot_and_change_id() {
    let f = Fixture::new(); let request = f.save_topic();
    let snap = f.git.read_ref(SNAP).unwrap();
    let attempts = f.root.join("attempts");
    oplog::recover(&f.git, &f.common).unwrap();
    folders::make_attempts(&setup(&f.git, &attempts), "core", "task", &["src".into(), "sub".into()], 1).unwrap();
    let path = attempts.join("try-1"); write(&path, "src/file", b"attempt saved output\n");
    let report = check(f.command(&path, &["--json", "save", "Save attempt"]).output().unwrap(), "save", 0, "saved");
    let attempt = f.git.read_ref("refs/heads/try/core/task/1").unwrap().unwrap();
    let try_snap = f.git.read_ref(&format!("{}core/task/1", folders::plan::TRYSNAP_REF_PREFIX)).unwrap().unwrap();
    assert_eq!(report.text("commit"), attempt.as_str()); assert_eq!(f.head(), request);
    assert_eq!(f.git.read_ref(SNAP).unwrap(), snap);
    assert_eq!(f.blob(&attempt, "src/file"), b"attempt saved output\n");
    assert_eq!(f.blob(&try_snap, "src/file"), b"attempt saved output\n");
    let original = oplog::read_wuji_trailers(&f.git, &f.git.commit_info(&request).unwrap().message).unwrap().change_id.unwrap();
    assert_eq!(report.text("change_id"), original.as_str()); assert!(!f.lock_path().exists());
}

#[test]
fn blank_or_two_line_save_sentence_refuses_without_lock_snapshot_commit_or_log_changes() {
    for sentence in ["   ", "one\ntwo"] {
        let f = Fixture::new(); f.write("src/file", b"must remain unsaved\n");
        let before = f.observe();
        let report = f.report(&["--json", "save", sentence], "save", 3, "refused");
        assert!(report.lines().contains("nothing ran")); assert!(report.text("next").contains("ccwuji save"));
        assert_eq!(f.observe(), before); assert_eq!(f.git.read_ref(SNAP).unwrap(), None); assert!(!f.lock_path().exists());
    }
}

#[test]
fn zone_save_refuses_and_missing_config_is_usage_before_any_work() {
    let f = Fixture::new(); let before = f.observe();
    let zone = check(f.command(&f.zone, &["--json", "save", "Do not save zone"]).output().unwrap(), "save", 3, "refused");
    assert!(zone.lines().contains("zone folder")); assert_eq!(f.observe(), before);
    fs::remove_file(f.common.join("wuji/config.json")).unwrap();
    let missing = f.report(&["--json", "save", "Needs config"], "save", 2, "no-config");
    assert_eq!(missing.text("next"), "ccwuji init");
    let plain = f.app(&["save", "Needs config"]);
    assert_eq!(plain.status.code(), Some(2), "{plain:?}");
    assert!(String::from_utf8(plain.stdout).unwrap().contains("ccwuji init"));
    assert_eq!(f.observe(), before); assert!(!f.lock_path().exists());
}

#[test]
fn save_with_bad_config_is_usage_and_changes_nothing() {
    let f = Fixture::new(); f.write("src/file", b"unsaved work\n");
    let path = f.common.join("wuji").join("config.json"); fs::write(&path, "{").unwrap();
    let before = f.observe();
    let report = f.report(&["--json", "save", "Needs config"], "save", 2, "bad-config");
    assert!(report.lines().contains(path.to_str().unwrap()));
    assert!(report.lines().contains("nothing changed"));
    assert_eq!(report.text("next"), format!("fix or remove {}, then repeat the same command", path.display()));
    let plain = f.app(&["save", "Needs config"]);
    assert_eq!(plain.status.code(), Some(2), "{plain:?}");
    let stdout = String::from_utf8(plain.stdout).unwrap();
    assert!(stdout.contains(path.to_str().unwrap())); assert!(stdout.contains("nothing changed"));
    assert!(stdout.contains(&format!("fix or remove {}, then repeat the same command", path.display())));
    assert_eq!(f.observe(), before); assert!(!f.lock_path().exists());
}

#[test]
fn save_lists_new_over_cap_file_with_literal_size_and_saves_tracked_changes() {
    let f = Fixture::new(); let mut config = f.init_args.clone(); config.cap_bytes = 3; f.configure(&config);
    f.write("src/large", b"1234567"); f.write("src/file", b"tracked change stays despite cap\n");
    let report = f.report(&["--json", "save", "Save capped work"], "save", 0, "saved");
    assert_eq!(report.strings("refused"), &["src/large"]); assert_eq!(report.number("cap"), 3);
    assert!(report.lines().contains("7 bytes, over the size cap of 3 bytes"));
    let head = f.head(); assert_eq!(f.blob(&head, "src/file"), b"tracked change stays despite cap\n");
    assert_eq!(f.git.tree_entry(&f.git.commit_info(&head).unwrap().tree, "src/large".as_ref()).unwrap(), None);
    assert_eq!(fs::read(f.request.join("src/large")).unwrap(), b"1234567");
}

#[test]
fn save_and_join_exclude_top_level_and_nested_configured_build_dirs_without_deleting_them() {
    for verb in ["save", "join"] {
        let f = Fixture::new();
        f.write("src/file", b"included change\n"); f.write("sub/positive", b"included neighbor\n");
        f.write("d/top-build", b"root build output\n"); f.write("sub/d/nested-build", b"nested build output\n");
        let args = if verb == "save" { vec!["--json", "save", "Save without build output"] } else { vec!["--json", "join"] };
        let outcome = if verb == "save" { "saved" } else { "joined" };
        let report = f.report(&args, verb, 0, outcome); assert!(report.strings("refused").is_empty());
        for id in [f.head(), f.git.read_ref(SNAP).unwrap().unwrap()] {
            assert_eq!(f.blob(&id, "src/file"), b"included change\n"); assert_eq!(f.blob(&id, "sub/positive"), b"included neighbor\n");
            let names = raw(&f.git, &["ls-tree", "-r", "--name-only", id.as_str()]);
            assert_eq!(names, b"root.txt\nsrc/file\nsub/keep\nsub/positive\n", "{verb}: only literal tracked and included paths");
        }
        assert_eq!(fs::read(f.request.join("d/top-build")).unwrap(), b"root build output\n");
        assert_eq!(fs::read(f.request.join("sub/d/nested-build")).unwrap(), b"nested build output\n");
    }
}

// An exec bit: the formatter is a #!/bin/sh script made by support's script.
#[cfg(unix)]
#[test]
fn save_uses_request_branch_tip_moved_by_formatter_as_parent() {
    let f = Fixture::new();
    let old = f.head();
    let program = f.common.join("move-branch.sh");
    let moved = f.common.join("formatter-commit");
    script(&program, b"#!/bin/sh\nset -eu\nhead=$(git rev-parse HEAD)\ntree=$(git rev-parse HEAD^{tree})\nbranch=$(git symbolic-ref HEAD)\nnext=$(printf 'formatter move\\n' | git commit-tree \"$tree\" -p \"$head\")\ngit update-ref \"$branch\" \"$next\" \"$head\"\nprintf '%s\\n' \"$next\" >\"$1\"\n");
    let mut config = f.init_args.clone();
    config.formatter = Some(FormatterConfig { command: vec![program.to_str().unwrap().into(), moved.to_str().unwrap().into()], timeout_seconds: 60 });
    f.configure(&config);
    f.write("src/file", b"work saved after formatter move\n");

    let report = f.report(&["--json", "save", "Save after formatter move"], "save", 0, "saved");
    let head = f.head();
    let formatter_commit = oid(&fs::read(&moved).unwrap());
    assert!(report.flag("written"));
    assert_eq!(report.text("commit"), head.as_str());
    assert_eq!(f.git.commit_info(&head).unwrap().parents, vec![formatter_commit.clone()]);
    assert_eq!(f.git.commit_info(&formatter_commit).unwrap().parents, vec![old]);
    assert_eq!(f.blob(&head, "src/file"), b"work saved after formatter move\n");
    assert!(!f.lock_path().exists());
}

// An exec bit: the formatter is a #!/bin/sh script made by support's script.
#[cfg(unix)]
#[test]
fn detached_head_save_with_formatter_preserves_edit_in_snapshot_without_moving_request_branch() {
    let f = Fixture::new();
    let request = f.head();
    assert_eq!(f.git.read_ref(SNAP).unwrap(), None);
    let program = f.common.join("formatter.sh");
    script(&program, b"#!/bin/sh\nexit 0\n");
    let mut config = f.init_args.clone();
    config.formatter = Some(FormatterConfig { command: vec![program.to_str().unwrap().into()], timeout_seconds: 60 });
    f.configure(&config);
    f.write("src/file", b"unsaved detached work\n");
    raw(&f.local(), &["checkout", "--detach"]);

    let report = f.report(&["--json", "save", "Save detached work"], "save", 3, "refused");
    assert_eq!(report.strings("lines"), &[
        "the snapshot ref moved as the work was saved first",
        &format!("HEAD of the folder {} names no branch", f.request.display()),
        "no save commit was written",
    ]);
    assert_eq!(f.git.read_ref(REQUEST).unwrap(), Some(request));
    let snapshot = f.git.read_ref(SNAP).unwrap().unwrap();
    assert_eq!(f.blob(&snapshot, "src/file"), b"unsaved detached work\n");
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"unsaved detached work\n");
    assert!(!f.lock_path().exists());
}
