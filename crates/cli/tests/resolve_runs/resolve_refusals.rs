use crate::{json::check, objects::assert_one_rebase, paused::Paused, support::*};
use oplog::{KillPidProbe, LockName, LockRecord};
use std::fs;

#[test]
fn resolve_live_join_lock_is_exit_three_with_exact_holder_and_no_snapshot_or_state_changes() {
    let r = Paused::new(false); let f = &r.f; f.write("sub/keep", b"must not be snapshotted\n");
    let holder = LockRecord { pid: std::process::id(), host: oplog::host_name().unwrap(), key: "resolve-live-holder".into(), since: 321 };
    let held = oplog::acquire_lock(&f.common, &LockName::Join("core".into()), &holder, &KillPidProbe).unwrap();
    let bytes = fs::read(f.lock_path()).unwrap(); let before = f.observe(); let state = r.state_bytes();
    let report = f.report(&["--json", "resolve"], "resolve", 4, "busy");
    assert_eq!(report.number("holder_pid"), u64::from(holder.pid)); assert_eq!(report.text("holder_host"), holder.host);
    assert_eq!(report.text("holder_key"), "resolve-live-holder"); assert_eq!(report.number("since"), 321);
    assert!(report.lines().contains("nothing ran")); assert_eq!(f.observe(), before); assert_eq!(r.state_bytes(), state);
    assert_eq!(fs::read(f.lock_path()).unwrap(), bytes);
    assert_eq!(fs::read(f.request.join("sub/keep")).unwrap(), b"must not be snapshotted\n");
    oplog::release_lock(&held).unwrap(); r.assert_unmoved();
}

#[test]
fn unborn_head_resolve_is_refused_without_moving_any_refs() {
    let f = Fixture::new();
    let request = f.git.read_ref(REQUEST).unwrap();
    let zone = f.git.read_ref(ZONE).unwrap();
    let snapshot = f.git.read_ref(SNAP).unwrap();
    raw(&f.local(), &["checkout", "--orphan", "unborn-test"]);
    f.write("src/file", b"unsaved unborn work\n");

    let report = f.report(&["--json", "resolve"], "resolve", 3, "refused");
    assert_eq!(report.text("owner"), "the folder's HEAD");
    assert_eq!(report.text("next"), "check out the request's branch in the folder, then repeat the same command");
    assert_eq!(report.strings("lines"), &[
        format!("HEAD of the folder {} has no commit", f.request.display()),
    ]);
    assert_eq!(f.git.read_ref("refs/heads/unborn-test").unwrap(), None);
    assert_eq!(f.git.read_ref(REQUEST).unwrap(), request);
    assert_eq!(f.git.read_ref(ZONE).unwrap(), zone);
    assert_eq!(f.git.read_ref(SNAP).unwrap(), snapshot);
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"unsaved unborn work\n");
    assert!(!f.lock_path().exists());
}

#[test]
fn resolve_argument_is_exit_four_with_full_usage_and_no_lock_or_work() {
    let r = Paused::new(false); let f = &r.f; let before = f.observe(); let state = r.state_bytes();
    let report = f.report(&["--json", "resolve", "unexpected"], "resolve", 2, "usage");
    assert!(report.lines().contains("resolve takes no arguments"));
    assert_eq!(report.text("next"), "ccwuji resolve [--key <operation key>] [--json]");
    assert_eq!(f.observe(), before); assert_eq!(r.state_bytes(), state); r.assert_unmoved();
}

#[test]
fn real_attempt_folders_refuse_join_and_resolve_before_held_lock_recovery_or_snapshot() {
    let f = Fixture::new(); f.save_topic(); let attempts = f.root.join("attempts");
    oplog::recover(&f.git, &f.common).unwrap();
    folders::make_attempts(&setup(&f.git, &attempts), "core", "task", &["src".into(), "sub".into()], 2).unwrap();
    let holder = LockRecord { pid: std::process::id(), host: oplog::host_name().unwrap(), key: "must-not-inspect-lock".into(), since: 456 };
    let held = oplog::acquire_lock(&f.common, &LockName::Join("core".into()), &holder, &KillPidProbe).unwrap();
    let lock = fs::read(f.lock_path()).unwrap();
    for k in [1, 2] {
        let path = attempts.join(format!("try-{k}")); write(&path, "src/file", b"unsaved attempt work\n");
        let local = gitio::Git::new(path.clone()); let dir = local.git_dir(&path).unwrap();
        let record = fs::read(dir.join("wuji-folder.json")).unwrap();
        // An attempted resolve must reject the real Attempt(k) record without ever reading this poison state.
        let state = dir.join("wuji-join.json"); fs::write(&state, b"not a paused join\n").unwrap();
        let index = raw(&local, &["ls-files", "--stage", "-z"]); let before = f.observe();
        assert_eq!(folders::make::read_folder_record(&dir).unwrap().unwrap().kind, folders::FolderKind::Attempt(k));
        for verb in ["join", "resolve"] {
            let report = check(f.command(&path.join("src"), &["--json", verb]).output().unwrap(), verb, 3, "refused");
            assert_eq!(report.text("owner"), "this request");
            assert!(report.lines().contains(&format!("this is attempt folder {k} of request task: ccwuji {verb} runs in the request's own folder")));
            assert!(report.lines().contains("nothing ran"));
            assert_eq!(report.text("next"), "keep or drop the attempts, then ccwuji join in the request's folder");
            assert_eq!(f.observe(), before); assert_eq!(raw(&local, &["ls-files", "--stage", "-z"]), index);
            assert_eq!(fs::read(path.join("src/file")).unwrap(), b"unsaved attempt work\n");
            assert_eq!(fs::read(&state).unwrap(), b"not a paused join\n"); assert_eq!(fs::read(dir.join("wuji-folder.json")).unwrap(), record);
            assert_eq!(fs::read(f.lock_path()).unwrap(), lock);
            assert!(f.git.read_ref(&format!("{}core/task/{k}", folders::plan::TRYSNAP_REF_PREFIX)).unwrap().is_none());
        }
    }
    oplog::release_lock(&held).unwrap(); assert!(!f.lock_path().exists());
}

