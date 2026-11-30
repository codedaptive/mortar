//! Kills the actual CLI child at its first Git call AFTER the integration op's Done record, BEFORE its folder move.
//! No sleeps, elapsed-time oracle or fake land: all Git calls except the selected boundary run the real program.
//! Joins run_land/run_back_out/run_publish, finish_stopped_move, Land operations and Oplog stale-lock recovery.
use super::fixture::Landing;
use oplog::OpPhase;
use std::{fs, os::unix::process::ExitStatusExt};
use testkit::{path_with_first, run_with_kill_gate, write_git_path_first_call_kill_shim, KillPoint};

#[test]
fn a_killed_landing_is_finished_once_by_the_plain_repeat() { killed_verb_is_finished_once_by_the_plain_repeat("land"); }

#[test]
fn a_killed_back_out_is_finished_once_by_the_plain_repeat() { killed_verb_is_finished_once_by_the_plain_repeat("back-out"); }

#[test]
fn a_killed_origin_moved_publish_is_finished_once_by_the_plain_repeat() { killed_verb_is_finished_once_by_the_plain_repeat("publish"); }

fn killed_verb_is_finished_once_by_the_plain_repeat(verb: &str) {
    let s = Landing::new(true);
    let (old, tip, kind) = if verb == "land" { (s.f.base.clone(), s.squash.commit.clone(), "land") }
    else {
        s.land();
        let tip = if verb == "publish" { s.remote_move() } else { s.f.base.clone() };
        (s.squash.commit.clone(), tip, "land-back-out")
    };
    let before_index = s.index(); let before_bytes = s.bytes();
    let shim = s.f.common.join("land-flow-kill-shim"); fs::create_dir(&shim).unwrap();
    // Killed at the first git call, of any verb, once the run's `kind` Done line is in the op log: the log holds none
    // of that kind before the run (back-out's and publish's setup land logs only a `land` op).
    let gate = format!(r#""kind":"{kind}".*"phase":"done""#);
    write_git_path_first_call_kill_shim(&shim, &oplog::oplog_path(&s.f.common), &gate, KillPoint::Before).unwrap();
    let word = (verb == "land").then_some(s.squash.commit.as_str());
    let mut command = s.command(verb, word);
    command.env("PATH", path_with_first(&shim));
    let output = run_with_kill_gate(&mut command, &s.f.common).unwrap();
    assert_eq!(output.status.signal(), Some(9), "{verb}: {output:?}");
    assert_eq!(s.tip(), tip); assert_eq!(s.index(), before_index); assert_eq!(s.bytes(), before_bytes);
    let records = s.f.records();
    let moves: Vec<_> = records.iter().filter(|r| r.kind == kind && r.phase == OpPhase::Done).collect();
    assert_eq!(moves.len(), 1); assert_eq!(moves[0].moves.len(), 1);
    assert_eq!(moves[0].moves[0].old, Some(old.clone())); assert_eq!(moves[0].moves[0].new, tip);
    let outcome = match verb { "land" => "landed", "back-out" => "nothing-to-back-out", "publish" => "nothing-to-publish", _ => unreachable!() };
    let r = s.run(verb, word, 0, outcome); s.assert_finished(&r, &old, &tip);
    s.assert_clean_at(&tip, if verb == "land" { b"zone work\n" } else if verb == "back-out" { b"base\n" } else { b"remote work\n" });
    assert!(!s.f.common.join("mortar/locks/land.lock").exists());
    assert_eq!(s.f.records().iter().filter(|r| r.kind == kind && r.phase == OpPhase::Done).count(), 1);
    let before = s.observe(); s.run(verb, word, 0, outcome); assert_eq!(s.observe(), before);
}
