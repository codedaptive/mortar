//! Landing status after a publish is killed inside its push (unix only), and with no publish in progress, using
//! throwaway local and remote repositories.

use crate::fixture::{refs, Fixture, ID_A};
use land::{read_landing_status, LandingStatus};
use oplog::ChangeId;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
use {
    crate::fixture::ACTOR,
    gitio::Git,
    land::{publish, OpenPushIntent, PublishAnswer},
    oplog::{recover, OpPhase},
    std::os::unix::process::ExitStatusExt,
    std::path::PathBuf,
    testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_verb_kill_shim, KillPoint},
};

// Windows lacks a signal and a git shim script.
#[cfg(unix)]
#[test]
fn killed_inside_the_push_the_landing_status_names_the_open_intent() {
    let (fx, squash) = Fixture::landed();
    let shim = fx.repo.path.join("kill-shim");
    std::fs::create_dir(&shim).unwrap();
    write_git_path_verb_kill_shim(&shim, "push", 1, KillPoint::After).unwrap();
    let mut command = test_child("status::push_worker").unwrap();
    command.env("WUJI_TEST_REPO", &fx.repo.path).env("PATH", path_with_first(&shim));
    let output = run_with_kill_gate(&mut command, &fx.repo.path).unwrap();
    assert_eq!(
        output.status.signal(),
        Some(9),
        "worker was not SIGKILLed inside push: {:?}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(fx.remote_main(), Some(squash.commit.clone()));
    assert_eq!(fx.branch("main"), fx.base);
    assert_eq!(fx.push_log(), vec![(OpPhase::Intent, None, Some("origin".to_string()))]);

    recover(&fx.git, &fx.common).unwrap();
    let op_id = fx.push_records()[0].record.op_id.clone();
    let status = read_landing_status(&fx.git, &refs()).unwrap();
    assert_eq!(
        status,
        Some(LandingStatus {
            change_id: ChangeId::parse(ID_A).unwrap(),
            zone: "land".into(),
            squash: squash.commit.clone(),
            origin_at_start: fx.base.clone(),
            integration: squash.commit.clone(),
            open_push: Some(OpenPushIntent { op_id: op_id.clone() }),
        })
    );
    assert_eq!(
        status.unwrap().open_push.unwrap().to_string(),
        format!("push intent {op_id} is still open: a publish was interrupted; next: ccwuji publish")
    );
    assert_eq!(publish(&fx.git, &refs(), ACTOR).unwrap(), PublishAnswer::Published { origin: squash.commit.clone() });
    assert_eq!(read_landing_status(&fx.git, &refs()).unwrap(), None);
}

#[test]
fn with_no_publish_in_progress_the_landing_status_carries_no_intent() {
    let fx = Fixture::new();
    assert_eq!(read_landing_status(&fx.git, &refs()).unwrap(), None);

    let (fx, squash) = Fixture::landed();
    assert_eq!(
        read_landing_status(&fx.git, &refs()).unwrap(),
        Some(LandingStatus {
            change_id: ChangeId::parse(ID_A).unwrap(),
            zone: "land".into(),
            squash: squash.commit.clone(),
            origin_at_start: fx.base.clone(),
            integration: squash.commit.clone(),
            open_push: None,
        })
    );
}

// Windows lacks a signal and a git shim script.
#[cfg(unix)]
#[test]
#[ignore = "SIGKILL subprocess entry point; run by the push kill case through test_child"]
fn push_worker() {
    let git = Git::new(PathBuf::from(std::env::var("WUJI_TEST_REPO").unwrap()));
    let answer = publish(&git, &refs(), "worker@host");
    panic!("the crash shim returned without killing publish: {answer:?}");
}
