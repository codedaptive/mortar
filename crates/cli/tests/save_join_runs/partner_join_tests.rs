use crate::{json, support::{fixture_partners::{partners, text, Partners}, raw, REQUEST, ZONE}};
use std::fs;
// A signal: only the tests that SIGKILL ccwuji at testkit's #!/bin/sh git shim use these.
#[cfg(unix)]
use {crate::support::CHILD_ENV, std::{os::unix::process::ExitStatusExt, process::{Command, Stdio}}, testkit::KillPoint};

#[test]
fn partner_join_unmoved_replays_only_request_and_repeats() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    json::check(f.app("join"), "join", 0, "joined");
    let tip = f.zone();
    assert_eq!(f.git.commit_info(&tip).unwrap().parents, vec![f.base.clone()]);
    assert_eq!(raw(&f.git, &["show", &format!("{tip}:web/w.txt")]), b"web base\n");
    assert_eq!(f.tip(REQUEST), tip);
    assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(tip.clone()));
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert!(status.flag("saved")); assert!(status.flag("joined"));
    assert_eq!(status.text("base"), f.base.as_str());
    assert!(body.contains("\"partners\":[]"));
    json::check(f.app("join"), "join", 0, "joined");
    assert_eq!(f.zone(), tip); assert_eq!(f.tip(REQUEST), tip);
}

// A signal: ccwuji is SIGKILLed at testkit's #!/bin/sh git shim and the test reads the signal.
#[cfg(unix)]
#[test]
fn partner_join_killed_before_folder_move_finishes_on_repeat() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    let old = f.tip(REQUEST);
    let common = f.git.common_dir().unwrap();
    let dir = common.join("partner-join-git-shim"); fs::create_dir(&dir).unwrap();
    // Killed at the first git call, of any verb, once join's join-zone-request Done line is in the op log (the cut
    // logs none): after both refs moved, before the folder record's rewrite and the folder move.
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&common),
        r#""kind":"join-zone-request".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut ccwuji = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    ccwuji.current_dir(&f.request).env_clear().envs(CHILD_ENV)
        .env("PATH", testkit::path_with_first(&dir)).env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "harness").stdin(Stdio::null()).args(["--json", "join"]);
    let out = testkit::run_with_kill_gate(&mut ccwuji, &common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    // The op log proves the kill point: join's op that moves both refs had finished before the folder move began.
    assert_eq!(oplog::read_op_log(&common).unwrap().records.iter()
        .filter(|r| r.kind == "join-zone-request" && r.phase == oplog::OpPhase::Done).count(), 1);
    let tip = f.zone();
    assert_ne!(tip, old); assert_eq!(f.tip(REQUEST), tip);
    assert_eq!(f.git.index_tree(&f.request).unwrap(), f.git.commit_info(&old).unwrap().tree);
    let report = json::check(f.app("join"), "join", 0, "joined");
    assert!(!report.is_null("finished_move_from"));
    assert_eq!(report.text("finished_move_from"), old.as_str());
    assert_eq!(report.text("finished_move_to"), tip.as_str());
    assert_eq!(f.tip(REQUEST), tip); assert_eq!(f.zone(), tip);
    assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(tip.clone()));
    assert_eq!(f.git.index_tree(&f.request).unwrap(), f.git.commit_info(&tip).unwrap().tree);
    assert!(raw(&f.local(), &["status", "--porcelain"]).is_empty());
    assert_eq!(raw(&f.git, &["show", &format!("{tip}:web/w.txt")]), b"web base\n");
    let status = json::read(f.app("status"), "status", 0);
    assert!(status.flag("saved")); assert!(status.flag("joined"));
}

