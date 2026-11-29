use snapshot::SnapshotTarget;

/// The target every fixture saves under; a child process rebuilds the same value with it.
pub fn fixture_target() -> SnapshotTarget {
    SnapshotTarget { zone: "snapshot-zone".into(), request: "request-17".into(), attempt: None, actor: "snapshot-caller".into() }
}
