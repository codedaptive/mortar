use super::support::*;
use gitio::{Git, Oid};
use join::{JoinRunError, RequestBase};
use oplog::{HeldLockError, KillPidProbe, LockName, OplogError};
use std::{fs, path::PathBuf};
use testkit::{path_with_first, test_child, write_git_path_shim};

// A write_git_path_shim body: at the first `merge-base --is-ancestor`, after join has read the zone tip, moves the
// zone ref sideways once.
const RACING_SHIM: &[u8] = br#"if has_arg merge-base "$@" && has_arg --is-ancestor "$@" && [ ! -e "$RACE_MARKER" ]; then
  : > "$RACE_MARKER"
  "$real_git" -C "$RACE_REPO" update-ref refs/heads/zone/zit-zone "$RACE_TIP"
fi
exec "$real_git" "$@"
"#;

#[test]
fn racing_zone_move_is_protected_before_logging() {
    let s = Scenario::new(false);
    let common = s.f.repo.path.join(".git");
    let root = s.f.git.commit_info(&s.zone).unwrap().parents[0].clone();
    let sideways = s.f.commit(&[("sideways", b"race\n")], Some(&root), "sideways\n");
    let before = oplog::read_valued_log(&common).unwrap().records;

    let shim = common.join("racing-shim");
    fs::create_dir_all(&shim).unwrap();
    write_git_path_shim(&shim, RACING_SHIM).unwrap();
    let answer = common.join("racing-answer");
    let output = test_child("racing_zone_move::racing_join_worker").unwrap()
        .env("PATH", path_with_first(&shim))
        .env("RACE_REPO", &s.f.repo.path).env("RACE_MARKER", common.join("racing-git-fired"))
        .env("RACE_TIP", sideways.as_str()).env("RACE_BASE", s.base.base.as_str()).env("RACE_P1", s.p1.as_str())
        .env("RACE_ANSWER", &answer)
        .output().unwrap();
    let after = oplog::read_valued_log(&common).unwrap().records;
    assert!(output.status.success(), "racing join worker failed; log records: {after:?}\n{}\n{}",
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    // The worker writes its answer only after asserting it is Protected; a missing file means no worker ran.
    assert!(fs::read_to_string(&answer).unwrap().contains("Protected"));
    assert_eq!(after.len(), before.len());
    assert!(after.iter().all(|entry| entry.record.kind != "join-zone-request"));
    assert_eq!(s.f.git.read_ref(ZONE_REF).unwrap(), Some(sideways));
    assert_eq!(s.f.git.read_ref(REQUEST_REF).unwrap(), Some(s.request));
}

#[test]
#[ignore = "join_on_base run by racing_zone_move_is_protected_before_logging in a child whose PATH starts with its racing git shim"]
fn racing_join_worker() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let repo = PathBuf::from(var("RACE_REPO"));
    let common = repo.join(".git");
    let git = Git::new(&repo);
    let base = RequestBase { base: Oid::parse(&var("RACE_BASE")).unwrap(),
        partners: vec![partner("p1", &Oid::parse(&var("RACE_P1")).unwrap())] };
    let answer = oplog::with_lock(&git, &common, &LockName::Join(ZONE.into()), ACTOR, &KillPidProbe, || {
        oplog::recover(&git, &common).map_err(JoinRunError::Oplog)?;
        join::join_on_base(&git, &repo, ZONE, REQUEST_REF, &base, ACTOR)
    });
    assert!(matches!(&answer, Err(HeldLockError::Work(JoinRunError::Oplog(OplogError::Protected { .. })))),
        "expected Protected, got {answer:?}");
    fs::write(var("RACE_ANSWER"), format!("{answer:?}")).unwrap();
}