// A signal: ccwuji is SIGKILLed at testkit's #!/bin/sh git shim and the test reads the signal.
#[cfg(unix)]
#[test]
fn partner_join_killed_before_record_rewrite_finishes_on_repeat() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    let old = f.tip(REQUEST);
    let common = f.git.common_dir().unwrap();
    let dir = common.join("partner-rewrite-git-shim"); fs::create_dir(&dir).unwrap();
    // The first git call after join's op that moves both refs is done is the record rewrite's first read.
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&common),
        r#""kind":"join-zone-request".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut ccwuji = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    ccwuji.current_dir(&f.request).env_clear().envs(CHILD_ENV)
        .env("PATH", testkit::path_with_first(&dir)).env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "harness").stdin(Stdio::null()).args(["--json", "join"]);
    let out = testkit::run_with_kill_gate(&mut ccwuji, &common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    assert_ne!(f.zone(), old); assert_eq!(f.tip(REQUEST), f.zone());
    let record = folders::make::read_recorded_base(&f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.partners.len(), 1);
    json::check(f.app("join"), "join", 0, "joined");
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), f.base.as_str());
    assert!(body.contains("\"partners\":[]"), "{body}");
    assert!(!status.flag("partner_moved"));
}

// A signal: ccwuji is SIGKILLed at testkit's #!/bin/sh git shim and the test reads the signal.
#[cfg(unix)]
#[test]
fn partner_base_recovers_killed_rebase() {
    let f = Partners::new(); let cut_merge = f.set();
    let web = f.advance("refs/heads/zone/web", &[("web/w.txt", b"web moved\n")]);
    f.commit_request("src/core/c.txt", b"request work\n");
    let common = f.git.common_dir().unwrap();
    let dir = common.join("partner-rebase-shim"); fs::create_dir(&dir).unwrap();
    // The first git call after the rebase's op is done is the record rewrite's first read.
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog::oplog_path(&common),
        r#""kind":"join-rebase".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut ccwuji = Command::new(env!("CARGO_BIN_EXE_ccwuji"));
    ccwuji.current_dir(&f.request).env_clear().envs(CHILD_ENV)
        .env("PATH", testkit::path_with_first(&dir)).env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "harness").stdin(Stdio::null()).args(["--json", "join"]);
    let out = testkit::run_with_kill_gate(&mut ccwuji, &common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    let tip = f.tip(REQUEST); let parents = f.git.commit_info(&tip).unwrap().parents;
    assert_eq!(parents.len(), 1); let merge = &parents[0];
    assert_eq!(f.git.commit_info(merge).unwrap().parents, vec![f.base.clone(), web.clone()]);
    // The kill came before the record rewrite: the record still holds the cut's merge and its web partner.
    let record = folders::make::read_recorded_base(&f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!((record.base, record.partners.len()), (cut_merge, 1));
    // ccwuji save runs the pending-move finisher and joins nothing, so the record it leaves is the finisher's alone.
    json::read(f.command(&f.request, &["--json", "save", "Finish the killed join."]), "save", 0);
    let out = f.app("status"); let body = text(&out); let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), merge.as_str()); assert!(body.contains(&partners(&web)), "{body}");
    // Zone and partner are where the new merge has them, so the join is ZoneJoined: base the zone's tip before it.
    json::check(f.app("join"), "join", 0, "joined");
    let record = folders::make::read_recorded_base(&f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!((record.base, record.partners.len()), (f.base.clone(), 0));
}

#[test]
fn partner_join_remerge_drops_partners_already_in_zone() {
    let f = Partners::new(); f.set();
    raw(&f.git, &["update-ref", ZONE, f.web.as_str()]);
    let zone = f.advance(ZONE, &[]);
    f.commit_request("src/core/c.txt", b"request work\n");
    let out = f.app("join"); let body = text(&out);
    let report = json::check(out, "join", 0, "rebased");
    assert_eq!(report.text("next"), "ccwuji join");
    assert!(!body.contains("\"partners\":"), "{body}");
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), zone.as_str());
    assert!(body.contains("\"partners\":[]"), "{body}");
}

