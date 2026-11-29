use super::Fixture;
use std::os::unix::process::ExitStatusExt;
use testkit::{path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint};

/// A real SIGKILL at a transaction boundary, held by blocking IPC rather than timing.
/// The child's PATH starts with a folder holding a `git` kill shim that delegates to real git and kills the worker
/// at its first `update-ref` call, before or after that call as `point` says: apply's transaction, since check_ref_names only runs
/// check-ref-format and nothing else runs update-ref before it. The shim keeps its pipes open until the outer test
/// has reaped the worker, so the worker's git run cannot return. `worker` names the #[ignore]d test the child runs
/// (module::name).
pub fn kill_worker(fixture: &Fixture, point: KillPoint, worker: &str) {
    let folder = fixture.repo.path.join("kill-shim");
    std::fs::create_dir(&folder).unwrap();
    write_git_path_kill_shim(&folder, 1, point).unwrap();
    let mut command = test_child(worker).unwrap();
    command.env("PATH", path_with_first(&folder))
        .env("MORTAR_TEST_REPO", &fixture.repo.path)
        .env("MORTAR_TEST_OLD", fixture.objects[0].as_str())
        .env("MORTAR_TEST_NEW", fixture.objects[1].as_str())
        .env("MORTAR_TEST_FOREIGN", fixture.objects[2].as_str());
    let output = run_with_kill_gate(&mut command, &fixture.repo.path).unwrap();
    assert_eq!(output.status.signal(), Some(9),
        "worker was not SIGKILLed at {point:?}: {:?}\nstdout: {}\nstderr: {}",
        output.status, String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let log = oplog::read_op_log(&fixture.common).unwrap();
    assert_eq!(log.records.len(), 1,
        "crash boundary {point:?} must leave exactly one durable intent: {log:?}; child stdout: {}; stderr: {}",
        String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert_eq!(log.records[0].phase, oplog::OpPhase::Intent);
}
