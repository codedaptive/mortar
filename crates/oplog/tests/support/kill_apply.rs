use super::{kill_worker, Fixture};
use testkit::KillPoint;

/// kill_worker with crash::apply_worker, which runs apply on operation().
pub fn kill_apply(fixture: &Fixture, point: KillPoint) {
    kill_worker(fixture, point, "crash::apply_worker");
}