#[test]
fn partner_join_moved_remerges_and_rewrites_record() {
    let f = Partners::new(); f.set();
    let web = f.advance("refs/heads/zone/web", &[("web/w.txt", b"web moved\n")]);
    f.commit_request("src/core/c.txt", b"request work\n");
    let report = json::check(f.app("join"), "join", 0, "rebased");
    assert_eq!(report.text("next"), "run the unit tests, then ccwuji join");
    assert_eq!(f.zone(), f.base);
    let tip = f.tip(REQUEST);
    assert_eq!(f.local().rev_parse("HEAD").unwrap(), Some(tip.clone()));
    let parents = f.git.commit_info(&tip).unwrap().parents;
    assert_eq!(parents.len(), 1);
    let merge = &parents[0];
    assert_eq!(f.git.commit_info(merge).unwrap().parents, vec![f.base.clone(), web.clone()]);
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), merge.as_str());
    assert!(body.contains(&partners(&web)), "{body}");
}

#[test]
fn partner_join_undo_restores_cut_boundary_and_rejoin() {
    let f = Partners::new(); let cut_merge = f.set();
    let web = f.advance("refs/heads/zone/web", &[("web/w.txt", b"web moved\n")]);
    f.commit_request("src/core/c.txt", b"request work\n");
    json::check(f.app("join"), "join", 0, "rebased");
    let merge = f.git.commit_info(&f.tip(REQUEST)).unwrap().parents[0].clone();
    assert_eq!(f.git.commit_info(&merge).unwrap().parents, vec![f.base.clone(), web.clone()]);
    let out = f.app("status"); let body = text(&out); let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), merge.as_str()); assert!(body.contains(&partners(&web)), "{body}");

    json::check(f.app("undo"), "undo", 0, "undone");
    let out = f.app("status"); let body = text(&out); let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), cut_merge.as_str()); assert!(body.contains(&partners(&f.web)), "{body}");

    let report = json::check(f.app("join"), "join", 0, "rebased");
    let remerge = f.git.commit_info(&f.tip(REQUEST)).unwrap().parents[0].clone();
    assert_eq!(f.git.commit_info(&remerge).unwrap().parents, vec![f.base.clone(), web.clone()]);
    assert_eq!(report.text("base"), remerge.as_str());
    let out = f.app("status"); let body = text(&out); let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), report.text("base")); assert!(body.contains(&partners(&web)), "{body}");
}

#[test]
fn partner_join_conflicting_remerge_refuses_without_movement() {
    let f = Partners::new(); f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    f.advance("refs/heads/zone/web", &[("Cargo.toml", b"web\n")]);
    let zone = f.advance(ZONE, &[("Cargo.toml", b"core\n")]);
    let request = f.tip(REQUEST);
    let report = json::check(f.app("join"), "join", 3, "refused");
    assert_eq!(report.text("partner"), "web");
    assert!(report.strings("files").contains(&"Cargo.toml".to_string()));
    assert_eq!(f.zone(), zone); assert_eq!(f.tip(REQUEST), request);
    assert!(!f.git.git_dir(&f.request).unwrap().join("wuji-join.json").exists());
}

#[test]
fn partner_resolve_leaves_set_after_replay_conflict() {
    let f = Partners::new();
    f.advance("refs/heads/zone/web", &[("Cargo.toml", b"web\n")]);
    f.set();
    f.commit_request("Cargo.toml", b"request\n");
    json::check(f.app("join"), "join", 1, "conflicted");
    assert_eq!(f.app("resolve").status.code(), Some(1));
    fs::write(f.request.join("Cargo.toml"), b"request\n").unwrap();
    let report = json::check(f.app("resolve"), "resolve", 0, "rebased");
    assert_eq!(report.strings("left_partners"), &["web"]);
    assert_eq!(report.text("next"), "ccwuji join");
    let out = f.app("status"); let body = text(&out);
    let status = json::read(out, "status", 0);
    assert_eq!(status.text("base"), f.base.as_str());
    assert!(body.contains("\"partners\":[]"));
}