#[test]
fn resolve_move_refusal_names_zone_changed_path_and_snapshot_that_keeps_local_work() {
    let r = Paused::new(true); r.first(); let f = &r.f;
    f.write("src/file", b"chosen resolution\n"); f.write("sub/keep", b"local obstruction must survive\n");
    let state_before = fs::read_to_string(&r.state).unwrap();
    let state_before = state_before.strip_suffix('\n').expect("state file's trailing newline").to_string();
    let report = f.report(&["--json", "resolve"], "resolve", 3, "refused"); let new = f.head();
    assert_ne!(new, r.old); assert_eq!(report.text("owner"), "this request's folder");
    let snap = f.git.read_ref(SNAP).unwrap().unwrap();
    // The snapshot before resolve wrote the local edits, so the refused move names that move first; then the rebase
    // done, the paths in the way and the snapshot that keeps them.
    assert_eq!(report.strings("lines"), &[
        "the snapshot ref moved as the work was saved first".to_string(),
        format!("rebased: {REQUEST} moved from {} to {new}", r.old),
        "the folder could not move; edits on paths the zone changed stand in the way:".to_string(),
        "  sub/keep".to_string(),
        format!("they are kept in {SNAP} at {snap}"),
    ]);
    assert_eq!(report.text("next"), "put those files back to the folder's version, then ccwuji join");
    assert_eq!(f.blob(&snap, "sub/keep"), b"local obstruction must survive\n");
    assert_eq!(f.blob(&snap, "src/file"), b"chosen resolution\n");
    assert_eq!(fs::read(f.request.join("sub/keep")).unwrap(), b"local obstruction must survive\n");
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"chosen resolution\n");
    assert_eq!(f.blob(&new, "sub/keep"), b"zone changed this path\n");
    assert_eq!(f.blob(&new, "src/file"), b"chosen resolution\n");
    assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(r.zone.clone())); assert_one_rebase(f, &r.old, &new);
    assert!(!r.state.exists()); assert!(!f.lock_path().exists());
    // Binary status and Oplog's valued log: the durable tree is old tip + resolved paths, not the new tip.
    let expected_tree = crate::objects::tree(f, &r.old, &[("src/file", b"chosen resolution\n")], &[], &[]);
    assert_ne!(expected_tree, f.git.commit_info(&new).unwrap().tree);
    let before_read = f.observe();
    let pending = f.status();
    assert_eq!(pending.text("stalled_from"), r.old.as_str()); assert_eq!(pending.text("stalled_to"), new.as_str());
    assert_eq!(f.last_move().values[0], ("folder_tree".into(), expected_tree.to_string()));
    assert_eq!(f.observe(), before_read, "reading the valued log must not write or move anything");
    let valued = oplog::read_valued_log(&f.common).unwrap();
    let folder_value = ("folder_tree".to_string(), expected_tree.as_str().to_string());
    // Pin all four values in order on the intent and done records: the bases are the cut tip the paused join
    // started from and the zone tip it was replayed onto, each a plain request's base.
    let base = |oid: &gitio::Oid| format!("{{\"base\":\"{oid}\",\"partners\":[]}}");
    let expected = vec![folder_value, ("join_state".to_string(), state_before),
        ("base_before".to_string(), base(&f.base)), ("base_after".to_string(), base(&r.zone))];
    for record in valued.records.iter().filter(|v| v.record.kind == "join-rebase") { assert_eq!(record.values, expected); }

    // Follow the refusal's actual next step, leaving the chosen resolution intact.
    f.write("sub/keep", b"keep\n");
    let start = f.records().len();
    let done = f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(done.text("finished_move_from"), r.old.as_str());
    assert_eq!(done.text("finished_move_to"), new.as_str());
    assert!(!done.flag("saved_written"), "catch-up precedes save; old folder bytes are not new request work");
    // After catch-up, join fast-forwards the zone to the already-rebased request (run_join).
    assert_eq!(f.head(), new); assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(new.clone()));
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"chosen resolution\n");
    assert_eq!(fs::read(f.request.join("sub/keep")).unwrap(), b"zone changed this path\n");
    assert_eq!(fs::read(f.request.join("src/upstream")).unwrap(), b"advanced zone work\n");
    assert_eq!(raw(&f.local(), &["write-tree"]), format!("{}\n", f.git.commit_info(&new).unwrap().tree).as_bytes());
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());
    let records = f.records();
    let first_snapshot = records[start..].iter().find(|r| r.kind == "snapshot" && r.phase == oplog::OpPhase::Done).unwrap();
    assert_eq!(f.blob(&first_snapshot.moves[0].new, "sub/keep"), b"keep\n");
    assert_eq!(f.blob(&first_snapshot.moves[0].new, "src/file"), b"chosen resolution\n");
    assert_eq!(f.blob(&snap, "sub/keep"), b"local obstruction must survive\n");
    assert_one_rebase(f, &r.old, &new); assert!(!r.state.exists()); assert!(!f.lock_path().exists());
    let before_repeat = f.observe();
    let repeat = f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(repeat.text("finished_move_to"), new.as_str()); assert!(!repeat.flag("saved_written"));
    assert_eq!(f.observe(), before_repeat); assert!(!f.lock_path().exists());
}
