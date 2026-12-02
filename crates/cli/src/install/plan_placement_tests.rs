//! Tests of plan_placement: the skip, each thing that can stand at `~/.local/bin/ccwuji`, and the refusal (spec 07
//! item 1).

use std::path::PathBuf;

use super::{plan_placement, BinaryAt, InstallFacts, InstallItem, InstallPaths, InstallStep};
use crate::report::ExitCode;

fn paths() -> InstallPaths {
    InstallPaths {
        bin_dir: PathBuf::from("/h/.local/bin"),
        ccwuji: PathBuf::from("/h/.local/bin/ccwuji"),
        state_dir: PathBuf::from("/h/.local/state/ccwuji"),
        record: PathBuf::from("/h/.local/state/ccwuji/install.json"),
    }
}

fn facts(binary_at: BinaryAt) -> InstallFacts {
    InstallFacts {
        this: Some(PathBuf::from("/src/ccwuji")),
        this_hash: Some("0123456789abcdef".to_string()),
        binary_at,
        first_ccwuji: None,
        bin_at: Some(0),
        exe_dir: Some(PathBuf::from("/src")),
        detected: Vec::new(),
        skills: Vec::new(),
        record: Vec::new(),
    }
}

fn item(action: &str, note: &str) -> InstallItem {
    let path = PathBuf::from("/h/.local/bin/ccwuji");
    InstallItem { action: action.to_string(), path, to: None, note: note.to_string() }
}

fn place() -> Option<InstallStep> {
    Some(InstallStep::PlaceBinary { from: PathBuf::from("/src/ccwuji"), to: PathBuf::from("/h/.local/bin/ccwuji") })
}

#[test]
fn a_skip_reason_skips_whatever_stands_there() {
    for at in [BinaryAt::Absent, BinaryAt::Same, BinaryAt::Wuji, BinaryAt::Foreign] {
        let planned = plan_placement(&facts(at), &paths(), Some("--no-place")).unwrap();
        assert_eq!(planned, (None, item("skipped", "--no-place")));
    }
}

#[test]
fn nothing_there_is_placed() {
    assert_eq!(plan_placement(&facts(BinaryAt::Absent), &paths(), None).unwrap(), (place(), item("placed", "")));
}

#[test]
fn another_mortar_build_is_replaced() {
    assert_eq!(plan_placement(&facts(BinaryAt::Wuji), &paths(), None).unwrap(), (place(), item("replaced", "")));
}

#[test]
fn this_binary_is_unchanged_with_no_step() {
    assert_eq!(plan_placement(&facts(BinaryAt::Same), &paths(), None).unwrap(), (None, item("unchanged", "")));
}

#[test]
fn a_foreign_program_is_refused() {
    let report = plan_placement(&facts(BinaryAt::Foreign), &paths(), None).unwrap_err();
    assert_eq!(report.verb, "install");
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.outcome, "refused");
    assert_eq!(report.lines, ["/h/.local/bin/ccwuji is another program, not Wuji", "nothing changed"]);
    assert_eq!(report.owner.as_deref(), Some("whoever put /h/.local/bin/ccwuji there"));
    assert_eq!(report.next, "move /h/.local/bin/ccwuji aside, or install with --no-place");
}
